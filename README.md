# spiral_plate

A dependency-free Rust library for estimating volume in annular sectors from cumulative radial measurements.

Supply pairs of radius (mm) and cumulative volume (µL) across the full circumference.
The first point marks the inner boundary with zero volume. The last point gives the total.
Radii must increase strictly. Cumulative volumes may stay constant or increase.

```rust
use spiral_plate::{Interpolation, Profile};

// Illustrative data only.
let points = [(2.0, 0.0), (5.0, 8.0), (9.0, 12.0)];
let profile = Profile::new(&points, Interpolation::Pchip)?;
assert_eq!(profile.volume_ul(5.0, 9.0, 90.0)?, 1.0);
# Ok::<(), spiral_plate::Error>(())
```

Both methods return the supplied values at the boundaries. Between boundaries,
`UniformArea` interpolates linearly in squared radius, while `Pchip` uses a
monotone piecewise cubic in radius. Both assume uniform distribution around
the circumference. Neither reconstructs a physical spiral path.

The library rejects requests outside the calibrated interval. Keep the instrument,
configuration, data source, calibration revision, crate version and interpolation
method with any recorded results. The example uses fictional data.

Run `cargo test` to check the library and documentation.
