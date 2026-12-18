#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

pub mod counting;
mod pchip;

/// Interpolation between measured boundaries. Both methods assume angular symmetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    /// Constant volume per unit area within each band.
    UniformArea,
    /// Shape-preserving cubic interpolation of cumulative volume in radius.
    Pchip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidCalibration,
    InvalidCentroid,
    InvalidRotation,
    InvalidRadius,
    InvalidAngle,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidCentroid => "centroid coordinates must be finite",
            Self::InvalidRotation => "rotation must be finite",
            Self::InvalidCalibration => {
                "expected increasing radii and nondecreasing cumulative volumes starting at zero"
            }
            Self::InvalidRadius => "radii must be ordered and within the calibrated range",
            Self::InvalidAngle => "angular span must be between 0 and 360 degrees",
        })
    }
}
impl std::error::Error for Error {}

/// A radial distribution with a fixed interpolation method.
#[derive(Debug, Clone)]
pub struct Profile {
    points: Vec<(f64, f64)>,
    slopes: Option<Vec<f64>>,
}

impl Profile {
    /// Points are (radius in mm, cumulative full-circle volume in µL), inner to outer.
    pub fn new(points: &[(f64, f64)], method: Interpolation) -> Result<Self, Error> {
        if points.len() < 2
            || points[0].0 < 0.0
            || points[0].1 != 0.0
            || points.iter().any(|(r, v)| !r.is_finite() || !v.is_finite())
            || points
                .windows(2)
                .any(|p| p[0].0 >= p[1].0 || p[0].1 > p[1].1)
        {
            return Err(Error::InvalidCalibration);
        }
        let slopes = match method {
            Interpolation::UniformArea => None,
            Interpolation::Pchip => Some(pchip::slopes(points)?),
        };
        Ok(Self {
            points: points.to_vec(),
            slopes,
        })
    }

    /// Full-circle volume from the inner boundary through radius r, in mm.
    pub fn cumulative_ul(&self, r: f64) -> Result<f64, Error> {
        let i = self.points.partition_point(|&(x, _)| x < r);
        if i == self.points.len() || !r.is_finite() {
            return Err(Error::InvalidRadius);
        }
        let (b, high) = self.points[i];
        if r == b {
            return Ok(high);
        }
        if i == 0 {
            return Err(Error::InvalidRadius);
        }
        let (a, low) = self.points[i - 1];
        let h = b - a;
        let t = (r - a) / h;
        let delta = high - low;
        let offset = match &self.slopes {
            None => delta * t * ((r / b + a / b) / (1.0 + a / b)),
            Some(m) => {
                let u = 1.0 - t;
                delta * t * t * (3.0 - 2.0 * t) + t * u * (u * (h * m[i - 1]) - t * (h * m[i]))
            }
        };
        Ok((low + offset).clamp(low, high))
    }

    /// Volume in an annular sector. The span can combine disjoint arcs at the same radii.
    pub fn volume_ul(&self, inner_mm: f64, outer_mm: f64, span_deg: f64) -> Result<f64, Error> {
        if !(0.0..=360.0).contains(&span_deg) {
            return Err(Error::InvalidAngle);
        }
        if inner_mm > outer_mm {
            return Err(Error::InvalidRadius);
        }
        Ok(
            (self.cumulative_ul(outer_mm)? - self.cumulative_ul(inner_mm)?).max(0.0)
                * (span_deg / 360.0),
        )
    }
}

/// Manufacturer calibration profiles for the Whitley WASP Touch.
pub mod wasp;

impl Profile {
    /// Coefficients in ascending powers of t = (radius - left) / (right - left)
    /// for each consecutive pair of calibration radii.
    pub fn coefficients(&self) -> impl Iterator<Item = [f64; 4]> + '_ {
        self.points.windows(2).enumerate().map(|(i, pair)| {
            let [(a, low), (b, high)] = [pair[0], pair[1]];
            let h = b - a;
            let delta = high - low;
            match &self.slopes {
                Some(m) => {
                    let left = h * m[i];
                    let right = h * m[i + 1];
                    [
                        low,
                        left,
                        3.0 * delta - 2.0 * left - right,
                        left + right - 2.0 * delta,
                    ]
                }
                None => {
                    let ratio = a / b;
                    let linear = delta * (2.0 * ratio / (1.0 + ratio));
                    [low, linear, delta - linear, 0.0]
                }
            }
        })
    }
}
