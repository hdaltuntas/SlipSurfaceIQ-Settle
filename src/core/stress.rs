//! Vertical stress increase under a uniformly loaded foundation or embankment,
//! and Steinbrenner elastic settlement influence factors.

use std::f64::consts::PI;

use super::config::{Shape, StressMethod};

/// Long side of a strip, in widths, when a strip is treated as a rectangle.
pub const STRIP_ASPECT: f64 = 200.0;

/// Number of angular steps in the circle integral (per full turn).
pub const CIRCLE_STEPS: usize = 720;

/// Half-length of a strip treated as a rectangle for plane strain [m].
pub const PLANE_STRAIN_HALF_LENGTH: f64 = 1.0e5;

/// Slices per slope when an embankment's elastic settlement is superposed.
pub const EMBANKMENT_SLICES: usize = 16;

#[inline]
fn nudge_z(z: f64) -> f64 {
    z.max(1e-9)
}

/// Influence factor Δσz/q under the corner of an a × b rectangle (Newmark).
pub fn corner_factor(a: f64, b: f64, z: f64) -> f64 {
    if a <= 0.0 || b <= 0.0 {
        return 0.0;
    }
    let z = nudge_z(z);
    let m = a / z;
    let n = b / z;
    let s = m * m + n * n + 1.0;
    let root = s.sqrt();
    let mn2 = m * m * n * n;
    let first = 2.0 * m * n * root / (s + mn2) * (s + 1.0) / s;
    let second = (2.0 * m * n * root).atan2(s - mn2);
    (first + second) / (4.0 * PI)
}

/// Superpose a corner solution over `[x1, x2] × [y1, y2]` seen from the origin.
fn signed_superpose<F>(x1: f64, x2: f64, y1: f64, y2: f64, f: F) -> f64
where
    F: Fn(f64, f64) -> f64,
{
    let mut total = 0.0;
    for &(x, sx) in &[(x2, 1.0_f64), (x1, -1.0_f64)] {
        for &(y, sy) in &[(y2, 1.0_f64), (y1, -1.0_f64)] {
            if x == 0.0 || y == 0.0 {
                continue;
            }
            let sign = sx * sy * 1.0_f64.copysign(x) * 1.0_f64.copysign(y);
            total += sign * f(x.abs(), y.abs());
        }
    }
    total
}

/// Δσz/q at plan point `(x, y)` under a `b × l` rectangle centred on the origin.
pub fn rectangle(b: f64, l: f64, x: f64, y: f64, z: f64) -> f64 {
    signed_superpose(
        -b / 2.0 - x,
        b / 2.0 - x,
        -l / 2.0 - y,
        l / 2.0 - y,
        |dx, dy| corner_factor(dx, dy, z),
    )
}

/// Δσz/q at offset `x` from the centre line of a strip of width `b`.
pub fn strip(b: f64, x: f64, z: f64) -> f64 {
    let z = nudge_z(z);
    let half = b / 2.0;
    let t1 = ((x + half) / z).atan();
    let t2 = ((x - half) / z).atan();
    (t1 - t2 + t1.sin() * t1.cos() - t2.sin() * t2.cos()) / PI
}

/// Δσz/q at distance `d` from the centre of a circle of radius `r`.
pub fn circle(r: f64, d: f64, z: f64) -> f64 {
    let z = nudge_z(z);
    if d <= 1e-12 {
        return 1.0 - z.powi(3) / (z * z + r * r).powf(1.5);
    }
    let zz = z * z;
    let z3 = z.powi(3);
    let step = 2.0 * PI / (CIRCLE_STEPS as f64);
    let mut sum = 0.0;
    for i in 0..CIRCLE_STEPS {
        let theta = (i as f64 + 0.5) * step;
        let (sin_t, cos_t) = theta.sin_cos();
        let disc = r * r - (d * sin_t).powi(2);
        let (r1, r2) = if disc > 0.0 {
            let root = disc.sqrt();
            ((-d * cos_t - root).max(0.0), (-d * cos_t + root).max(0.0))
        } else {
            (0.0, 0.0)
        };
        let g1 = z3 / (zz + r1 * r1).powf(1.5);
        let g2 = z3 / (zz + r2 * r2).powf(1.5);
        sum += g1 - g2;
    }
    sum / (CIRCLE_STEPS as f64)
}

