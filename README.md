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

## Whitley WASP Touch

The 90 mm standard logarithmic profiles preserve the separate 50, 100 and
200 µL tables. The library uses the manufacturer's grid dimensions.
The interpolation between boundaries is a modeling assumption.

```rust
use spiral_plate::{Interpolation, wasp::StandardLog};

let profile = StandardLog::Ul100.profile(Interpolation::Pchip)?;
assert!((profile.volume_ul(29.7, 38.1, 90.0)? - 2.70).abs() < 1e-9);
# Ok::<(), spiral_plate::Error>(())
```

## Attribution and license

Don Whitley Scientific supplied the ring dimensions and the numerical values
in *WASP Counting Tables – Standard* (S02401, S02402, S02403).
The MIT license applies to the software. The manufacturer's original documents
are excluded from this repository.

## Counting grid for UI overlays

Copy [the versioned JSON](grids/whitley-wasp-standard-90mm.v1.json) into the
consumer. No Rust runtime or network request is required. Keep published files
immutable. Use a new grid version and filename for corrections. The schema
version describes the JSON structure independently of the grid version.

For an SVG overlay, use `viewBox="-45 -45 90 90"` with the plate centered at
the origin. Ring indices start at zero and increase outwards. Angles start
at the right and increase clockwise.

- Draw full circles except for the sector-only rings. Draw those arcs in the
  two counting sectors. The major rings identify the three bold circles.
- Draw eight equally spaced radial lines. The horizontal and vertical lines
  cross the center. The diagonal lines stop at the innermost ring.
- Bisect each counting sector only between the innermost and outermost rings.
  Each region spans both sectors from its inner ring to its outer ring.
  For a band label, use the strip immediately outside the region's inner ring.

Run `cargo run --quiet --example export_grid` to print the JSON.
Run `cargo test --all-targets` to verify the checked-in copy.
