//! D1 example from docs/ashtakavarga.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime,
    astro::{Body::*, De440s, Epoch},
    indian::{Chart, NodeModel},
};

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn only_classical_planets_and_ascendant_contribute() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let epoch = Epoch::new(birth, 0.355, 63.829).unwrap();
    let chart = |model| Chart::new(epoch, &kernel, 0., 51.5, model).unwrap();
    let av = chart(NodeModel::Mean).ashtakavarga();
    assert_eq!(av, chart(NodeModel::True).ashtakavarga());
    assert_eq!(
        av.bodies.each_ref().map(|p| p.body),
        [Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn]
    );
    // Skyfield directions in tests/luminaries.rs minus Lahiri give signs
    // 9, 7, 9, 8, 11, 1, 1. Count from these and Aries in Rao Tables 19–25.
    assert_eq!(av.sarva, [27, 25, 23, 28, 31, 34, 28, 26, 29, 25, 37, 24]);
    let sun = &av.bodies[0];
    assert_eq!(sun.bindus, [3, 4, 2, 4, 5, 5, 5, 3, 5, 3, 5, 4]);
    assert_eq!(sun.trikona, [0, 1, 0, 1, 2, 2, 3, 0, 2, 0, 3, 1]);
    // Taurus/Libra: empty/occupied, Gemini/Virgo: zero, Sagittarius/Pisces:
    // occupied/empty. Mercury and Sun share Sagittarius.
    assert_eq!(sun.ekadhipatya, [0, 0, 0, 1, 2, 2, 3, 0, 2, 0, 3, 0]);
    assert_eq!(sun.rashi_pinda, 4 + 2 * 10 + 2 * 6 + 3 * 7 + 2 * 9 + 3 * 11);
    assert_eq!(sun.graha_pinda, 2 * 5 + 3 * 5 + 2 * 5 + 3 * 8);
}
