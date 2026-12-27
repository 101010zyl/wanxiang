//! D1 combinations from the Skyfield reference in tests/luminaries.rs.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime,
    astro::{Body::*, De440s, Epoch},
    indian::{Chart, NodeModel, Yoga::*, YogaMatch},
};

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn venus_between_moon_and_sun() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let epoch = Epoch::new(birth, 0.355, 63.829).unwrap();
    for model in [NodeModel::Mean, NodeModel::True] {
        let chart = Chart::new(epoch, &kernel, 0., 51.5, model).unwrap();
        // Subtracting the Lahiri offset gives signs 9, 7, 9, 8, 11, 1, 1.
        assert_eq!(
            chart.yogas(),
            [
                YogaMatch {
                    yoga: Sunapha,
                    bodies: vec![Moon, Venus]
                },
                YogaMatch {
                    yoga: Vosi,
                    bodies: vec![Sun, Venus]
                },
            ]
        );
    }
}
