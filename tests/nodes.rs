//! Lunar node checks using ERFA and Skyfield as described in docs/nodes.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime,
    astro::{De440s, Epoch, LunarNodes, Motion, Nakshatra, estimate_time},
};

fn at(label: &str) -> Epoch {
    let birth = DateTime::parse_from_rfc3339(label).unwrap();
    let t = estimate_time(birth).unwrap();
    Epoch::new(birth, t.ut1_minus_clock_seconds, t.delta_t_seconds).unwrap()
}

const LIMITS: [&str; 2] = [
    "1900-01-01T00:00:00+23:59",
    "2052-12-31T23:59:59.999999999-23:59",
];

fn check_pair(epoch: Epoch, nodes: LunarNodes) {
    let (a, d) = (nodes.ascending, nodes.descending);
    for p in [a, d] {
        assert_eq!(p.latitude_deg, 0.0);
        assert!((0.0..360.0).contains(&p.tropical_deg));
        assert!((0.0..360.0).contains(&p.lahiri_deg));
        assert!(
            ((p.tropical_deg - p.lahiri_deg).rem_euclid(360.0) - epoch.lahiri_deg()).abs() < 1e-12
        );
    }
    assert!(((a.tropical_deg - d.tropical_deg).abs() - 180.0).abs() < 1e-12);
    assert!(((a.lahiri_deg - d.lahiri_deg).abs() - 180.0).abs() < 1e-12);
    assert!(nodes.tropical_deg_per_day.is_finite());
    assert!(nodes.lahiri_deg_per_day.is_finite());
}

#[test]
fn mean_nodes_at_noon_and_civil_limits() {
    let mean = at("2000-01-01T12:00:00Z").mean_nodes();
    assert_eq!(mean, at("2000-01-01T07:00:00-05:00").mean_nodes());
    assert!((mean.ascending.tropical_deg - 125.0406456729).abs() < 1e-10);
    assert!((mean.ascending.lahiri_deg - 101.1874233142).abs() < 1e-10);
    assert!((mean.tropical_deg_per_day + 0.0529517161).abs() < 1e-9);
    assert!((mean.lahiri_deg_per_day + 0.0529920119).abs() < 1e-9);
    for epoch in LIMITS.map(at) {
        let nodes = epoch.mean_nodes();
        check_pair(epoch, nodes);
        assert_eq!(nodes.tropical_motion(), Motion::Retrograde);
        assert_eq!(nodes.lahiri_motion(), Motion::Retrograde);
    }
}

#[test]
fn mean_rates_wrap_in_each_zodiac() {
    let tropical = at("2025-01-29T06:49:53Z").mean_nodes();
    assert!(tropical.ascending.tropical_deg < 1e-6);
    assert!((tropical.tropical_deg_per_day + 0.0529331555).abs() < 1e-9);
    let lahiri = at("2023-10-30T11:06:47Z").mean_nodes();
    assert!(lahiri.ascending.lahiri_deg > 359.999999);
    assert!((lahiri.lahiri_deg_per_day + 0.0529919888).abs() < 1e-9);
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn osculating_nodes_and_turn() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let nodes = |epoch: Epoch| epoch.true_nodes(&kernel).unwrap();
    let noon = nodes(at("2000-01-01T12:00:00Z"));
    assert_eq!(noon, nodes(at("2000-01-01T20:00:00+08:00")));
    assert!((noon.ascending.tropical_deg - 123.9540226686).abs() < 1e-7);
    assert!((noon.ascending.lahiri_deg - 100.1008003098).abs() < 1e-7);
    assert!((noon.tropical_deg_per_day + 0.0547360385).abs() < 1e-7);
    assert!((noon.lahiri_deg_per_day + 0.0547763343).abs() < 1e-7);
    let turn = nodes(at("2000-01-08T06:04:45Z"));
    assert_eq!(turn.tropical_motion(), Motion::Unresolved);
    assert_eq!(turn.lahiri_motion(), Motion::Retrograde);
    let later = nodes(at("2000-01-08T06:07:38Z"));
    assert_eq!(later.tropical_motion(), Motion::Direct);
    assert_eq!(later.lahiri_motion(), Motion::Retrograde);
    // The two models straddle the Lahiri origin on this date.
    let epoch = at("2023-10-31T00:00:00Z");
    let quarters = [epoch.mean_nodes(), nodes(epoch)].map(|pair| {
        let n = Nakshatra::from_sidereal(pair.ascending.lahiri_deg).unwrap();
        (n.number(), n.pada())
    });
    assert_eq!(quarters, [(27, 4), (1, 1)]);
    // The common Earth–Moon barycenter cancels before differencing.
    // Adding it to each state first reverses these threshold decisions.
    for (tt, motion) in [
        ("2024-01-18T03:53:41Z", Motion::Unresolved),
        ("2024-05-15T11:40:00Z", Motion::Direct),
    ] {
        let label = DateTime::parse_from_rfc3339(tt).unwrap();
        let epoch = Epoch::new(label, 0.0, 0.0).unwrap();
        assert_eq!(nodes(epoch).tropical_motion(), motion);
    }
    // Check the moving ecliptic well away from J2000 and across zero.
    let crossing = nodes(at("2025-01-11T23:01:32Z"));
    assert!((crossing.ascending.tropical_deg - 359.9999992023).abs() < 1e-7);
    assert!((crossing.tropical_deg_per_day + 0.1835367588).abs() < 1e-7);
    for epoch in LIMITS.map(at) {
        check_pair(epoch, nodes(epoch));
    }
}