/// Δσz/q by the 2:1 spread.
pub fn two_to_one(shape: Shape, b: f64, l: f64, z: f64) -> f64 {
    let z = nudge_z(z);
    match shape {
        Shape::Strip => b / (b + z),
        Shape::Circle => (b * b) / (b + z).powi(2),
        Shape::Rectangle | Shape::Embankment => (b * l) / ((b + z) * (l + z)),
    }
}

/// Δσz/q under a foundation at a plan point `(x, y)` (for strip/circle `y` is unused).
pub fn influence(
    shape: Shape,
    b: f64,
    l: f64,
    point: (f64, f64),
    z: f64,
    method: StressMethod,
) -> f64 {
    if method == StressMethod::TwoToOne {
        return two_to_one(shape, b, l, z);
    }
    match shape {
        Shape::Strip => strip(b, point.0, z),
        Shape::Circle => circle(b / 2.0, point.0, z),
        Shape::Rectangle | Shape::Embankment => rectangle(b, l, point.0, point.1, z),
    }
}

/// Steinbrenner's F1 and F2 under the corner of an `a × b` rectangle on an
/// elastic layer of thickness `h`.
pub fn steinbrenner_factors(a: f64, b: f64, h: f64) -> (f64, f64) {
    if h <= 0.0 {
        return (0.0, 0.0);
    }
    let short = a.min(b);
    let long = a.max(b);
    if short <= 0.0 {
        return (0.0, 0.0);
    }
    let m = long / short;
    let n = (h / short).max(1e-12);
    let s1 = (m * m + 1.0).sqrt();
    let s2 = (m * m + n * n).sqrt();
    let s3 = (m * m + n * n + 1.0).sqrt();
    let a0 = m * ((1.0 + s1) * s2 / (m * (1.0 + s3))).ln();
    let a1 = ((m + s1) * (1.0 + n * n).sqrt() / (m + s3)).ln();
    let a2 = m / (n * s3);
    let f1 = (a0 + a1) / PI;
    let f2 = n / (2.0 * PI) * a2.atan();
    (f1, f2)
}

/// Settlement × E / q under the corner of an `a × b` flexible rectangle on a layer of thickness `h`.
pub fn steinbrenner_corner(a: f64, b: f64, h: f64, nu: f64) -> f64 {
    let (f1, f2) = steinbrenner_factors(a, b, h);
    a.min(b) * ((1.0 - nu * nu) * f1 + (1.0 - nu - 2.0 * nu * nu) * f2)
}

/// Settlement × E / q at plan point `(x, y)` for an elastic layer from base down to depth `h`.
pub fn elastic_depth_factor(
    shape: Shape,
    b: f64,
    l: f64,
    point: (f64, f64),
    h: f64,
    nu: f64,
) -> f64 {
    let (b_eff, l_eff, x, y) = match shape {
        Shape::Strip => (b, STRIP_ASPECT * b, point.0, 0.0),
        Shape::Circle => {
            let side = (b / 2.0) * PI.sqrt();
            let px = if b > 0.0 {
                point.0 / (b / 2.0) * side / 2.0
            } else {
                0.0
            };
            (side, side, px, 0.0)
        }
        Shape::Rectangle | Shape::Embankment => (b, l, point.0, point.1),
    };
    signed_superpose(
        -b_eff / 2.0 - x,
        b_eff / 2.0 - x,
        -l_eff / 2.0 - y,
        l_eff / 2.0 - y,
        |dx, dy| steinbrenner_corner(dx, dy, h, nu),
    )
}

/// Horizontal run of a slope of the given angle (degrees from horizontal).
pub fn slope_run(height: f64, angle_deg: f64) -> f64 {
    if angle_deg >= 90.0 {
        0.0
    } else {
        height / angle_deg.to_radians().tan()
    }
}

