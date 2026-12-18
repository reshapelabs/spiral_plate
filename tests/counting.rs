use spiral_plate::{Error, wasp::StandardLog::*};

#[test]
fn stops_on_first_side_then_includes_matching_opposite_bands() {
    let mut points = vec![[-35., 1.]; 19];
    points.extend([[35., -1.]; 25]);
    points.extend([[-31., 1.]; 3]);
    points.extend([[31., -1.], [26., -1.], [0., 30.]]);
    let result = Ul100.select(&points, 0., false).unwrap();
    assert_eq!(result.region, "3b");
    assert_eq!(
        result.band_counts,
        [[19, 3, 0, 0, 0, 0], [25, 1, 1, 0, 0, 0]]
    );
    assert_eq!(result.indices, (0..48).collect::<Vec<_>>());
    assert!((result.volume_ul - 2.7).abs() < 1e-12);
    let reversed = Ul100.select(&points, 0., true).unwrap();
    assert_eq!(reversed.region, "3c");
    assert_eq!(reversed.indices.len(), 44);
    assert_eq!(
        reversed.indices,
        Ul100.select(&points, 180., false).unwrap().indices
    );
}

#[test]
fn fallback_uses_combined_count_and_only_in_grid_objects() {
    let mut points = vec![[-15., 1.]; 10];
    points.extend([[15., -1.]; 9]);
    points.extend([[0., 0.], [0., 38.1], [0., 12.9], [40., 0.]]);
    let result = Ul200.select(&points, 0., false).unwrap();
    assert_eq!(result.region, "total");
    assert_eq!(result.volume_ul, 200.);
    assert_eq!(&result.indices[19..], &[20, 21]);
    points.push([15., -1.]);
    let result = Ul200.select(&points, 0., false).unwrap();
    assert_eq!(result.region, "4a");
    assert_eq!(result.indices.len(), 20);
    assert_eq!(result.volume_ul, 50.);
}

#[test]
fn angular_edges_are_half_open_and_shared_radii_belong_outward() {
    let points = [[-25., 25.], [-35., 0.], [25., -25.], [35., 0.]];
    let result = Ul50.select(&points, 0., false).unwrap();
    assert_eq!(result.band_counts, [[1, 0, 0, 0, 0, 0]; 2]);
    let result = Ul50.select(&[[33.9, 0.]; 20], 22.5, true).unwrap();
    assert_eq!(result.region, "3c");
    assert_eq!(
        Ul50.select(&[], f64::NAN, false),
        Err(Error::InvalidRotation)
    );
    assert_eq!(
        Ul50.select(&[[0., f64::INFINITY]], 0., false),
        Err(Error::InvalidCentroid)
    );
}
