//! Continuous TT and local DE440s checks. Derivations in docs/events.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime, Error,
    astro::{Body, De440s, Epoch, EventKind::*},
};

#[test]
fn tt_epoch_offset_and_subsecond() {
    let parse = |s| DateTime::parse_from_rfc3339(s).unwrap();
    let noon = parse("2000-01-01T12:00:00Z");
    assert_eq!(Epoch::new(noon, 0., 0.).unwrap().tt_seconds(), 0.);
    let t = Epoch::new(parse("2000-01-01T06:59:59.5-05:00"), 0.25, 64.).unwrap();
    assert!((t.tt_seconds() - 63.75).abs() < 1e-10);
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn turns_grazing_and_window_ownership() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let search = |a, b, targets: &[f64]| kernel.tropical_events(Body::Mercury, a, b, targets);
    // TT on 2024-04-01. A target just below the maximum is passed twice.
    let center = 765_281_739.;
    let a = center - 600.;
    let b = center + 600.;
    let target = 27.2186187;
    let rows = search(a, b, &[target]).unwrap();
    assert_eq!(
        rows.iter().map(|e| e.kind).collect::<Vec<_>>(),
        [Direct, StationRetrograde, Retrograde]
    );
    let separation = rows[2].tt_seconds - rows[0].tt_seconds;
    assert!((236.0..237.0).contains(&separation));
    let peak = rows[1];
    assert!((peak.tt_seconds - center).abs() < 1.);
    assert!(peak.longitude_deg > target);
    assert_eq!(search(a, b, &[]).unwrap(), [peak]);
    assert_eq!(search(a, b, &[peak.longitude_deg + 1e-7]).unwrap(), [peak]);
    let touch = search(a, b, &[peak.longitude_deg]).unwrap();
    assert_eq!(touch.len(), 2);
    assert_eq!(touch[0], peak);
    assert_eq!(touch[1].kind, Grazing);
    assert_eq!(touch[1].tt_seconds, peak.tt_seconds);
    for e in &rows {
        let left = search(a, e.tt_seconds, &[target]).unwrap();
        let right = search(e.tt_seconds, b, &[target]).unwrap();
        assert_eq!(right.first(), Some(e));
        assert_eq!([left, right].concat(), rows);
    }
    for (lo, hi, targets) in [
        (b, a, &[][..]),
        (a, a, &[]),
        (a, f64::NAN, &[]),
        (a, a + 366. * 86400. + 1., &[]),
        (-3_155_716_801., -3_155_716_800., &[]),
        (1_672_574_400., 1_672_574_401., &[]),
        (a, b, &[-1.]),
        (a, b, &[360.]),
        (a, b, &[f64::NAN]),
        (a, b, &[0., -0.]),
    ] {
        assert_eq!(search(lo, hi, targets), Err(Error::InvalidEventSearch));
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn sampled_exact_solar_contact_belongs_to_the_later_window() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let at = DateTime::parse_from_rfc3339("2000-01-01T18:00:00Z").unwrap();
    let epoch = Epoch::new(at, 0., 0.).unwrap();
    let t = epoch.tt_seconds();
    let sun = epoch.luminaries(Some(&kernel)).unwrap().sun.tropical_deg;
    let search = |left, right| {
        kernel
            .tropical_events(Body::Sun, left, right, &[sun])
            .unwrap()
    };
    let rows = search(t, t + 1.);
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].tt_seconds, rows[0].kind), (t, Direct));
    assert!(search(t - 1., t).is_empty());
}
