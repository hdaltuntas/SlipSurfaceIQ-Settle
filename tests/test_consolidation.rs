use slipsurface_settle::core::config::Drainage;
use slipsurface_settle::core::consolidation::{
    degree, degree_at, drainage_path, primary_strain, secondary_strain, time_factor, time_for,
};

#[test]
fn terzaghi_degree_boundary_and_milestones() {
    assert_eq!(degree(0.0), 0.0);
    assert!((degree(0.197) - 0.50).abs() < 2e-3);
    assert!((degree(0.848) - 0.90).abs() < 2e-3);
    assert!(degree(10.0) > 0.9999);
}

#[test]
fn time_factor_inverse_roundtrip() {
    for &u in &[0.05, 0.25, 0.50, 0.75, 0.90, 0.95] {
        let tv = time_factor(u).expect("valid U");
        assert!((degree(tv) - u).abs() < 1e-6, "roundtrip failed for U={u}");
    }
    assert!(time_factor(0.0).is_err());
    assert!(time_factor(1.0).is_err());
}

#[test]
fn drainage_path_double_vs_single_time_ratio() {
    let h = 6.0;
    let hd_double = drainage_path(h, Drainage::Double);
    let hd_single = drainage_path(h, Drainage::Single);
    assert!((hd_double - 3.0).abs() < 1e-12);
    assert!((hd_single - 6.0).abs() < 1e-12);

    let cv = 1.5;
    let t_double = time_for(0.90, cv, hd_double);
    let t_single = time_for(0.90, cv, hd_single);
    assert!((t_single / t_double - 4.0).abs() < 1e-9);
    assert!((degree_at(t_double, cv, hd_double) - 0.90).abs() < 1e-6);
}

#[test]
fn primary_and_secondary_strain_closed_form() {
    // Purely normally consolidated (OCR=1 -> sigma_p == sigma0)
    let eps_nc = primary_strain(100.0, 100.0, 100.0, 0.40, 0.05, 1.0);
    let expected_nc = 0.40 * 2.0_f64.log10() / 2.0;
    assert!((eps_nc - expected_nc).abs() < 1e-12);

    // Purely overconsolidated (sigma_f <= sigma_p)
    let eps_oc = primary_strain(100.0, 50.0, 200.0, 0.40, 0.05, 1.0);
    let expected_oc = 0.05 * 1.5_f64.log10() / 2.0;
    assert!((eps_oc - expected_oc).abs() < 1e-12);

    // Straddling sigma_p
    let eps_straddle = primary_strain(100.0, 200.0, 150.0, 0.40, 0.05, 1.0);
    let expected_straddle =
        (0.05 * (150.0_f64 / 100.0).log10() + 0.40 * (300.0_f64 / 150.0).log10()) / 2.0;
    assert!((eps_straddle - expected_straddle).abs() < 1e-12);

    // Secondary compression zero before t_p, logarithmic after
    assert_eq!(secondary_strain(2.0, 5.0, 0.01, 1.0), 0.0);
    let eps_sec = secondary_strain(50.0, 5.0, 0.01, 1.0);
    assert!((eps_sec - 0.005).abs() < 1e-12);
}
