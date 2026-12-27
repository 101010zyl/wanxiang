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

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn known_birth_conjunction_uses_the_birth_time_even_off_grid() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let at = DateTime::parse_from_rfc3339("2000-01-01T12:00:02Z").unwrap();
    let birth = Epoch::new(at, 0., 0.).unwrap();
    for (start, expected) in [(1., 0), (2., 1)] {
        let solar = birth.solar_returns(&kernel, start, start + 1.).unwrap();
        let hits = birth
            .western_transits(&kernel, Body::Sun, start, start + 1.)
            .unwrap();
        assert_eq!((solar.len(), hits.len()), (expected, expected));
        if expected == 1 {
            assert_eq!(solar[0].tt_seconds, 2.);
            assert_eq!(hits[0].event, solar[0]);
        }
    }
    // Nearly identical longitudes on both sides of the grid point are one contact.
    for label in [
        "2000-01-01T11:59:59.999999999Z",
        "2000-01-01T12:00:00.000000001Z",
    ] {
        let epoch = Epoch::new(DateTime::parse_from_rfc3339(label).unwrap(), 0., 0.).unwrap();
        let hits = epoch.solar_returns(&kernel, -1., 1.).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].tt_seconds, epoch.tt_seconds());
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn j2000_transits_and_returns() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let epoch = Epoch::new(
        DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap(),
        0.,
        0.,
    )
    .unwrap();
    // Both ends of the same leap year can contain a return.
    for t in [757_367_179., 788_923_924.] {
        let (a, b) = (t - 5., t + 5.);
        let hits = epoch.solar_returns(&kernel, a, b).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].kind, Direct);
        let aspects = epoch.western_transits(&kernel, Body::Sun, a, b).unwrap();
        assert_eq!(aspects.len(), 1);
        let hit = aspects[0];
        assert_eq!(
            (hit.natal, hit.angle_deg, hit.event),
            (Body::Sun, 0, hits[0])
        );
        assert!(
            epoch
                .solar_returns(&kernel, a, hit.event.tt_seconds)
                .unwrap()
                .is_empty()
        );
    }
    // A moving zero changes the rate, even within this two-minute window.
    let t = 765_281_700.;
    let trop = kernel
        .tropical_events(Body::Mercury, t - 60., t + 60., &[])
        .unwrap();
    let sid = kernel
        .lahiri_events(Body::Mercury, t - 60., t + 60., &[])
        .unwrap();
    assert_eq!(
        (trop[0].kind, sid[0].kind),
        (StationRetrograde, StationRetrograde)
    );
    assert!((47.8..48.0).contains(&(trop[0].tt_seconds - sid[0].tt_seconds)));
    let combined = epoch
        .indian_events(&kernel, Body::Mercury, t - 60., t + 60.)
        .unwrap();
    assert_eq!(combined.stations, sid);
    assert!(combined.ingresses.is_empty());
    // Freezing the origin at March 1 creates two spurious April 1 contacts.
    let march = Epoch::new(
        DateTime::parse_from_rfc3339("2024-03-01T00:00:00Z").unwrap(),
        0.,
        0.,
    )
    .unwrap();
    let (a, b) = (t - 7200., t + 7200.);
    let frozen = kernel
        .tropical_events(Body::Mercury, a, b, &[3.025 + march.lahiri_deg()])
        .unwrap();
    assert_eq!(
        frozen.iter().map(|e| e.kind).collect::<Vec<_>>(),
        [Direct, StationRetrograde, Retrograde]
    );
    assert_eq!(
        kernel.lahiri_events(Body::Mercury, a, b, &[3.025]).unwrap(),
        sid
    );
    // The natal Moon is in Libra. Mercury crosses the Pisces/Aries boundary three times.
    for (time, kind, sign, count) in [
        (764_674_107., Direct, 1, 7),
        (765_951_145., Retrograde, 12, 6),
        (768_619_419., Direct, 1, 7),
    ] {
        let rows = epoch
            .indian_transits(&kernel, Body::Mercury, time - 2., time + 2.)
            .unwrap();
        assert_eq!(rows.len(), 1);
        let row = rows[0];
        assert_eq!((row.event.kind, row.event.longitude_deg), (kind, 0.));
        assert_eq!((row.sign, row.from_moon), (Some(sign), Some(count)));
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn short_whole_sign_excursion_and_split() {
    use wanxiang::astro::{ChangeKind, HouseSystem};
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let search = |a, b, lon| {
        kernel
            .birth_changes(a, b, lon, 66., HouseSystem::WholeSign)
            .unwrap()
    };
    let (start, end) = (764_175_960., 764_176_080.);
    // At the March equinox the Sun reaches Aries within four seconds
    // of the ascendant. Changing site reverses their order.
    for (lon, middle) in [(45.23744609, 2), (45.27087068, 12)] {
        let rows = search(start, end, lon);
        let sun: Vec<_> = rows
            .iter()
            .filter(|c| c.kind == ChangeKind::House && c.body == Some(Body::Sun))
            .collect();
        assert_eq!(sun.len(), 2);
        assert_eq!(
            (sun[0].before, sun[0].after, sun[1].before, sun[1].after),
            (1, middle, middle, 1)
        );
        assert!((sun[1].tt_seconds - sun[0].tt_seconds - 4.).abs() < 0.002);
        let split = sun[1].tt_seconds;
        let mut left = search(start, split, lon);
        left.extend(search(split, end, lon));
        assert_eq!(left, rows);
    }
    for (a, b, lat, err) in [
        (0., 86_401., 0., Error::InvalidEventSearch),
        (0., 1., 90., Error::UnsupportedLatitude),
        (0., 1., 91., Error::InvalidLatitude),
    ] {
        assert_eq!(
            kernel.birth_changes(a, b, 0., lat, HouseSystem::Equal),
            Err(err)
        );
    }
}
