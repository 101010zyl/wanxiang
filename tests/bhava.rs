//! Synthetic J2000 TT case derived in docs/bhava.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime,
    astro::{Body::*, De440s, Epoch},
};

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn j2000_rulers_and_signed_aspects() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let t = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let strengths = Epoch::new(t, 0., 0.)
        .unwrap()
        .shadbala(&kernel, 0., 0.)
        .unwrap();
    let houses = strengths.bhava_bala().unwrap();
    // Mercury shares Sagittarius with the Sun. It still adds its full aspect.
    assert!(!strengths.bodies[2].benefic);
    let lords = [
        Jupiter, Mars, Venus, Mercury, Moon, Sun, Mercury, Venus, Mars, Jupiter, Saturn, Saturn,
    ];
    let aspects = [
        32.01894054,
        -2.37453992,
        12.86232641,
        64.91650574,
        40.81323472,
        44.05179672,
        25.06180119,
        31.38515367,
        24.03205465,
        42.94165772,
        3.34533540,
        22.32488901,
    ];
    for (i, h) in houses.into_iter().enumerate() {
        assert_eq!(h.house, i as u8 + 1);
        assert_eq!(h.sign, (i as u8 + 11) % 12 + 1);
        assert_eq!(h.lord, lords[i]);
        let ruler = strengths.bodies.iter().find(|p| p.body == h.lord).unwrap();
        assert_eq!(h.adhipati, ruler.total_virupas());
        assert!((h.drik - aspects[i]).abs() < 1e-6, "{h:?}");
        assert_eq!(h.total_virupas(), h.adhipati + h.dig + h.drik);
        assert_eq!(h.rupas(), h.total_virupas() / 60.);
    }
    assert!((houses[0].madhya_deg - 347.52067717).abs() < 1e-7);
    assert!((houses[0].total_virupas() - 588.39001328).abs() < 1e-6);
}
