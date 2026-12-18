//! Selection of already segmented objects on the standard WASP counting grid.
use crate::{
    Error, Interpolation,
    wasp::{DIAMETERS_MM, StandardLog},
};

pub const COUNTING_REVISION: u32 = 1;
pub const REGIONS: [&str; 6] = ["3c", "3b", "3a", "4c", "4b", "4a"];
pub const STARTS_DEG: [u16; 2] = [135, 315];
pub const SPAN_DEG: u16 = 45;

/// Counts by grid side in STARTS_DEG order, then by individual band in REGIONS order.
#[derive(Debug, PartialEq)]
pub struct Selection {
    pub region: &'static str,
    pub band_counts: [[usize; 6]; 2],
    pub indices: Vec<usize>,
    pub volume_ul: f64,
}

impl StandardLog {
    /// Select input indices from (x, y) centroids in mm relative to the grid center.
    /// Positive y points down. Rotation is clockwise in degrees. The second
    /// sector can be used as the starting side without rotating the grid.
    pub fn select(
        self,
        centroids_mm: &[[f64; 2]],
        rotation_deg: f64,
        start_second: bool,
    ) -> Result<Selection, Error> {
        if !rotation_deg.is_finite() {
            return Err(Error::InvalidRotation);
        }
        let radii = DIAMETERS_MM.map(|d| d / 2.);
        let mut counts = [[0; 6]; 2];
        let mut objects = Vec::new();
        for (index, &[x, y]) in centroids_mm.iter().enumerate() {
            if !x.is_finite() || !y.is_finite() {
                return Err(Error::InvalidCentroid);
            }
            let r = x.hypot(y);
            if !(radii[0]..=radii[6]).contains(&r) {
                continue;
            }
            // Shared radial boundaries belong to the band farther from the center.
            let band = radii[1..6].iter().filter(|&&edge| edge > r).count();
            let angle = y.atan2(x).to_degrees() - rotation_deg.rem_euclid(360.);
            let side = STARTS_DEG.iter().position(|&start| {
                (angle - f64::from(start)).rem_euclid(360.) < f64::from(SPAN_DEG)
            });
            if let Some(s) = side {
                counts[s][band] += 1;
            }
            objects.push((index, band, side));
        }
        let mut cumulative = 0;
        let last = counts[usize::from(start_second)]
            .iter()
            .position(|n| {
                cumulative += n;
                cumulative >= 20
            })
            .unwrap_or(5);
        let whole = last == 5 && counts.iter().flatten().sum::<usize>() < 20;
        let indices = objects
            .into_iter()
            .filter_map(|(i, b, s)| (whole || (s.is_some() && b <= last)).then_some(i))
            .collect();
        let region = if whole { "total" } else { REGIONS[last] };
        let span = if whole {
            360.
        } else {
            2. * f64::from(SPAN_DEG)
        };
        // Only calibrated boundaries are queried, so interpolation has no effect.
        let volume_ul =
            self.profile(Interpolation::UniformArea)?
                .volume_ul(radii[5 - last], radii[6], span)?;
        Ok(Selection {
            region,
            band_counts: counts,
            indices,
            volume_ul,
        })
    }
}
