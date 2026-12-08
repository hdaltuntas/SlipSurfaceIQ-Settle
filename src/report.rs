//! Self-contained HTML (with inline vector SVG charts) and plain-text calculation reports.

use std::fmt::Write as _;
use std::path::Path;

use crate::core::config::{Behaviour, Rigidity};
use crate::core::engine::{CheckStatus, SettlementAnalysis};
use crate::core::stress;
use crate::core::study::{beta_text, Study, StudyOutput, StudyView};
use crate::core::summary::{distortion_text, results_text};
use crate::i18n::{format_duration, tr, Lang};
use crate::{APP_NAME, APP_VERSION};

const REPORT_CSS: &str = r#"
body {
    font-family: system-ui, -apple-system, 'Segoe UI', 'Helvetica Neue', Arial, sans-serif;
    font-size: 10pt;
    color: #141413;
    background: #FFFFFF;
    max-width: 960px;
    margin: 24px auto;
    padding: 0 20px 40px 20px;
    line-height: 1.45;
}
h1, h2, h3 {
    font-family: Georgia, 'DejaVu Serif', serif;
    font-weight: 500;
}
h1 { font-size: 20pt; color: #141413; margin-bottom: 4px; }
h2 {
    font-size: 14pt;
    color: #C6613F;
    border-bottom: 1px solid #E3E0D5;
    padding-bottom: 3px;
    margin-top: 24px;
}
h3 { font-size: 11.5pt; color: #141413; margin-top: 14px; }
table { border-collapse: collapse; width: 100%; margin: 6px 0 12px 0; }
th {
    background: #F0EEE6;
    text-align: left;
    padding: 5px 8px;
    border: 1px solid #E3E0D5;
    font-size: 9pt;
}
td { padding: 4px 8px; border: 1px solid #E3E0D5; font-size: 9pt; }
.ok { color: #3F7F4F; font-weight: bold; }
.bad { color: #B0413E; font-weight: bold; }
.meta { color: #73726C; font-size: 9.5pt; }
.note { color: #73726C; font-size: 9pt; }
.lead { margin-top: 12px; margin-bottom: 4px; font-weight: 600; }
.fig { margin: 10px 0 18px 0; page-break-inside: avoid; }
.fig svg { max-width: 100%; height: auto; border: 1px solid #E3E0D5; border-radius: 6px; }
@media print {
    body { margin: 0; max-width: none; }
    .page-break { page-break-before: always; }
}
"#;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn fmt_num(x: f64, nd: usize) -> String {
    if !x.is_finite() {
        "—".to_string()
    } else {
        format!("{x:.nd$}")
    }
}

fn status_html(lang: Lang, s: CheckStatus) -> String {
    match s {
        CheckStatus::Na => tr(lang, "na_short").to_string(),
        CheckStatus::Ok => format!("<span class='ok'>{}</span>", esc(tr(lang, "ok_short"))),
        CheckStatus::NotOk => format!("<span class='bad'>{}</span>", esc(tr(lang, "notok_short"))),
    }
}

fn html_table(headers: &[&str], rows: &[Vec<String>], widths: Option<&[u8]>) -> String {
    let mut out = String::from("<table><tr>");
    for (i, h) in headers.iter().enumerate() {
        if let Some(ws) = widths {
            let w = ws.get(i).copied().unwrap_or(10);
            let _ = write!(out, "<th style='width:{w}%'>{}</th>", esc(h));
        } else {
            let _ = write!(out, "<th>{}</th>", esc(h));
        }
    }
    out.push_str("</tr>");
    for row in rows {
        out.push_str("<tr>");
        for cell in row {
            let _ = write!(out, "<td>{cell}</td>");
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
    out
}

fn kv_table(lang: Lang, rows: &[(&str, String, &str)]) -> String {
    let h_param = lang.pick("Parameter", "Parametre");
    let h_val = lang.pick("Value", "Değer");
    let h_unit = lang.pick("Unit", "Birim");
    let formatted: Vec<Vec<String>> = rows
        .iter()
        .map(|(k, v, u)| vec![esc(k), v.clone(), esc(u)])
        .collect();
    html_table(&[h_param, h_val, h_unit], &formatted, Some(&[50, 36, 14]))
}

// ---------------------------------------------------------------------------
// Lightweight pure-Rust vector SVG plotter for the standalone HTML report
// ---------------------------------------------------------------------------

struct SvgCanvas {
    w: f64,
    h: f64,
    ml: f64,
    mr: f64,
    mt: f64,
    mb: f64,
    xmin: f64,
    xmax: f64,
    ymin: f64,
    ymax: f64,
    invert_y: bool,
    body: String,
}

impl SvgCanvas {
    fn new(xmin: f64, xmax: f64, ymin: f64, ymax: f64, invert_y: bool) -> Self {
        let xr = if (xmax - xmin).abs() < 1e-9 {
            (xmin - 1.0, xmax + 1.0)
        } else {
            (xmin, xmax)
        };
        let yr = if (ymax - ymin).abs() < 1e-9 {
            (ymin - 1.0, ymax + 1.0)
        } else {
            (ymin, ymax)
        };
        Self {
            w: 680.0,
            h: 390.0,
            ml: 68.0,
            mr: 24.0,
            mt: 24.0,
            mb: 48.0,
            xmin: xr.0,
            xmax: xr.1,
            ymin: yr.0,
            ymax: yr.1,
            invert_y,
            body: String::new(),
        }
    }

    fn px(&self, x: f64) -> f64 {
        let pw = self.w - self.ml - self.mr;
        self.ml + (x - self.xmin) / (self.xmax - self.xmin) * pw
    }

    fn py(&self, y: f64) -> f64 {
        let ph = self.h - self.mt - self.mb;
        let frac = (y - self.ymin) / (self.ymax - self.ymin);
        if self.invert_y {
            self.mt + frac * ph
        } else {
            self.mt + (1.0 - frac) * ph
        }
    }

    fn draw_grid_and_axes(&mut self, xlabel: &str, ylabel: &str, log_x: bool) {
        let pw = self.w - self.ml - self.mr;
        let ph = self.h - self.mt - self.mb;
        let _ = writeln!(
            self.body,
            "<rect x='0' y='0' width='{}' height='{}' fill='#FAF9F5'/>",
            self.w, self.h
        );
        let _ = writeln!(
            self.body,
            "<rect x='{}' y='{}' width='{pw}' height='{ph}' fill='#FFFFFF' stroke='#E3E0D5'/>",
            self.ml, self.mt
        );
        // 5 vertical and 5 horizontal gridlines
        for i in 0..=5 {
            let fx = (i as f64) / 5.0;
            let xv = self.xmin + fx * (self.xmax - self.xmin);
            let x = self.px(xv);
            let _ = writeln!(
                self.body,
                "<line x1='{x:.1}' y1='{}' x2='{x:.1}' y2='{}' stroke='#ECE9DF' stroke-width='1'/>",
                self.mt,
                self.mt + ph
            );
            let lbl = if log_x {
                format!("{:.3}", 10.0_f64.powf(xv))
            } else {
                format!("{xv:.1}")
            };
            let _ = writeln!(
                self.body,
                "<text x='{x:.1}' y='{}' text-anchor='middle' font-size='10' fill='#73726C'>{}</text>",
                self.mt + ph + 15.0,
                esc(&lbl)
            );
        }
        for i in 0..=5 {
            let fy = (i as f64) / 5.0;
            let yv = self.ymin + fy * (self.ymax - self.ymin);
            let y = self.py(yv);
            let _ = writeln!(
                self.body,
                "<line x1='{}' y1='{y:.1}' x2='{}' y2='{y:.1}' stroke='#ECE9DF' stroke-width='1'/>",
                self.ml,
                self.ml + pw
            );
            let _ = writeln!(
                self.body,
                "<text x='{}' y='{:.1}' text-anchor='end' font-size='10' fill='#73726C'>{yv:.1}</text>",
                self.ml - 6.0,
                y + 3.5
            );
        }
        let _ = writeln!(
            self.body,
            "<text x='{:.1}' y='{:.1}' text-anchor='middle' font-size='11' fill='#141413'>{}</text>",
            self.ml + pw * 0.5,
            self.h - 10.0,
            esc(xlabel)
        );
        let _ = writeln!(
            self.body,
            "<text transform='rotate(-90 16 {:.1})' x='16' y='{:.1}' text-anchor='middle' font-size='11' fill='#141413'>{}</text>",
            self.mt + ph * 0.5,
            self.mt + ph * 0.5,
            esc(ylabel)
        );
    }

    fn polyline(&mut self, pts: &[[f64; 2]], color: &str, width: f64, dash: &str) {
        if pts.len() < 2 {
            return;
        }
        let mut s = String::new();
        for p in pts {
            if p[0].is_finite() && p[1].is_finite() {
                let _ = write!(s, "{:.1},{:.1} ", self.px(p[0]), self.py(p[1]));
            }
        }
        if s.is_empty() {
            return;
        }
        let dash_attr = if dash.is_empty() {
            String::new()
        } else {
            format!(" stroke-dasharray='{dash}'")
        };
        let _ = writeln!(
            self.body,
            "<polyline fill='none' stroke='{color}' stroke-width='{width}'{dash_attr} points='{s}'/>"
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, fill: &str, stroke: &str, opacity: f64) {
        let px0 = self.px(x0).min(self.px(x1));
        let py0 = self.py(y0).min(self.py(y1));
        let pw = (self.px(x1) - self.px(x0)).abs();
        let ph = (self.py(y1) - self.py(y0)).abs();
        let _ = writeln!(
            self.body,
            "<rect x='{px0:.1}' y='{py0:.1}' width='{pw:.1}' height='{ph:.1}' fill='{fill}' fill-opacity='{opacity}' stroke='{stroke}' stroke-width='0.8'/>"
        );
    }

    fn hline(&mut self, y: f64, color: &str, dash: &str, label: Option<&str>) {
        if y < self.ymin || y > self.ymax {
            return;
        }
        let py = self.py(y);
        let dash_attr = if dash.is_empty() {
            String::new()
        } else {
            format!(" stroke-dasharray='{dash}'")
        };
        let _ = writeln!(
            self.body,
            "<line x1='{}' y1='{py:.1}' x2='{}' y2='{py:.1}' stroke='{color}' stroke-width='1.4'{dash_attr}/>",
            self.ml,
            self.w - self.mr
        );
        if let Some(lbl) = label {
            let _ = writeln!(
                self.body,
                "<text x='{:.1}' y='{:.1}' text-anchor='end' font-size='9.5' fill='{color}'>{}</text>",
                self.w - self.mr - 4.0,
                py - 4.0,
                esc(lbl)
            );
        }
    }

    fn legend(&mut self, items: &[(&str, &str)]) {
        if items.is_empty() {
            return;
        }
        let mut y = self.mt + 12.0;
        let x0 = self.w - self.mr - 165.0;
        let _ = writeln!(
            self.body,
            "<rect x='{x0:.1}' y='{:.1}' width='160' height='{:.1}' rx='4' fill='#FAF9F5' fill-opacity='0.9' stroke='#E3E0D5'/>",
            self.mt + 4.0,
            (items.len() as f64) * 15.0 + 10.0
        );
        for (color, lbl) in items {
            let _ = writeln!(
                self.body,
                "<line x1='{:.1}' y1='{y:.1}' x2='{:.1}' y2='{y:.1}' stroke='{color}' stroke-width='2.2'/>",
                x0 + 8.0,
                x0 + 24.0
            );
            let _ = writeln!(
                self.body,
                "<text x='{:.1}' y='{:.1}' font-size='9.5' fill='#141413'>{}</text>",
                x0 + 30.0,
                y + 3.0,
                esc(lbl)
            );
            y += 15.0;
        }
    }

    fn finish(self) -> String {
        format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {} {}'>{}</svg>",
            self.w, self.h, self.body
        )
    }
}

fn svg_schematic(a: &SettlementAnalysis, lang: Lang) -> String {
    let res = a.results.as_ref().unwrap();
    let mut z_max = if a.b > 0.0 {
        a.profile.depth.min(a.df + 4.0 * a.b)
    } else {
        a.profile.depth
    };
    z_max = z_max.max(res.z_limit + 0.5 * a.b).min(a.profile.depth);
    let x_max = (1.6 * a.b).max(0.8 * (z_max - a.df) + a.b / 2.0);
    let top = if let Some(e) = &a.embankment {
        -e.height - 0.12 * z_max
    } else {
        let thick = (0.08 * a.b).max(0.3);
        (a.df - thick - 0.2 * z_max).min(0.0)
    };

    let mut svg = SvgCanvas::new(-x_max, x_max, top, z_max, true);
    svg.draw_grid_and_axes(tr(lang, "ax_x"), tr(lang, "ax_depth"), false);

    for layer in &a.profile.layers {
        if layer.top >= z_max {
            break;
        }
        let bot = layer.bottom.min(z_max);
        let fill = match layer.behaviour {
            Behaviour::Granular => "#E3C98F",
            Behaviour::Cohesive => "#A7B8A0",
        };
        svg.rect(-x_max, layer.top, x_max, bot, fill, "#E3E0D5", 0.55);
        let ym = svg.py(0.5 * (layer.top + bot));
        let _ = writeln!(
            svg.body,
            "<text x='{:.1}' y='{:.1}' font-size='9.5' fill='#141413'>{} (E={} MPa)</text>",
            svg.px(-x_max) + 6.0,
            ym + 3.0,
            esc(&layer.name),
            layer.e_mpa
        );
    }

    if let Some(e) = &a.embankment {
        let xs = [
            -e.crest / 2.0 - e.run_left,
            -e.crest / 2.0,
            e.crest / 2.0,
            e.crest / 2.0 + e.run_right,
        ];
        let _ = writeln!(
            svg.body,
            "<polygon points='{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}' fill='#C9A876' fill-opacity='0.9' stroke='#73726C'/>",
            svg.px(xs[0]),
            svg.py(0.0),
            svg.px(xs[1]),
            svg.py(-e.height),
            svg.px(xs[2]),
            svg.py(-e.height),
            svg.px(xs[3]),
            svg.py(0.0)
        );
    } else {
        let thick = (0.08 * a.b).max(0.3);
        svg.rect(-a.b / 2.0, 0.0, a.b / 2.0, a.df, "#FAF9F5", "none", 1.0);
        svg.rect(
            -a.b / 2.0,
            a.df - thick,
            a.b / 2.0,
            a.df,
            "#8A8680",
            "#73726C",
            1.0,
        );
    }

    if a.profile.zw >= 0.0 && a.profile.zw <= z_max {
        svg.hline(a.profile.zw, "#6FA8C7", "6,3", Some(tr(lang, "lg_water")));
    }
    if res.z_limit < z_max {
        svg.hline(res.z_limit, "#A26A12", "4,4", Some(tr(lang, "lg_zlimit")));
    }

    if res.q_net > 0.0 {
        let nx = 65;
        let nz = 60;
        let xs: Vec<f64> = (0..nx)
            .map(|i| -x_max + 2.0 * x_max * (i as f64) / ((nx - 1) as f64))
            .collect();
        let zs: Vec<f64> = (0..nz)
            .map(|i| a.df + 0.02 + (z_max - (a.df + 0.02)) * (i as f64) / ((nz - 1) as f64))
            .collect();
        let mut grid = vec![0.0; nx * nz];
        for (ix, &x) in xs.iter().enumerate() {
            for (iz, &z) in zs.iter().enumerate() {
                grid[ix * nz + iz] = a.section_influence(x, z - a.df);
            }
        }
        for &level in &[0.1, 0.2, 0.3, 0.5, 0.7, 0.9] {
            for poly in stress::contour_polylines(&xs, &zs, &grid, level) {
                svg.polyline(&poly, "#4E9A8A", 1.2, "");
            }
        }
    }

    svg.finish()
}

fn svg_stress(a: &SettlementAnalysis, lang: Lang) -> String {
    let res = a.results.as_ref().unwrap();
    let sub = &res.sub;
    let gov = res.governing;
    let dsig = &sub.dsigma[&gov];

    let mut max_s = 10.0_f64;
    let z_prof: Vec<f64> = (0..=160)
        .map(|i| a.profile.depth * (i as f64) / 160.0)
        .collect();
    let mut s_eff_pts = Vec::with_capacity(z_prof.len());
    for &z in &z_prof {
        let s = a.profile.effective_stress(z);
        max_s = max_s.max(s);
        s_eff_pts.push([s, z]);
    }
    let mut final_pts = Vec::with_capacity(sub.mid.len());
    let mut dsig_pts = Vec::with_capacity(sub.mid.len());
    let mut limit_pts = Vec::with_capacity(sub.mid.len());
    let mut sp_pts = Vec::new();
    for k in 0..sub.mid.len() {
        let sf = sub.sigma_eff[k] + dsig[k];
        max_s = max_s.max(sf).max(dsig[k]);
        final_pts.push([sf, sub.mid[k]]);
        dsig_pts.push([dsig[k], sub.mid[k]]);
        if a.depth_ratio > 0.0 {
            limit_pts.push([a.depth_ratio * sub.sigma_eff[k], sub.mid[k]]);
        }
        if sub.sigma_p[k].is_finite() {
            max_s = max_s.max(sub.sigma_p[k]);
            sp_pts.push([sub.sigma_p[k], sub.mid[k]]);
        }
    }

    let mut svg = SvgCanvas::new(0.0, max_s * 1.05, 0.0, a.profile.depth, true);
    svg.draw_grid_and_axes(tr(lang, "ax_stress"), tr(lang, "ax_depth"), false);
    svg.polyline(&s_eff_pts, "#73726C", 1.8, "");
    svg.polyline(&final_pts, "#C6613F", 2.0, "");
    svg.polyline(&dsig_pts, "#4E9A8A", 1.5, "");
    if !limit_pts.is_empty() {
        svg.polyline(&limit_pts, "#A26A12", 1.1, "5,3");
    }
    if sp_pts.len() >= 2 {
        svg.polyline(&sp_pts, "#5E8C4A", 1.5, "6,2,2,2");
    }
    if res.z_limit < a.profile.depth {
        svg.hline(res.z_limit, "#A26A12", "2,3", Some(tr(lang, "lg_zlimit")));
    }
    svg.legend(&[
        ("#73726C", tr(lang, "lg_sigma_eff")),
        ("#C6613F", tr(lang, "lg_final")),
        ("#4E9A8A", "Δσ"),
        ("#5E8C4A", tr(lang, "lg_sigma_p")),
    ]);
    svg.finish()
}

fn svg_influence(a: &SettlementAnalysis, lang: Lang) -> String {
    let res = a.results.as_ref().unwrap();
    let mut svg = SvgCanvas::new(0.0, 1.05, 0.0, a.profile.depth, true);
    svg.draw_grid_and_axes(tr(lang, "ax_influence"), tr(lang, "ax_depth"), false);

    let colors = ["#C6613F", "#8C6BB1", "#D9A55B", "#4E9A8A"];
    let mut legend_items = Vec::new();
    let zs: Vec<f64> = (0..=150)
        .map(|i| a.df + 1e-3 + (a.profile.depth - a.df) * (i as f64) / 150.0)
        .collect();
    for (idx, (key, coords)) in a.points().iter().enumerate() {
        let c = colors[idx % colors.len()];
        let pts: Vec<[f64; 2]> = zs
            .iter()
            .map(|&z| [a.influence_at(coords, z - a.df), z])
            .collect();
        svg.polyline(&pts, c, 1.6, "");
        legend_items.push((c, key.label(lang)));
    }
    if let Some(schm) = &res.schmertmann {
        let pts: Vec<[f64; 2]> = (0..=60)
            .map(|i| {
                let zb = schm.z_end * (i as f64) / 60.0;
                let iz = SettlementAnalysis::schmertmann_iz(
                    zb,
                    schm.iz0,
                    schm.izp,
                    schm.z_peak,
                    schm.z_end,
                );
                [iz, zb + a.df]
            })
            .collect();
        svg.polyline(&pts, "#A26A12", 1.6, "5,3");
        legend_items.push(("#A26A12", tr(lang, "lg_iz")));
    }
    svg.legend(&legend_items);
    svg.finish()
}

fn svg_settlement_depth(a: &SettlementAnalysis, lang: Lang) -> String {
    let res = a.results.as_ref().unwrap();
    let sub = &res.sub;
    let gov = res.governing;
    let imm = &sub.immediate[&gov];
    let con = &sub.consolidation[&gov];
    let sec = &sub.secondary[&gov];

    let below = |vals: &[f64]| -> Vec<f64> {
        let mut out = vec![0.0; vals.len() + 1];
        let mut acc = 0.0;
        for i in (0..vals.len()).rev() {
            acc += vals[i];
            out[i] = acc;
        }
        out
    };
    let b1 = below(imm);
    let b2 = below(con);
    let b3 = below(sec);
    let mut depths: Vec<f64> = sub.top.clone();
    if let Some(&last) = sub.bot.last() {
        depths.push(last);
    }

    let mut max_s = 1.0_f64;
    let mut p1 = Vec::with_capacity(depths.len());
    let mut p2 = Vec::with_capacity(depths.len());
    let mut p3 = Vec::with_capacity(depths.len());
    for i in 0..depths.len() {
        let c1 = b1[i];
        let c2 = c1 + b2[i];
        let c3 = c2 + b3[i];
        max_s = max_s.max(c3);
        p1.push([c1, depths[i]]);
        p2.push([c2, depths[i]]);
        p3.push([c3, depths[i]]);
    }

    let mut svg = SvgCanvas::new(0.0, max_s * 1.08, 0.0, a.profile.depth, true);
    svg.draw_grid_and_axes(tr(lang, "ax_cumulative"), tr(lang, "ax_depth"), false);
    svg.polyline(&p1, "#5B8DB8", 1.8, "");
    svg.polyline(&p2, "#8C6BB1", 1.8, "");
    svg.polyline(&p3, "#C6613F", 2.0, "");
    svg.legend(&[
        ("#5B8DB8", tr(lang, "head_immediate")),
        ("#8C6BB1", tr(lang, "head_consolidation")),
        ("#C6613F", tr(lang, "head_total")),
    ]);
    svg.finish()
}

fn svg_time(a: &SettlementAnalysis, lang: Lang) -> String {
    let res = a.results.as_ref().unwrap();
    let curve = &res.time;
    let x_min = curve.t.first().copied().unwrap_or(1e-3).log10();
    let x_max = curve.t.last().copied().unwrap_or(100.0).log10();
    let max_s = curve.s.iter().copied().fold(a.s_allow.max(1.0), f64::max) * 1.08;

    let mut svg = SvgCanvas::new(x_min, x_max, 0.0, max_s, true);
    svg.draw_grid_and_axes(tr(lang, "ax_time"), tr(lang, "ax_settlement"), true);

    let p_prim: Vec<[f64; 2]> = curve
        .t
        .iter()
        .zip(curve.primary.iter())
        .map(|(&t, &s)| [t.log10(), s])
        .collect();
    let p_tot: Vec<[f64; 2]> = curve
        .t
        .iter()
        .zip(curve.s.iter())
        .map(|(&t, &s)| [t.log10(), s])
        .collect();
    svg.polyline(&p_prim, "#8C6BB1", 1.6, "5,3");
    svg.polyline(&p_tot, "#C6613F", 2.2, "");
    if a.s_allow > 0.0 {
        svg.hline(a.s_allow, "#B0413E", "6,3,2,3", Some(tr(lang, "lg_allow")));
    }
    svg.legend(&[
        ("#8C6BB1", tr(lang, "lg_primary")),
        ("#C6613F", tr(lang, "lg_total")),
    ]);
    svg.finish()
}

fn svg_points(a: &SettlementAnalysis, lang: Lang) -> String {
    let res = a.results.as_ref().unwrap();
    let n = res.points.len().max(1);
    let max_s = res
        .points
        .iter()
        .map(|p| p.total)
        .fold(a.s_allow.max(1.0), f64::max)
        * 1.15;
    let mut svg = SvgCanvas::new(0.0, n as f64, 0.0, max_s, false);
    svg.draw_grid_and_axes("", tr(lang, "ax_settlement"), false);
    for (i, p) in res.points.iter().enumerate() {
        let cx = i as f64 + 0.5;
        let hw = 0.25;
        svg.rect(
            cx - hw,
            0.0,
            cx + hw,
            p.immediate,
            "#5B8DB8",
            "#FFFFFF",
            0.9,
        );
        svg.rect(
            cx - hw,
            p.immediate,
            cx + hw,
            p.immediate + p.consolidation,
            "#8C6BB1",
            "#FFFFFF",
            0.9,
        );
        svg.rect(
            cx - hw,
            p.immediate + p.consolidation,
            cx + hw,
            p.total,
            "#D9A55B",
            "#FFFFFF",
            0.9,
        );
        let _ = writeln!(
            svg.body,
            "<text x='{:.1}' y='{:.1}' text-anchor='middle' font-size='9.5' font-weight='bold' fill='#141413'>{:.1}</text>",
            svg.px(cx),
            svg.py(p.total) - 5.0,
            p.total
        );
        let _ = writeln!(
            svg.body,
            "<text x='{:.1}' y='{:.1}' text-anchor='middle' font-size='9.5' fill='#141413'>{}</text>",
            svg.px(cx),
            svg.h - 14.0,
            esc(p.key.label(lang))
        );
    }
    if a.s_allow > 0.0 {
        svg.hline(a.s_allow, "#B0413E", "6,3", Some(tr(lang, "lg_allow")));
    }
    svg.legend(&[
        ("#5B8DB8", tr(lang, "head_immediate")),
        ("#8C6BB1", tr(lang, "head_consolidation")),
        ("#D9A55B", tr(lang, "head_secondary")),
    ]);
    svg.finish()
}

fn svg_profile(a: &mut SettlementAnalysis, lang: Lang) -> String {
    let prof = a.compute_settlement_profile(61).clone();
    let max_s = prof
        .total
        .iter()
        .copied()
        .fold(a.s_allow.max(1.0), f64::max)
        * 1.1;
    let xmin = prof.x.first().copied().unwrap_or(-10.0);
    let xmax = prof.x.last().copied().unwrap_or(10.0);
    let mut svg = SvgCanvas::new(xmin, xmax, 0.0, max_s, true);
    svg.draw_grid_and_axes(tr(lang, "ax_x"), tr(lang, "ax_settlement"), false);

    let p1: Vec<[f64; 2]> = prof
        .x
        .iter()
        .zip(prof.immediate.iter())
        .map(|(&x, &y)| [x, y])
        .collect();
    let p2: Vec<[f64; 2]> = prof
        .x
        .iter()
        .enumerate()
        .map(|(i, &x)| [x, prof.immediate[i] + prof.consolidation[i]])
        .collect();
    let p3: Vec<[f64; 2]> = prof
        .x
        .iter()
        .zip(prof.total.iter())
        .map(|(&x, &y)| [x, y])
        .collect();
    svg.polyline(&p1, "#5B8DB8", 1.5, "");
    svg.polyline(&p2, "#8C6BB1", 1.5, "");
    svg.polyline(&p3, "#C6613F", 2.0, "");
    if a.s_allow > 0.0 {
        svg.hline(a.s_allow, "#B0413E", "6,3", Some(tr(lang, "lg_allow")));
    }
    svg.legend(&[
        ("#5B8DB8", tr(lang, "head_immediate")),
        ("#8C6BB1", tr(lang, "head_consolidation")),
        ("#C6613F", tr(lang, "head_total")),
    ]);
    svg.finish()
}

fn svg_study_tornado(study: &Study, lang: Lang) -> String {
    let Some(rho_map) = study.summary.spearman.get(&StudyOutput::STotal) else {
        return String::new();
    };
    let mut items: Vec<_> = study
        .variables
        .iter()
        .filter_map(|v| rho_map.get(&v.path).map(|&val| (v.label.as_str(), val)))
        .collect();
    items.sort_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
    if items.is_empty() {
        return String::new();
    }
    let n = items.len();
    let mut svg = SvgCanvas::new(-1.05, 1.05, 0.0, n as f64, false);
    svg.ml = 160.0;
    svg.draw_grid_and_axes(
        &format!("Spearman ρ — {}", StudyOutput::STotal.label(lang)),
        "",
        false,
    );
    for (i, (lbl, val)) in items.iter().enumerate() {
        let color = if *val > 0.0 { "#C6613F" } else { "#5B8DB8" };
        let (x0, x1) = if *val >= 0.0 {
            (0.0, *val)
        } else {
            (*val, 0.0)
        };
        svg.rect(
            x0,
            i as f64 + 0.15,
            x1,
            i as f64 + 0.85,
            color,
            "#FFFFFF",
            0.85,
        );
        let _ = writeln!(
            svg.body,
            "<text x='{:.1}' y='{:.1}' text-anchor='end' font-size='9.5' fill='#141413'>{}</text>",
            svg.ml - 6.0,
            svg.py(i as f64 + 0.5) + 3.0,
            esc(lbl)
        );
    }
    svg.finish()
}

pub fn build_html(analysis: &mut SettlementAnalysis, lang: Lang, study: Option<&Study>) -> String {
    let res = analysis
        .results
        .as_ref()
        .expect("analysis must be run")
        .clone();
    let info = &analysis.config.project_info;
    let title = if info.title.trim().is_empty() {
        lang.pick(
            "SlipSurfaceIQ Settle — Calculation Report",
            "SlipSurfaceIQ Settle — Hesap Raporu",
        )
    } else {
        info.title.as_str()
    };
    let rep_sub = lang.pick(
        "SlipSurfaceIQ Settle — Calculation Report",
        "SlipSurfaceIQ Settle — Hesap Raporu",
    );
    let analyst = if info.analyst.trim().is_empty() {
        "—"
    } else {
        info.analyst.as_str()
    };
    let yn = |b: bool| {
        if b {
            lang.pick("yes", "evet").to_string()
        } else {
            lang.pick("no", "hayır").to_string()
        }
    };

    let mut html = format!(
        "<!DOCTYPE html><html><head><meta charset='utf-8'><title>{}</title><style>{REPORT_CSS}</style></head><body>",
        esc(title)
    );
    let _ = writeln!(html, "<h1>{}</h1>", esc(title));
    let _ = writeln!(
        html,
        "<p class='meta'>{rep_sub}<br>{}: {} &nbsp;|&nbsp; {}: {APP_NAME} v{APP_VERSION}</p>",
        lang.pick("Analyst", "Hazırlayan"),
        esc(analyst),
        lang.pick("Software", "Yazılım")
    );

    // 1. Inputs
    let _ = writeln!(
        html,
        "<h2>{}</h2>",
        lang.pick("1. Input data", "1. Girdi verileri")
    );
    let _ = writeln!(
        html,
        "<h3>{}</h3>",
        lang.pick("1.1 Foundation and loading", "1.1 Temel ve yükleme")
    );
    let mut f_rows: Vec<(&str, String, &str)> = vec![(
        lang.pick("Shape", "Şekil"),
        esc(analysis.shape.label(lang)),
        "",
    )];
    if let Some(e) = &analysis.embankment {
        f_rows.push((
            lang.pick("Crest width", "Tepe genişliği"),
            fmt_num(e.crest, 2),
            "m",
        ));
        f_rows.push((
            lang.pick("Height H", "Yükseklik H"),
            fmt_num(e.height, 2),
            "m",
        ));
        f_rows.push((
            lang.pick("Left slope angle", "Sol şev açısı"),
            fmt_num(e.slope_left, 2),
            "°",
        ));
        f_rows.push((
            lang.pick("Right slope angle", "Sağ şev açısı"),
            fmt_num(e.slope_right, 2),
            "°",
        ));
        f_rows.push((
            lang.pick("Unit weight γ", "Birim hacim ağırlık γ"),
            fmt_num(e.gamma, 1),
            "kN/m³",
        ));
        f_rows.push((
            lang.pick("Fill load q = γ·H", "Dolgu yükü q = γ·H"),
            fmt_num(analysis.q, 1),
            "kPa",
        ));
    } else {
        let b_lbl = if analysis.shape == crate::core::config::Shape::Circle {
            lang.pick("Diameter D", "Çap D")
        } else {
            lang.pick("Width B", "Genişlik B")
        };
        f_rows.push((b_lbl, fmt_num(analysis.b, 2), "m"));
        if analysis.shape == crate::core::config::Shape::Rectangle {
            f_rows.push((lang.pick("Length L", "Boy L"), fmt_num(analysis.l, 2), "m"));
        }
        f_rows.push((
            lang.pick("Foundation depth Df", "Temel derinliği Df"),
            fmt_num(analysis.df, 2),
            "m",
        ));
        f_rows.push((
            lang.pick("Bearing pressure q", "Taban basıncı q"),
            fmt_num(analysis.q, 1),
            "kPa",
        ));
        f_rows.push((
            lang.pick("Net pressure", "Net basınç"),
            yn(analysis.net_pressure),
            "",
        ));
    }
    f_rows.push((
        lang.pick("Water table depth", "Su tablası derinliği"),
        fmt_num(analysis.profile.zw, 2),
        "m",
    ));
    f_rows.push((
        lang.pick("Unit weight of water γw", "Suyun birim hacim ağırlığı γw"),
        fmt_num(analysis.profile.gw, 2),
        "kN/m³",
    ));
    html.push_str(&kv_table(lang, &f_rows));

    let _ = writeln!(
        html,
        "<h3>{}</h3>",
        lang.pick("1.2 Soil profile", "1.2 Zemin profili")
    );
    let s_rows: Vec<Vec<String>> = analysis
        .profile
        .layers
        .iter()
        .enumerate()
        .map(|(i, l)| {
            vec![
                (i + 1).to_string(),
                esc(&l.name),
                esc(l.behaviour.label(lang)),
                fmt_num(l.top, 2),
                fmt_num(l.bottom, 2),
                fmt_num(l.gamma, 1),
                fmt_num(l.gamma_sat, 1),
                fmt_num(l.e_mpa, 1),
                fmt_num(l.nu, 2),
            ]
        })
        .collect();
    html.push_str(&html_table(
        &[
            "#",
            tr(lang, "col_name"),
            tr(lang, "col_behaviour"),
            lang.pick("Top (m)", "Üst (m)"),
            lang.pick("Bottom (m)", "Alt (m)"),
            tr(lang, "col_gamma"),
            tr(lang, "col_gamma_sat"),
            tr(lang, "col_E"),
            tr(lang, "col_nu"),
        ],
        &s_rows,
        None,
    ));

    let clays: Vec<_> = analysis
        .profile
        .layers
        .iter()
        .enumerate()
        .filter(|(_, l)| l.behaviour == Behaviour::Cohesive)
        .collect();
    if !clays.is_empty() {
        let _ = writeln!(
            html,
            "<p class='lead'>{}</p>",
            lang.pick(
                "Consolidation parameters of cohesive layers",
                "Kohezyonlu tabakaların konsolidasyon parametreleri"
            )
        );
        let c_rows: Vec<Vec<String>> = clays
            .iter()
            .map(|(i, l)| {
                vec![
                    (i + 1).to_string(),
                    esc(&l.name),
                    fmt_num(l.cc, 3),
                    fmt_num(l.cr, 3),
                    fmt_num(l.e0, 2),
                    fmt_num(l.ocr, 2),
                    fmt_num(l.cv, 2),
                    fmt_num(l.calpha, 4),
                    esc(l.drainage.label(lang)),
                ]
            })
            .collect();
        html.push_str(&html_table(
            &[
                "#",
                tr(lang, "col_name"),
                "Cc",
                "Cr",
                "e0",
                "OCR",
                tr(lang, "col_cv"),
                "Cα",
                tr(lang, "col_drainage"),
            ],
            &c_rows,
            None,
        ));
    }

    let _ = writeln!(
        html,
        "<h3>{}</h3>",
        lang.pick(
            "1.3 Analysis options and criteria",
            "1.3 Analiz seçenekleri ve ölçütler"
        )
    );
    let yr_unit = lang.pick("years", "yıl");
    html.push_str(&kv_table(
        lang,
        &[
            (
                tr(lang, "stress_method_label"),
                esc(analysis.stress_method.label(lang)),
                "",
            ),
            (
                tr(lang, "immediate_method_label"),
                esc(analysis.immediate_method.label(lang)),
                "",
            ),
            (
                tr(lang, "rigidity_label"),
                esc(analysis.rigidity.label(lang)),
                "",
            ),
            (
                tr(lang, "sublayer_label"),
                fmt_num(analysis.sublayer, 2),
                "m",
            ),
            (
                tr(lang, "depth_ratio_label"),
                fmt_num(analysis.depth_ratio, 2),
                "",
            ),
            (
                tr(lang, "design_life_label"),
                fmt_num(analysis.design_life, 1),
                yr_unit,
            ),
            (tr(lang, "creep_label"), yn(analysis.creep), ""),
            (
                tr(lang, "s_allow_label"),
                if analysis.s_allow > 0.0 {
                    fmt_num(analysis.s_allow, 1)
                } else {
                    "—".to_string()
                },
                "mm",
            ),
            (
                tr(lang, "distortion_label"),
                if analysis.distortion_allow > 0.0 {
                    format!("1/{:.0}", analysis.distortion_allow)
                } else {
                    "—".to_string()
                },
                "",
            ),
        ],
    ));

    // 2. Stresses
    let _ = writeln!(
        html,
        "<h2 class='page-break'>{}</h2>",
        lang.pick("2. Stresses", "2. Gerilmeler")
    );
    html.push_str(&kv_table(
        lang,
        &[
            (
                lang.pick("Bearing pressure q", "Taban basıncı q"),
                fmt_num(res.q, 1),
                "kPa",
            ),
            (
                lang.pick("Overburden at base σv0", "Tabanda örtü yükü σv0"),
                fmt_num(res.sigma_base, 1),
                "kPa",
            ),
            (
                lang.pick("Net pressure q_net", "Net basınç q_net"),
                fmt_num(res.q_net, 1),
                "kPa",
            ),
            (
                lang.pick("Influence depth", "Etki derinliği"),
                fmt_num(res.z_limit, 2),
                "m",
            ),
        ],
    ));

    // 3. Settlement
    let _ = writeln!(html, "<h2>{}</h2>", lang.pick("3. Settlement", "3. Oturma"));
    let _ = writeln!(
        html,
        "<h3>{}</h3>",
        lang.pick(
            "3.1 Settlement at the evaluation points",
            "3.1 Hesap noktalarında oturma"
        )
    );
    let pt_rows: Vec<Vec<String>> = res
        .points
        .iter()
        .map(|p| {
            let cs: Vec<String> = p.coords.iter().map(|v| format!("{v:.2}")).collect();
            vec![
                esc(p.key.label(lang)),
                format!("({})", cs.join(", ")),
                fmt_num(p.immediate, 1),
                fmt_num(p.consolidation, 1),
                fmt_num(p.secondary, 1),
                format!("<b>{}</b>", fmt_num(p.total, 1)),
            ]
        })
        .collect();
    html.push_str(&html_table(
        &[
            tr(lang, "head_point"),
            lang.pick("Position (m)", "Konum (m)"),
            &format!("{} (mm)", tr(lang, "head_immediate")),
            &format!("{} (mm)", tr(lang, "head_consolidation")),
            &format!("{} (mm)", tr(lang, "head_secondary")),
            &format!("{} (mm)", tr(lang, "head_total")),
        ],
        &pt_rows,
        None,
    ));

    let _ = writeln!(
        html,
        "<h3>{}</h3>",
        lang.pick("3.2 Settlement by layer", "3.2 Tabakalara göre oturma")
    );
    let lay_rows: Vec<Vec<String>> = res
        .layers
        .iter()
        .map(|l| {
            let tot = l.immediate + l.consolidation + l.secondary;
            vec![
                esc(&l.name),
                esc(l.method.label(lang)),
                fmt_num(l.immediate, 1),
                fmt_num(l.consolidation, 1),
                fmt_num(l.secondary, 1),
                fmt_num(tot, 1),
                fmt_num(l.h_dr, 2),
                format_duration(lang, l.t50),
                format_duration(lang, l.t90),
            ]
        })
        .collect();
    html.push_str(&html_table(
        &[
            tr(lang, "head_layer"),
            lang.pick("Method", "Yöntem"),
            &format!("{} (mm)", tr(lang, "head_immediate")),
            &format!("{} (mm)", tr(lang, "head_consolidation")),
            &format!("{} (mm)", tr(lang, "head_secondary")),
            &format!("{} (mm)", tr(lang, "head_total")),
            "H_dr (m)",
            "t50",
            "t90",
        ],
        &lay_rows,
        None,
    ));

    let _ = writeln!(
        html,
        "<p>{}: <b>{} mm</b></p>",
        lang.pick(
            &format!("Settlement after {} years", analysis.design_life),
            &format!("{} yıl sonundaki oturma", analysis.design_life)
        ),
        fmt_num(res.at_life, 1)
    );

    let _ = writeln!(
        html,
        "<h3>{}</h3>",
        lang.pick("3.3 Checks", "3.3 Kontroller")
    );
    let ct = &res.checks.total;
    let cd = &res.checks.distortion;
    html.push_str(&html_table(
        &[
            lang.pick("Check", "Kontrol"),
            lang.pick("Actual", "Oluşan"),
            lang.pick("Allowable", "İzin verilen"),
            lang.pick("Status", "Durum"),
        ],
        &[
            vec![
                tr(lang, "card_check_total").to_string(),
                format!("{} mm", fmt_num(ct.actual, 1)),
                if ct.status != CheckStatus::Na {
                    format!("{} mm", fmt_num(ct.allowable, 1))
                } else {
                    "—".to_string()
                },
                status_html(lang, ct.status),
            ],
            vec![
                tr(lang, "card_check_dist").to_string(),
                distortion_text(cd.actual),
                if cd.allowable.is_some() {
                    distortion_text(cd.allowable)
                } else {
                    "—".to_string()
                },
                status_html(lang, cd.status),
            ],
        ],
        Some(&[40, 20, 20, 20]),
    ));
    if analysis.embankment.is_some() {
        let _ = writeln!(
            html,
            "<p class='note'>{}</p>",
            esc(tr(lang, "res_emb_dist"))
        );
    } else if analysis.rigidity == Rigidity::Rigid {
        let _ = writeln!(html, "<p class='note'>{}</p>", esc(tr(lang, "res_rigid")));
    }

    // 4. Figures (inline vector SVGs)
    let _ = writeln!(
        html,
        "<h2 class='page-break'>{}</h2>",
        lang.pick("4. Figures", "4. Şekiller")
    );
    let figs: Vec<(&str, String)> = vec![
        (tr(lang, "fig_schematic"), svg_schematic(analysis, lang)),
        (tr(lang, "fig_stress"), svg_stress(analysis, lang)),
        (tr(lang, "fig_influence"), svg_influence(analysis, lang)),
        (
            tr(lang, "fig_settlement_depth"),
            svg_settlement_depth(analysis, lang),
        ),
        (tr(lang, "fig_time"), svg_time(analysis, lang)),
        (tr(lang, "fig_points"), svg_points(analysis, lang)),
        (tr(lang, "fig_profile"), svg_profile(analysis, lang)),
    ];
    for (title_fig, svg) in figs {
        let _ = writeln!(
            html,
            "<div class='fig'><p class='lead'>{}</p>{svg}</div>",
            esc(title_fig)
        );
    }

    // 5. Warnings
    if !res.warnings.is_empty() {
        let _ = writeln!(
            html,
            "<h2>{}</h2><ul>",
            lang.pick("5. Warnings", "5. Uyarılar")
        );
        for w in &res.warnings {
            let _ = writeln!(html, "<li>{}</li>", esc(&w.text(lang)));
        }
        html.push_str("</ul>");
    }

    // 6. Study section if present
    if let Some(st) = study {
        if !st.rows.is_empty() {
            let _ = writeln!(
                html,
                "<h2 class='page-break'>{}</h2>",
                lang.pick(
                    "6. Parametric / Reliability Study",
                    "6. Parametrik / Güvenilirlik Çalışması"
                )
            );
            let s_rows: Vec<Vec<String>> = StudyOutput::ALL
                .iter()
                .filter_map(|&k| {
                    st.summary.stats.get(&k).map(|s| {
                        vec![
                            esc(k.label(lang)),
                            s.n.to_string(),
                            fmt_num(s.mean, 2),
                            fmt_num(s.std, 2),
                            fmt_num(s.p5, 2),
                            fmt_num(s.p50, 2),
                            fmt_num(s.p95, 2),
                        ]
                    })
                })
                .collect();
            html.push_str(&html_table(
                &[
                    lang.pick("Output", "Çıktı"),
                    "n",
                    tr(lang, "st_mean"),
                    tr(lang, "st_std"),
                    "P5",
                    "P50",
                    "P95",
                ],
                &s_rows,
                None,
            ));

            if !st.summary.reliability.is_empty() {
                let r_rows: Vec<Vec<String>> = st
                    .summary
                    .reliability
                    .iter()
                    .map(|r| {
                        vec![
                            esc(tr(lang, r.limit_state)),
                            r.n.to_string(),
                            r.n_fail.to_string(),
                            format!("{:.3}", r.pf),
                            format!("[{:.3}, {:.3}]", r.pf_lo, r.pf_hi),
                            esc(&beta_text(r.beta, r.n)),
                        ]
                    })
                    .collect();
                html.push_str(&html_table(
                    &[
                        lang.pick("Criterion", "Ölçüt"),
                        "n",
                        lang.pick("Exceeded", "Aşan"),
                        "P",
                        lang.pick("95% CI", "%95 GA"),
                        "β",
                    ],
                    &r_rows,
                    None,
                ));
            }
            if st.available_views().contains(&StudyView::Tornado) {
                let torn = svg_study_tornado(st, lang);
                if !torn.is_empty() {
                    let _ = writeln!(
                        html,
                        "<div class='fig'><p class='lead'>{}</p>{torn}</div>",
                        esc(tr(lang, "study_fig_tornado"))
                    );
                }
            }
        }
    }

    html.push_str("</body></html>");
    html
}

pub fn export_html(
    path: &Path,
    analysis: &mut SettlementAnalysis,
    lang: Lang,
    study: Option<&Study>,
) -> Result<(), String> {
    let html = build_html(analysis, lang, study);
    std::fs::write(path, html).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

pub fn export_txt(
    path: &Path,
    analysis: &SettlementAnalysis,
    lang: Lang,
    study: Option<&Study>,
) -> Result<(), String> {
    let mut txt = results_text(analysis, lang);
    if let Some(st) = study {
        if !st.rows.is_empty() {
            txt.push_str("\n\n");
            txt.push_str(&crate::core::study::summary_text(st, lang));
        }
    }
    std::fs::write(path, txt).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}
