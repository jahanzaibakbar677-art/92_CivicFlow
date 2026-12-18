//! Minimal geography helpers; no external map service is required.

const EARTH_RADIUS_M: f64 = 6_371_000.0;

pub fn distance_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (lat1, lat2) = (a.0.to_radians(), b.0.to_radians());
    let d_lat = lat2 - lat1;
    let d_lng = (b.1 - a.1).to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lng / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

/// (min_lat, max_lat, min_lng, max_lng) enclosing the circle; used as an indexable
/// pre-filter. Not intended for areas that cross the antimeridian or poles.
pub fn bounding_box(lat: f64, lng: f64, radius_m: f64) -> (f64, f64, f64, f64) {
    let d_lat = (radius_m / EARTH_RADIUS_M).to_degrees();
    let d_lng = d_lat / lat.to_radians().cos().abs().max(0.01);
    (lat - d_lat, lat + d_lat, lng - d_lng, lng + d_lng)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_of_a_millidegree_is_about_111_metres() {
        let d = distance_m((31.5, 74.3), (31.501, 74.3));
        assert!((d - 111.2).abs() < 1.0, "{d}");
    }

    #[test]
    fn box_contains_the_radius() {
        let (a, b, c, d) = bounding_box(31.5, 74.3, 500.0);
        assert!(distance_m((31.5, 74.3), (a, 74.3)) >= 499.0);
        assert!(distance_m((31.5, 74.3), (31.5, d)) >= 499.0);
        assert!(a < b && c < d);
    }
}
