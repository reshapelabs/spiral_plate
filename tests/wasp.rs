use spiral_plate::{
    Interpolation::{Pchip, UniformArea},
    wasp::StandardLog::*,
};

#[test]
fn standard_tables_and_totals() {
    // Reference values in mL as printed on pages 2–8, 10–16 and 18–24.
    let radii = [33.9, 29.7, 25.5, 21.3, 17.1, 12.9];
    for (setting, total, table_ml) in [
        (
            Ul50,
            50.,
            [0.00054, 0.00137, 0.00264, 0.00457, 0.00750, 0.0125],
        ),
        (
            Ul100,
            100.,
            [0.00108, 0.0027, 0.00528, 0.0091, 0.015, 0.025],
        ),
        (
            Ul200,
            200.,
            [0.00216, 0.00548, 0.01056, 0.01828, 0.03, 0.05],
        ),
    ] {
        for method in [UniformArea, Pchip] {
            let model = setting.profile(method).unwrap();
            for (r, expected) in radii.into_iter().zip(table_ml) {
                let v = model.volume_ul(r, 38.1, 90.).unwrap();
                assert!(
                    (v - expected * 1000.).abs() < 1e-9,
                    "{setting:?} {method:?} r={r} v={v}"
                );
            }
            assert_eq!(model.volume_ul(12.9, 38.1, 360.).unwrap(), total);
        }
    }
}
