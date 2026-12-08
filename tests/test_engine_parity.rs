use slipsurface_settle::core::config::{
    Behaviour, ImmediateMethod, ProjectConfig, Rigidity, Shape, SoilLayerInput, StressMethod,
};
use slipsurface_settle::core::engine::{SettleError, SettlementAnalysis, Warning};

fn assert_near(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: actual={actual:.9}, expected={expected:.9}, diff={:.9} > {tol}",
        (actual - expected).abs()
    );
}

#[test]
fn golden_parity_all_six_python_baselines() {
    struct Golden {
        name: &'static str,
        build: fn(&mut ProjectConfig),
        q_net: f64,
        z_limit: f64,
        imm: f64,
        cons: f64,
        sec: f64,
        total: f64,
        at_life: f64,
        dist: Option<f64>,
    }

    let cases = [
        Golden {
            name: "default_rect",
            build: |_| {},
            q_net: 73.0,
            z_limit: 15.75,
            imm: 42.921686,
            cons: 76.088850,
            sec: 22.728651,
            total: 141.739188,
            at_life: 141.739188,
            dist: Some(0.01699152090529426),
        },
        Golden {
            name: "circle",
            build: |c| {
                c.foundation.shape = Shape::Circle;
                c.foundation.b = 6.0;
            },
            q_net: 73.0,
            z_limit: 10.50,
            imm: 24.938681,
            cons: 23.728495,
            sec: 10.785357,
            total: 59.452533,
            at_life: 59.452533,
            dist: Some(0.00994820802670952),
        },
        Golden {
            name: "strip",
            build: |c| {
                c.foundation.shape = Shape::Strip;
                c.foundation.b = 4.0;
            },
            q_net: 73.0,
            z_limit: 14.00,
            imm: 27.678454,
            cons: 35.971942,
            sec: 14.689259,
            total: 78.339655,
            at_life: 78.339655,
            dist: Some(0.012176346069845507),
        },
        Golden {
            name: "embankment",
            build: |c| {
                c.foundation.shape = Shape::Embankment;
            },
            q_net: 80.0,
            z_limit: 21.00,
            imm: 56.940717,
            cons: 145.611292,
            sec: 25.408448,
            total: 227.960458,
            at_life: 227.960457,
            dist: None,
        },
        Golden {
            name: "schmertmann",
            build: |c| {
                c.options.immediate_method = ImmediateMethod::Schmertmann;
            },
            q_net: 73.0,
            z_limit: 15.75,
            imm: 40.494108,
            cons: 76.088850,
            sec: 22.728651,
            total: 139.311609,
            at_life: 139.311609,
            dist: Some(0.016670413680719684),
        },
        Golden {
            name: "rigid_2to1",
            build: |c| {
                c.options.rigidity = Rigidity::Rigid;
                c.options.stress_method = StressMethod::TwoToOne;
            },
            q_net: 73.0,
            z_limit: 14.50,
            imm: 27.013427,
            cons: 36.943678,
            sec: 15.582525,
            total: 79.539630,
            at_life: 79.539630,
            dist: None,
        },
    ];

    for g in cases {
        let mut cfg = ProjectConfig::default();
        (g.build)(&mut cfg);
        let mut analysis = SettlementAnalysis::from_config(cfg).expect(g.name);
        let res = analysis.run().expect(g.name);
        let gov = res
            .points
            .iter()
            .find(|p| p.key == res.governing)
            .expect("governing point");

        assert_near(res.q_net, g.q_net, 1e-4, &format!("{}.q_net", g.name));
        assert_near(res.z_limit, g.z_limit, 1e-4, &format!("{}.z_limit", g.name));
        assert_near(gov.immediate, g.imm, 1e-4, &format!("{}.imm", g.name));
        assert_near(gov.consolidation, g.cons, 1e-4, &format!("{}.cons", g.name));
        assert_near(gov.secondary, g.sec, 1e-4, &format!("{}.sec", g.name));
        assert_near(gov.total, g.total, 1e-4, &format!("{}.total", g.name));
        assert_near(res.at_life, g.at_life, 1e-4, &format!("{}.at_life", g.name));

        match (res.distortion, g.dist) {
            (Some(a), Some(e)) => assert_near(a, e, 1e-7, &format!("{}.dist", g.name)),
            (None, None) => {}
            other => panic!("{}: distortion mismatch {:?}", g.name, other),
        }
    }
}

#[test]
fn compensated_foundation_and_swapped_dimensions_warnings() {
    let mut cfg = ProjectConfig::default();
    cfg.foundation.b = 12.0;
    cfg.foundation.l = 6.0;
    cfg.foundation.q = 20.0; // Less than gamma * Df = 18 * 1.5 = 27 kPa
    let mut analysis = SettlementAnalysis::from_config(cfg).unwrap();
    let res = analysis.run().unwrap();

    assert!(res.compensated);
    assert_eq!(res.total, 0.0);
    assert!(res.warnings.contains(&Warning::Swapped));
    assert!(res.warnings.contains(&Warning::Compensated));
}

#[test]
fn closed_form_uniform_elastic_layer_check() {
    // Very wide strip approximating 1D elastic compression when B >> H (2:1 spread ~ 1.0)
    let mut cfg = ProjectConfig::default();
    cfg.foundation.shape = Shape::Strip;
    cfg.foundation.b = 10_000.0;
    cfg.foundation.df = 0.0;
    cfg.foundation.q = 100.0;
    cfg.foundation.net_pressure = false;
    cfg.options.stress_method = StressMethod::TwoToOne;
    cfg.options.depth_ratio = 0.0;
    cfg.options.sublayer = 0.5;
    cfg.soil_profile = vec![SoilLayerInput {
        name: "Sand".to_string(),
        thickness: 10.0,
        behaviour: Behaviour::Granular,
        gamma: 18.0,
        gamma_sat: 20.0,
        e_mpa: 20.0,
        nu: 0.0,
        ..Default::default()
    }];
    let mut analysis = SettlementAnalysis::from_config(cfg).unwrap();
    let res = analysis.run().unwrap();
    // 1D strain = q * H / E = 100 * 10 / 20_000 = 0.05 m = 50 mm
    assert!((res.total - 50.0).abs() < 0.25, "total={}", res.total);
}

#[test]
fn input_validation_errors() {
    let mut cfg = ProjectConfig::default();
    cfg.foundation.b = 0.0;
    assert_eq!(
        SettlementAnalysis::from_config(cfg.clone()).unwrap_err(),
        SettleError::Dimensions
    );

    cfg = ProjectConfig::default();
    cfg.foundation.q = -5.0;
    assert_eq!(
        SettlementAnalysis::from_config(cfg.clone()).unwrap_err(),
        SettleError::Pressure
    );

    cfg = ProjectConfig::default();
    cfg.options.design_life = 0.0;
    assert_eq!(
        SettlementAnalysis::from_config(cfg.clone()).unwrap_err(),
        SettleError::Life
    );

    cfg = ProjectConfig::default();
    cfg.soil_profile.clear();
    assert_eq!(
        SettlementAnalysis::from_config(cfg).unwrap_err(),
        SettleError::NoLayers
    );
}
