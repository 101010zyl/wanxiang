//! Synthetic J2000 TT example and weights from docs/strength.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime,
    astro::{Body::*, De440s, Epoch},
    indian::{Chart, NodeModel},
};

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn vimsopaka_does_not_depend_on_site_or_nodes() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let t = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let epoch = Epoch::new(t, 0., 0.).unwrap();
    let a = Chart::new(epoch, &kernel, 0., 51.5, NodeModel::Mean).unwrap();
    let b = Chart::new(epoch, &kernel, 120., -34., NodeModel::True).unwrap();
    for row in a.bodies() {
        let body = row.planet.body;
        let score = a.vimsopaka(body).unwrap();
        assert_eq!(Some(&score), b.vimsopaka(body).as_ref());
        assert_eq!(score.divisions[0].sign, row.placement.d1_sign);
        assert_eq!(score.divisions[5].sign, row.placement.d9_sign);
    }
    let sun = a.vimsopaka(Sun).unwrap();
    assert_eq!(
        sun.divisions.map(|v| v.points),
        [10, 18, 18, 7, 10, 20, 10, 7, 20, 18, 7, 7, 10, 5, 10, 7]
    );
    assert_eq!(
        [
            sun.shadvarga,
            sun.saptavarga,
            sun.dashavarga,
            sun.shodashavarga
        ],
        [14.6, 12.575, 11.725, 12.475]
    );
    assert_eq!(a.vimsopaka(Neptune), None);
}
