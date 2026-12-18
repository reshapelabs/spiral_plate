use crate::Error;

// One-sided quadratic derivative limited to preserve a nondecreasing profile.
fn endpoint(h: f64, next_h: f64, d: f64, next_d: f64) -> f64 {
    (d + h / (h + next_h) * (d - next_d)).clamp(0.0, 3.0 * d)
}

pub fn slopes(points: &[(f64, f64)]) -> Result<Vec<f64>, Error> {
    let mut bands = Vec::new();
    for p in points.windows(2) {
        let h = p[1].0 - p[0].0;
        let d = (p[1].1 - p[0].1) / h;
        if !(3.0 * d).is_finite() || !(3.0 * h).is_finite() {
            return Err(Error::InvalidCalibration);
        }
        bands.push((h, d));
    }
    let n = bands.len();
    if n == 1 {
        return Ok(vec![bands[0].1; 2]);
    }
    let mut out = Vec::with_capacity(points.len());
    let (a, b) = (bands[0], bands[1]);
    out.push(endpoint(a.0, b.0, a.1, b.1));
    for pair in bands.windows(2) {
        let (left, dl) = pair[0];
        let (right, dr) = pair[1];
        // Weighted harmonic mean. A flat interval fixes both adjacent slopes at zero.
        out.push(if dl == 0.0 || dr == 0.0 {
            0.0
        } else {
            let w = (1.0 + right / (left + right)) / 3.0;
            let scale = dl.min(dr);
            scale / (w * (scale / dl) + (1.0 - w) * (scale / dr))
        });
    }
    let (a, b) = (bands[n - 1], bands[n - 2]);
    out.push(endpoint(a.0, b.0, a.1, b.1));
    Ok(out)
}
