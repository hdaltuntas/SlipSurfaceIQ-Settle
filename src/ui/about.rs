//! About dialog showing license, geotechnical methodology, and open-source notices.

use egui::{Align2, Context, RichText, TextureHandle, Vec2, Window};

use crate::i18n::Lang;
use crate::{APP_NAME, APP_VERSION};

use super::theme::{self, ACCENT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, WARN};

pub fn show(ctx: &Context, open: &mut bool, lang: Lang, brand_tex: Option<&TextureHandle>) {
    if !*open {
        return;
    }

    let title = lang.pick(
        "About SlipSurfaceIQ Settle",
        "SlipSurfaceIQ Settle Hakkında",
    );
    Window::new(title)
        .open(open)
        .collapsible(false)
        .resizable(false)
        .default_width(480.0)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if let Some(tex) = brand_tex {
                    ui.image((tex.id(), Vec2::splat(48.0)));
                    ui.add_space(10.0);
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(APP_NAME)
                            .font(theme::bold_font(18.0))
                            .color(ACCENT),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} {}  ·  Rust / egui",
                            lang.pick("Version", "Sürüm"),
                            APP_VERSION
                        ))
                        .size(12.0)
                        .color(TEXT_SECONDARY),
                    );
                    ui.label(
                        RichText::new("© 2026 Hasan Deniz Altuntaş")
                            .size(11.5)
                            .color(TEXT_MUTED),
                    );
                });
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);

            ui.label(
                RichText::new(lang.pick(
                    "Standalone geotechnical settlement and time-rate consolidation analysis workbench for shallow foundations and embankments on layered soil profiles.",
                    "Tabakalı zemin profilleri üzerindeki yüzeysel temeller ve dolgular için bağımsız jeoteknik oturma ve zamana bağlı konsolidasyon analizi çalışma ortamı.",
                ))
                .color(TEXT_PRIMARY),
            );

            ui.add_space(8.0);
            theme::section_card(
                ui,
                lang.pick("Implemented Methods", "Uygulanan Yöntemler"),
                |ui| {
                    ui.label(
                        RichText::new(lang.pick(
                            "• Boussinesq (Newmark / point-load) & 2:1 stress distribution\n• Steinbrenner flexible/rigid elastic settlement & Schmertmann (1978) CPT strain influence\n• 1D Terzaghi primary consolidation (NC / OC, double & single drainage) and secondary creep (Cα)\n• Flamant piecewise-linear embankment stress bulb and differential distortion checks\n• OAT, Latin Hypercube (LHS), and Monte Carlo parametric & reliability studies",
                            "• Boussinesq (Newmark / tekil yük) ve 2:1 gerilme yayılımı\n• Steinbrenner esnek/rijit elastik oturma ve Schmertmann (1978) şekil değiştirme etki yöntemi\n• Tek boyutlu Terzaghi birincil konsolidasyon (NK / AK, çift/tek drenaj) ve ikincil sünme (Cα)\n• Flamant parçalı-doğrusal dolgu gerilme soğanı ve açısal distorsiyon kontrolleri\n• OAT, Latin Hiperküp (LHS) ve Monte Carlo parametrik / güvenilirlik çalışmaları",
                        ))
                        .size(11.5)
                        .color(TEXT_SECONDARY),
                    );
                },
            );

            ui.add_space(8.0);
            ui.label(
                RichText::new(lang.pick(
                    "License: GNU Affero General Public License v3.0 (AGPL-3.0-only)",
                    "Lisans: GNU Affero Genel Kamu Lisansı v3.0 (AGPL-3.0-only)",
                ))
                .font(theme::bold_font(11.5))
                .color(WARN),
            );
            ui.label(
                RichText::new(lang.pick(
                    "Built with Rust open-source crates (egui, eframe, egui_plot, egui_extras, resvg, rfd, serde, clap) and DejaVu Fonts (see NOTICE and THIRD_PARTY_NOTICES.md).",
                    "Açık kaynaklı Rust paketleri (egui, eframe, egui_plot, egui_extras, resvg, rfd, serde, clap) ve DejaVu Yazı Tipleri ile geliştirilmiştir (bkz. NOTICE ve THIRD_PARTY_NOTICES.md).",
                ))
                .size(11.0)
                .color(TEXT_MUTED),
            );
        });
}
