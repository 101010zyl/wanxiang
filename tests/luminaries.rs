//! Geocentric Sun and Moon. See docs/luminaries.md for the Skyfield check.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime, Error,
    astro::{Body, De440s, Epoch, Motion, Nakshatra, estimate_time},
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

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn positions_and_motion_in_both_zodiacs() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let planets = noon().planets(&kernel).unwrap();
    let lights = noon().luminaries(Some(&kernel)).unwrap();
    assert_eq!(planets[0].position, lights.sun);
    assert_eq!(planets[1].position, lights.moon);
    // Skyfield with the same kernel at noon UTC, see docs/luminaries.md.
    let expected = [
        (10, 280.3689225913, 0.0002274023, 1.0194337156),
        (301, 223.3238003412, 5.1707397108, 12.0213240120),
        (199, 271.8892831917, -0.9948289914, 1.5562555077),
        (299, 241.5657931060, 2.0663489844, 1.2090423511),
        (4, 327.9633055734, -1.0677853191, 0.7756737017),
        (5, 25.2530872050, -1.2621878718, 0.0407613447),
        (6, 40.3956630796, -2.4448546420, -0.0199449028),
        (7, 314.8091878057, -0.6583348580, 0.0503436719),
        (8, 303.1930132753, 0.2349918438, 0.0355703367),
        (9, 251.4547793658, 10.8552316253, 0.0351535258),
    ];
    for (p, (id, lon, lat, speed)) in planets.into_iter().zip(expected) {
        assert_eq!(p.body as i32, id);
        assert!((p.position.tropical_deg - lon).abs() < 1e-7);
        assert!((p.position.latitude_deg - lat).abs() < 1e-7);
        assert!((p.tropical_deg_per_day - speed).abs() < 1e-7);
        assert!(!p.near_sun);
    }
    let mercury = |label| at(label).planets(&kernel).unwrap()[2];
    let p = mercury("2024-04-01T22:14:00Z");
    assert_eq!(p.body, Body::Mercury);
    assert_eq!(p.tropical_motion(), Motion::Direct);
    assert_eq!(p.lahiri_motion(), Motion::Retrograde);
    assert_eq!(
        mercury("2024-04-01T22:14:25Z").tropical_motion(),
        Motion::Unresolved
    );
    assert!(mercury("2019-11-11T15:20:00Z").near_sun);
    for label in ["1900-01-01T00:00:00+14:00", "2052-12-31T23:59:59-12:00"] {
        at(label).planets(&kernel).unwrap();
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn geometric_states_and_position_batches() {
    use wanxiang::astro::{StateCenter as Center, StateTarget as Target};

    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let sun = Target::Body(Body::Sun);
    let moon = Target::Body(Body::Moon);
    let ssb = Center::SolarSystemBarycenter;
    let first = -4_734_072_000.0_f64;
    let last = 4_735_368_000.0_f64;
    // jplephem 2.24 with the same DE440s bytes, see docs/luminaries.md.
    for (target, center, t, r, v, tolerance_km) in [
        (
            Target::Earth,
            ssb,
            first,
            [-16063331.732230648, 133915176.49904916, 58119413.16435031],
            [
                -30.083331039219033,
                -3.0852546246232566,
                -1.3397542379340406,
            ],
            1e-7,
        ),
        (
            moon,
            Center::Earth,
            0.0,
            [-291608.38463343546, -266716.83339423337, -76102.48709990202],
            [
                0.6435313877190327,
                -0.6660876840916304,
                -0.30132570498227307,
            ],
            1e-9,
        ),
        (
            Target::Body(Body::Mercury),
            Center::Sun,
            123456789.25,
            [45375396.127127744, -34807169.65624399, -23298326.100562148],
            [23.109445132815075, 34.791309047698405, 16.187876735746986],
            1e-7,
        ),
        (
            Target::Body(Body::Pluto),
            Center::Earth,
            last,
            [1368647593.5494082, 6534387189.00447, 1634720995.614455],
            [22.5680598069782, 13.42306987528312, 6.984399451799998],
            3e-6,
        ),
    ] {
        let state = kernel.geometric_state(target, center, t).unwrap();
        for i in 0..3 {
            assert!(
                (state.position_km[i] - r[i]).abs() < tolerance_km,
                "{target:?} {i}"
            );
            assert!(
                (state.velocity_km_s[i] - v[i]).abs() < 1e-12,
                "{target:?} {i}"
            );
        }
        if target == moon {
            assert!((state.distance_km() - 402448.63988732727).abs() < 1e-9);
        }
    }

    let targets = [
        moon,
        sun,
        Target::Earth,
        Target::Body(Body::Mercury),
        Target::Body(Body::Venus),
        Target::Body(Body::Mars),
        Target::Body(Body::Jupiter),
        Target::Body(Body::Saturn),
        Target::Body(Body::Uranus),
        Target::Body(Body::Neptune),
        Target::Body(Body::Pluto),
        moon,
    ];
    for center in [ssb, Center::Sun, Center::Earth] {
        for t in [first, -43200.0, noon().tdb_seconds(), last] {
            let positions = kernel.geometric_positions(targets, center, t).unwrap();
            for (target, position) in targets.into_iter().zip(positions) {
                let state = kernel.geometric_state(target, center, t).unwrap();
                assert_eq!(position, state.position_km);
                if (target, center) == (sun, Center::Sun)
                    || (target, center) == (Target::Earth, Center::Earth)
                {
                    assert_eq!(position, [0.0; 3]);
                    assert_eq!(state.velocity_km_s, [0.0; 3]);
                }
            }
        }
    }
    assert_eq!(kernel.geometric_positions([], ssb, 0.0), Ok([]));
    for t in [
        first.next_down(),
        last.next_up(),
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(
            kernel.geometric_state(sun, Center::Sun, t),
            Err(Error::OutsideEphemeris)
        );
        assert_eq!(
            kernel.geometric_positions([moon], Center::Earth, t),
            Err(Error::OutsideEphemeris)
        );
        assert_eq!(
            kernel.geometric_positions([], ssb, t),
            Err(Error::OutsideEphemeris)
        );
    }
}