/// Load profile of an embankment as vertices `(xs, ps)`, centred on the crest.
pub fn embankment_vertices(
    crest: f64,
    height: f64,
    slope_left: f64,
    slope_right: f64,
) -> ([f64; 4], [f64; 4]) {
    let run_l = slope_run(height, slope_left);
    let run_r = slope_run(height, slope_right);
    let xs = [
        -crest / 2.0 - run_l,
        -crest / 2.0,
        crest / 2.0,
        crest / 2.0 + run_r,
    ];
    (xs, [0.0, 1.0, 1.0, 0.0])
}

/// Δσz/p under a piecewise-linear strip load `p(ξ)` given by vertices `(xs, ps)`.
pub fn linear_strip(xs: &[f64], ps: &[f64], x: f64, z: f64) -> f64 {
    let z = nudge_z(z);
    let mut total = 0.0;
    for i in 0..xs.len().saturating_sub(1) {
        let (xa, pa) = (xs[i], ps[i]);
        let (xb, pb) = (xs[i + 1], ps[i + 1]);
        if xb - xa <= 1e-12 {
            continue;
        }
        let slope = (pb - pa) / (xb - xa);
        let level = pa - slope * xa + slope * x;
        let eval_f = |u: f64| -> f64 {
            (level * ((u / z).atan() + u * z / (u * u + z * z))
                - slope * z.powi(3) / (u * u + z * z))
                / PI
        };
        total += eval_f(xb - x) - eval_f(xa - x);
    }
    total
}

/// Δσz/(γ·H) at offset `x` from crest centre, depth `z` below ground.
pub fn embankment(
    crest: f64,
    height: f64,
    slope_left: f64,
    slope_right: f64,
    x: f64,
    z: f64,
) -> f64 {
    let (xs, ps) = embankment_vertices(crest, height, slope_left, slope_right);
    linear_strip(&xs, &ps, x, z)
}

/// Δσz/(γ·H) by the 2:1 spread of the equivalent uniform strip.
pub fn embankment_two_to_one(
    crest: f64,
    height: f64,
    slope_left: f64,
    slope_right: f64,
    z: f64,
) -> f64 {
    let width = crest + 0.5 * (slope_run(height, slope_left) + slope_run(height, slope_right));
    let z = nudge_z(z);
    if width > 0.0 {
        width / (width + z)
    } else {
        0.0
    }
}

/// Settlement × E / p at origin under a uniform strip `[x1, x2] × (-∞, ∞)` on layer thickness `h`.
pub fn plane_strip_elastic(x1: f64, x2: f64, h: f64, nu: f64) -> f64 {
    let lh = PLANE_STRAIN_HALF_LENGTH;
    signed_superpose(x1, x2, -lh, lh, |dx, dy| steinbrenner_corner(dx, dy, h, nu))
}

/// Settlement × E / (γ·H) at offset `x` under an embankment for elastic layer down to depth `h`.
pub fn embankment_elastic_factor(
    crest: f64,
    height: f64,
    slope_left: f64,
    slope_right: f64,
    x: f64,
    h: f64,
    nu: f64,
) -> f64 {
    let mut total = 0.0;
    if crest > 0.0 {
        total += plane_strip_elastic(-crest / 2.0 - x, crest / 2.0 - x, h, nu);
    }
    for (run, side) in [
        (slope_run(height, slope_left), -1.0_f64),
        (slope_run(height, slope_right), 1.0_f64),
    ] {
        if run <= 0.0 {
            continue;
        }
        let width = run / (EMBANKMENT_SLICES as f64);
        for k in 0..EMBANKMENT_SLICES {
            let near = (k as f64) * width;
            let far = ((k + 1) as f64) * width;
            let weight = 1.0 - ((k as f64) + 0.5) / (EMBANKMENT_SLICES as f64);
            let a = side * (crest / 2.0 + near) - x;
            let b = side * (crest / 2.0 + far) - x;
            total += weight * plane_strip_elastic(a.min(b), a.max(b), h, nu);
        }
    }
    total
}

