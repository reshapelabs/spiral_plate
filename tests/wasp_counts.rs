use spiral_plate::{
    Interpolation::{Pchip, UniformArea},
    wasp::StandardLog::*,
};

// The printed tables use two significant digits with decimal ties rounded up.
// All published counts give at least 10 CFU/mL, so the rounding unit is integral.
fn displayed_cfu_ml(count: u64, volume_ul: f64) -> u64 {
    // Recover the table's integer nanolitres before division. Subtracting
    // cumulative volumes can otherwise push an exact decimal tie below halfway.
    let volume_nl = (volume_ul * 1000.0).round();
    let cfu_ml = count as f64 * 1_000_000.0 / volume_nl;
    let unit = 10_f64.powi(cfu_ml.log10().floor() as i32 - 1);
    ((cfu_ml / unit).round() * unit) as u64
}

// Exact integer reference for the printed values. The source volumes are
// expressed in nanolitres to keep decimal ties independent of floating point.
fn reference_cfu_ml(count: u64, volume_nl: u64) -> u64 {
    let numerator = count * 1_000_000;
    let unit = 10_u64.pow((numerator / volume_nl).ilog10() - 1);
    let denominator = volume_nl * unit;
    ((numerator + denominator / 2) / denominator) * unit
}

#[test]
fn standard_counting_tables() {
    // Don Whitley Scientific, WASP Counting Tables – Standard, S02401–S02403.
    // These ranges and integer reference results were checked against all 3,844
    // printed entries. Columns are 3c, 3b, 3a, 4c, 4b, 4a and the whole plate.
    let regions = [
        (33.9, 90.),
        (29.7, 90.),
        (25.5, 90.),
        (21.3, 90.),
        (17.1, 90.),
        (12.9, 90.),
        (12.9, 360.),
    ];
    for method in [Pchip, UniformArea] {
        let mut checked = 0;
        for (setting, volumes_nl, whole_plate) in [
            (Ul50, [540, 1370, 2640, 4570, 7500, 12500, 50000], 20..=215),
            (
                Ul100,
                [1080, 2700, 5280, 9100, 15000, 25000, 100000],
                20..=215,
            ),
            (
                Ul200,
                [2160, 5480, 10560, 18280, 30000, 50000, 200000],
                6..=199,
            ),
        ] {
            let model = setting.profile(method).unwrap();
            for ((inner, span), nl) in regions.into_iter().zip(volumes_nl) {
                let volume = model.volume_ul(inner, 38.1, span).unwrap();
                let counts = if span == 360. {
                    whole_plate.clone()
                } else {
                    35..=215
                };
                for count in counts {
                    assert_eq!(
                        displayed_cfu_ml(count, volume),
                        reference_cfu_ml(count, nl),
                        "{setting:?} {method:?} inner={inner} span={span} count={count}"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 3844);
    }
}
