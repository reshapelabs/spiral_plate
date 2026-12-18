//! Emit the immutable 90 mm standard grid as JSON on stdout.
use spiral_plate::wasp::{CALIBRATION_REVISION, DIAMETERS_MM};

fn grid_json() -> String {
    let radii = DIAMETERS_MM.map(|diameter| diameter / 2.0);
    format!(
        r#"{{
  "schema_version": 1,
  "grid_id": "whitley-wasp-standard-90mm",
  "grid_version": 1,
  "source": {{
    "manufacturer": "Don Whitley Scientific",
    "model": "Whitley WASP Touch",
    "reference": "WASP Counting Tables - Standard, S02401-S02403, diagrams 1 and 3",
    "calibration_revision": {CALIBRATION_REVISION}
  }},
  "plate_diameter_mm": 90,
  "ring_radii_mm": {radii:?},
  "major_ring_indices": [0, 3, 6],
  "sector_only_ring_indices": [4, 5],
  "angle_origin": "positive_x",
  "angle_direction": "clockwise",
  "sector_count": 8,
  "sector_angle_deg": 45,
  "center_crossing_axes_deg": [0, 90],
  "counting_sector_start_deg": [135, 315],
  "bisect_counting_sectors": true,
  "regions": [
    {{ "id": "3c", "inner_ring": 5, "outer_ring": 6 }},
    {{ "id": "3b", "inner_ring": 4, "outer_ring": 6 }},
    {{ "id": "3a", "inner_ring": 3, "outer_ring": 6 }},
    {{ "id": "4c", "inner_ring": 2, "outer_ring": 6 }},
    {{ "id": "4b", "inner_ring": 1, "outer_ring": 6 }},
    {{ "id": "4a", "inner_ring": 0, "outer_ring": 6 }}
  ]
}}
"#
    )
}

fn main() {
    print!("{}", grid_json());
}

#[test]
fn export_matches_published_grid() {
    assert_eq!(
        grid_json(),
        include_str!("../grids/whitley-wasp-standard-90mm.v1.json")
    );
}
