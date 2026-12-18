//! Don Whitley Scientific, *WASP Counting Tables – Standard*, S02401–S02403.
//! Calibration revision 1 uses the manufacturer-supplied 90 mm grid dimensions.

use crate::{Error, Interpolation, Profile};

pub const CALIBRATION_REVISION: u32 = 1;
pub const DIAMETERS_MM: [f64; 7] = [25.8, 34.2, 42.6, 51.0, 59.4, 67.8, 76.2];

/// Standard logarithmic profiles for 90 mm plates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardLog {
    Ul50,
    Ul100,
    Ul200,
}

impl StandardLog {
    /// Manufacturer document number.
    pub fn source(self) -> &'static str {
        match self {
            Self::Ul50 => "S02401",
            Self::Ul100 => "S02402",
            Self::Ul200 => "S02403",
        }
    }

    /// Build a full-circle cumulative distribution from opposing sector totals.
    pub fn profile(self, method: Interpolation) -> Result<Profile, Error> {
        // Published cumulative µL from the outside inward (3c, 3b, 3a, 4c, 4b, 4a).
        let sectors = match self {
            Self::Ul50 => [0.54, 1.37, 2.64, 4.57, 7.50, 12.50],
            Self::Ul100 => [1.08, 2.70, 5.28, 9.10, 15.00, 25.00],
            Self::Ul200 => [2.16, 5.48, 10.56, 18.28, 30.00, 50.00],
        };
        // Two opposing 45° arcs cover one quarter of the circumference.
        let total = 4.0 * sectors[5];
        let mut points = DIAMETERS_MM.map(|diameter| (diameter / 2.0, total));
        for ((_, volume), sector) in points.iter_mut().zip(sectors.into_iter().rev()) {
            *volume -= 4.0 * sector;
        }
        Profile::new(&points, method)
    }
}