/// Extract marching-squares contour polylines at `level` over grid `xs` (nx) × `zs` (nz),
/// where `vals[ix * nz + iz]` holds the scalar value at `(xs[ix], zs[iz])`.
pub fn contour_polylines(xs: &[f64], zs: &[f64], vals: &[f64], level: f64) -> Vec<Vec<[f64; 2]>> {
    let nx = xs.len();
    let nz = zs.len();
    if nx < 2 || nz < 2 || vals.len() != nx * nz {
        return Vec::new();
    }

    let interp = |p0: [f64; 2], p1: [f64; 2], v0: f64, v1: f64| -> [f64; 2] {
        let denom = v1 - v0;
        let t = if denom.abs() < 1e-12 {
            0.5
        } else {
            ((level - v0) / denom).clamp(0.0, 1.0)
        };
        [p0[0] + t * (p1[0] - p0[0]), p0[1] + t * (p1[1] - p0[1])]
    };

    let mut segments: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for ix in 0..(nx - 1) {
        for iz in 0..(nz - 1) {
            let x0 = xs[ix];
            let x1 = xs[ix + 1];
            let z0 = zs[iz];
            let z1 = zs[iz + 1];
            // Corners: c0=(x0,z0), c1=(x1,z0), c2=(x1,z1), c3=(x0,z1)
            let v0 = vals[ix * nz + iz];
            let v1 = vals[(ix + 1) * nz + iz];
            let v2 = vals[(ix + 1) * nz + (iz + 1)];
            let v3 = vals[ix * nz + (iz + 1)];

            let mut mask = 0u8;
            if v0 >= level {
                mask |= 1;
            }
            if v1 >= level {
                mask |= 2;
            }
            if v2 >= level {
                mask |= 4;
            }
            if v3 >= level {
                mask |= 8;
            }
            if mask == 0 || mask == 15 {
                continue;
            }

            let e0 = || interp([x0, z0], [x1, z0], v0, v1); // bottom
            let e1 = || interp([x1, z0], [x1, z1], v1, v2); // right
            let e2 = || interp([x1, z1], [x0, z1], v2, v3); // top
            let e3 = || interp([x0, z1], [x0, z0], v3, v0); // left

            match mask {
                1 | 14 => segments.push((e3(), e0())),
                2 | 13 => segments.push((e0(), e1())),
                3 | 12 => segments.push((e3(), e1())),
                4 | 11 => segments.push((e1(), e2())),
                6 | 9 => segments.push((e0(), e2())),
                7 | 8 => segments.push((e3(), e2())),
                5 => {
                    let center = 0.25 * (v0 + v1 + v2 + v3);
                    if center >= level {
                        segments.push((e3(), e2()));
                        segments.push((e0(), e1()));
                    } else {
                        segments.push((e3(), e0()));
                        segments.push((e1(), e2()));
                    }
                }
                10 => {
                    let center = 0.25 * (v0 + v1 + v2 + v3);
                    if center >= level {
                        segments.push((e3(), e0()));
                        segments.push((e1(), e2()));
                    } else {
                        segments.push((e3(), e2()));
                        segments.push((e0(), e1()));
                    }
                }
                _ => {}
            }
        }
    }

    // Chain connected segments into smooth polylines
    let near = |a: [f64; 2], b: [f64; 2]| -> bool {
        (a[0] - b[0]).abs() < 1e-7 && (a[1] - b[1]).abs() < 1e-7
    };
    let mut polylines: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut used = vec![false; segments.len()];
    for i in 0..segments.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let mut line = vec![segments[i].0, segments[i].1];
        loop {
            let mut extended = false;
            let tail = *line.last().unwrap();
            let head = line[0];
            for j in 0..segments.len() {
                if used[j] {
                    continue;
                }
                let (a, b) = segments[j];
                if near(tail, a) {
                    line.push(b);
                    used[j] = true;
                    extended = true;
                    break;
                } else if near(tail, b) {
                    line.push(a);
                    used[j] = true;
                    extended = true;
                    break;
                } else if near(head, b) {
                    line.insert(0, a);
                    used[j] = true;
                    extended = true;
                    break;
                } else if near(head, a) {
                    line.insert(0, b);
                    used[j] = true;
                    extended = true;
                    break;
                }
            }
            if !extended {
                break;
            }
        }
        polylines.push(line);
    }
    polylines
}
