use spiral_plate::{
    Error,
    Interpolation::{self, *},
    Profile,
};

const POINTS: &[(f64, f64)] = &[(1., 0.), (2., 4.), (4., 6.), (7., 6.), (8., 10.)];
const METHODS: [Interpolation; 2] = [UniformArea, Pchip];
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} vs {b}");
}

#[test]
fn boundaries_and_plateau() {
    for method in METHODS {
        let p = Profile::new(POINTS, method).unwrap();
        for &(r, v) in POINTS {
            assert_eq!(p.cumulative_ul(r), Ok(v));
        }
        assert_eq!(p.volume_ul(4., 7., 360.), Ok(0.));
        assert_eq!(p.volume_ul(1., 8., 360.), Ok(10.));
        assert_eq!(p.volume_ul(2., 8., 90.), Ok(1.5));
        assert_eq!(p.volume_ul(2., 2., 45.), Ok(0.));
        assert_eq!(p.volume_ul(2., 7., 0.), Ok(0.));
    }
}

#[test]
fn monotone_and_additive() {
    for method in METHODS {
        let p = Profile::new(POINTS, method).unwrap();
        let mut prev = 0.;
        for i in 0..=700 {
            let r = 1. + i as f64 / 100.;
            let current = p.cumulative_ul(r).unwrap();
            assert!(current >= prev);
            prev = current;
            close(
                p.volume_ul(1., r, 360.).unwrap()
                    + p.volume_ul(r, 8., 120.).unwrap()
                    + p.volume_ul(r, 8., 240.).unwrap(),
                10.,
            );
        }
    }
}

#[test]
fn unequal_intervals() {
    let p = Profile::new(POINTS, Pchip).unwrap();
    // Secants 4 and 1 give left endpoint slope 5 and shared slope 12/7.
    close(p.cumulative_ul(1.5).unwrap(), 2. + (5. - 12. / 7.) / 8.);
    close(p.cumulative_ul(3.).unwrap(), 5. + (12. / 7.) / 4.);
    close(p.cumulative_ul(7.5).unwrap(), 8. - 5. / 8.);
}

#[test]
fn single_band() {
    let points = &[(0., 0.), (4., 8.)];
    assert_eq!(
        Profile::new(points, UniformArea).unwrap().cumulative_ul(2.),
        Ok(2.)
    );
    assert_eq!(
        Profile::new(points, Pchip).unwrap().cumulative_ul(2.),
        Ok(4.)
    );
}

#[test]
fn invalid_inputs() {
    for method in METHODS {
        for points in [
            &[][..],
            &[(0., 0.)],
            &[(1., 0.), (1., 1.)],
            &[(0., 1.), (1., 2.)],
            &[(0., 0.), (1., -1.)],
            &[(0., 0.), (f64::NAN, 1.)],
            &[(-1., 0.), (1., 1.)],
        ] {
            assert_eq!(
                Profile::new(points, method).unwrap_err(),
                Error::InvalidCalibration
            );
        }
        let p = Profile::new(POINTS, method).unwrap();
        for r in [0., 9., f64::NAN, f64::INFINITY] {
            assert_eq!(p.cumulative_ul(r), Err(Error::InvalidRadius));
        }
        for angle in [-1., 361., f64::NAN] {
            assert_eq!(p.volume_ul(1., 8., angle), Err(Error::InvalidAngle));
        }
        assert_eq!(p.volume_ul(4., 1., 90.), Err(Error::InvalidRadius));
    }
}
