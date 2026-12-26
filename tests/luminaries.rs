//! Geocentric Sun and Moon. See docs/luminaries.md for the Skyfield check.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime, Error,
    astro::{De440s, Epoch, Nakshatra, estimate_time},
};

fn at(label: &str) -> Epoch {
    let birth = DateTime::parse_from_rfc3339(label).unwrap();
    let time = estimate_time(birth).unwrap();
    Epoch::new(birth, time.ut1_minus_clock_seconds, time.delta_t_seconds).unwrap()
}

fn noon() -> Epoch {
    at("2000-01-01T12:00:00Z")
}

#[test]
fn same_instant_same_directions() {
    let epoch = noon();
    let pair = epoch.luminaries(None).unwrap();
    let other = at("2000-01-01T07:00:00-05:00");
    assert_eq!(pair, other.luminaries(None).unwrap());
    // Independent DE421 check in docs/luminaries.md. Test this instant only.
    assert!((pair.sun.tropical_deg - 280.36892257).abs() < 0.00001);
    assert!((pair.moon.tropical_deg - 223.32380023).abs() < 0.0001);
    assert!((pair.moon.latitude_deg - 5.17073968).abs() < 0.001);
    for p in [pair.sun, pair.moon] {
        assert!((p.tropical_deg - p.lahiri_deg - epoch.lahiri_deg()).abs() < 1e-12);
    }
    let n = Nakshatra::from_sidereal(pair.moon.lahiri_deg).unwrap();
    assert_eq!((n.number(), n.name(), n.pada()), (15, "Swati", 4));
}

#[test]
fn built_in_requires_the_emission_time_too() {
    // EPV00 starts at JD 2415020 TDB. Light needs about 491 s from
    // the Sun. Near this edge TT trails the Greenwich label by 2 s.
    assert_eq!(
        at("1900-01-01T02:08:12+14:00").luminaries(None),
        Err(Error::OutsideEphemeris)
    );
    assert!(at("1900-01-01T02:08:13+14:00").luminaries(None).is_ok());
    assert!(
        at("2052-12-31T23:59:59.999999999-12:00")
            .luminaries(None)
            .is_ok()
    );
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn original_kernel() {
    let mut data = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&data).unwrap().into_owned();
    data[0] ^= 1;
    assert!(matches!(De440s::new(&data), Err(Error::InvalidEphemeris)));
    let pair = noon().luminaries(Some(&kernel)).unwrap();
    // Same DE440s input, Skyfield's apparent frame and deflectors.
    assert!((pair.sun.tropical_deg - 280.368922591).abs() < 1e-7);
    assert!((pair.sun.latitude_deg - 0.000227402).abs() < 1e-7);
    assert!((pair.moon.tropical_deg - 223.323800341).abs() < 1e-7);
    assert!((pair.moon.latitude_deg - 5.170739711).abs() < 1e-7);
    assert!(
        at("1900-01-01T00:00:00+14:00")
            .luminaries(Some(&kernel))
            .is_ok()
    );
}
