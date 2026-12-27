//! Skyfield cross-check for both tropical charts. See docs/relationships.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime,
    astro::{Body::*, De440s, Epoch, estimate_time},
    western::{Chart, CompositeHouses, HouseSystem, StaticAspect},
};

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn cross_chart_and_midpoint_aspects() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let chart = |label, east, lat, system| {
        let time = DateTime::parse_from_rfc3339(label).unwrap();
        let t = estimate_time(time).unwrap();
        let epoch = Epoch::new(time, t.ut1_minus_clock_seconds, t.delta_t_seconds).unwrap();
        Chart::new(epoch, &kernel, east, lat, system).unwrap()
    };
    let a = chart("2000-01-01T12:00:00Z", 0., 51.5, HouseSystem::Placidus);
    let b = chart("2024-04-01T12:00:00Z", 120., 30., HouseSystem::WholeSign);
    let ab = a.synastry(&b, 2.).unwrap();
    let ba = b.synastry(&a, 2.).unwrap();
    let angles = |hits: &[StaticAspect]| {
        hits.iter()
            .map(|h| (h.a, h.b, h.angle_deg))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        angles(&ab.aspects),
        [
            (Sun, Sun, 90),
            (Moon, Saturn, 120),
            (Venus, Pluto, 60),
            (Mars, Mercury, 60),
            (Jupiter, Mercury, 0),
            (Neptune, Pluto, 0),
            (Pluto, Sun, 120),
        ]
    );
    assert!((ab.aspects[0].orb_deg - 1.87687352).abs() < 1e-6);
    assert_eq!(ab.aspects.len(), ba.aspects.len());
    for &hit in &ab.aspects {
        assert!(ba.aspects.contains(&StaticAspect {
            a: hit.b,
            b: hit.a,
            ..hit
        }));
    }
    assert_eq!(ab.overlays.len(), 10);
    for (p, q) in ab.overlays.iter().zip(ba.overlays) {
        assert_eq!((p.body, p.a_in_b, p.b_in_a), (q.body, q.b_in_a, q.a_in_b));
        let lon = a.placement(p.body).unwrap().planet.position.tropical_deg;
        assert_eq!(b.houses.house_of(lon), Some(p.a_in_b));
    }

    let c = a
        .midpoint_composite(&b, CompositeHouses::Equal, 2.)
        .unwrap();
    assert_eq!(
        c,
        b.midpoint_composite(&a, CompositeHouses::Equal, 2.)
            .unwrap()
    );
    assert_eq!(
        angles(&c.aspects),
        [(Mercury, Neptune, 0), (Jupiter, Pluto, 120)]
    );
    // Argument of the sum of two unit vectors from the Skyfield longitudes.
    let expected = [
        326.30735935,
        248.84221426,
        329.54854584,
        298.51692186,
        332.68161309,
        36.35683579,
        12.02554381,
        2.80945743,
        330.55900673,
        276.66414799,
    ];
    assert_eq!(c.bodies.len(), expected.len());
    for (p, lon) in c.bodies.iter().zip(expected) {
        assert!((p.tropical_deg - lon).abs() < 1e-6, "{p:?}");
    }
}
