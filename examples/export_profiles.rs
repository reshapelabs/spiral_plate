//! Generate the Python package's normalized polynomial coefficients.
use spiral_plate::{
    Interpolation::{Pchip, UniformArea},
    wasp::{CALIBRATION_REVISION, DIAMETERS_MM, StandardLog::*},
};

fn profiles_json() -> String {
    let radii = DIAMETERS_MM.map(|d| d / 2.0);
    let mut entries = Vec::new();
    for setting in [Ul50, Ul100, Ul200] {
        let model = setting.profile(Pchip).unwrap();
        let volumes = radii.map(|r| model.cumulative_ul(r).unwrap());
        let total = volumes.last().unwrap();
        let source = setting.source();
        let pchip: Vec<_> = model.coefficients().collect();
        let area: Vec<_> = setting
            .profile(UniformArea)
            .unwrap()
            .coefficients()
            .collect();
        entries.push(format!(
            r#"    "{total}": {{
      "source": "{source}",
      "cumulative_ul": {volumes:?},
      "pchip": {pchip:?},
      "uniform_area": {area:?}
    }}"#
        ));
    }
    let profiles = entries.join(",\n");
    format!(
        r#"{{
  "calibration_revision": {CALIBRATION_REVISION},
  "radii_mm": {radii:?},
  "profiles": {{
{profiles}
  }}
}}
"#
    )
}

fn main() {
    print!("{}", profiles_json());
}

#[test]
fn python_data_is_current() {
    assert_eq!(
        profiles_json(),
        include_str!("../python/spiral_plate/profiles.json")
    );
}

#[test]
fn normalized_polynomials_match_rust_evaluator() {
    for setting in [Ul50, Ul100, Ul200] {
        for method in [Pchip, UniformArea] {
            let model = setting.profile(method).unwrap();
            for (pair, [a, b, c, d]) in DIAMETERS_MM.windows(2).zip(model.coefficients()) {
                for step in 0..=100 {
                    let t = step as f64 / 100.0;
                    let r = (pair[0] + t * (pair[1] - pair[0])) / 2.0;
                    let actual = a + t * (b + t * (c + t * d));
                    let expected = model.cumulative_ul(r).unwrap();
                    assert!(
                        (actual - expected).abs() < 1e-12,
                        "{setting:?} {method:?} r={r}"
                    );
                }
            }
        }
    }
}
