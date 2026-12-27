//! Reference calculation and conventions in docs/shadbala.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime, Error,
    astro::{Body::*, De440s, Epoch},
};

fn epoch(label: &str) -> Epoch {
    Epoch::new(DateTime::parse_from_rfc3339(label).unwrap(), 0., 0.).unwrap()
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn six_strengths_at_j2000() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let chart = epoch("2000-01-01T12:00:00Z")
        .shadbala(&kernel, 0., 0.)
        .unwrap();
    let c = chart.clock;
    assert_eq!(c.sunrise_date.to_string(), "2000-01-01");
    assert!((c.apparent_hour - 11.945300194369).abs() < 1e-9);
    for (value, reference) in [
        (c.sunrise_tt_seconds, -21410.150871),
        (c.sunset_tt_seconds, 21804.101363),
        (c.next_sunrise_tt_seconds, 65018.279319),
    ] {
        assert!((value - reference).abs() < 0.001);
    }
    let s = chart.bodies[0];
    for (value, reference) in [
        (s.sthana.total(), 213.42164765),
        (s.dig, 59.74764080),
        (s.kala.total(), 193.12751321),
        (s.chesta, 0.),
        (s.naisargika, 60.),
        (s.drik, 3.32591926),
    ] {
        assert!((value - reference).abs() < 1e-6);
    }
    for (p, (id, required, total)) in chart.bodies.into_iter().zip([
        (Sun, 300., 529.62272092),
        (Moon, 360., 331.84330322),
        (Mercury, 420., 478.93187739),
        (Venus, 330., 333.44650963),
        (Mars, 300., 371.84535248),
        (Jupiter, 390., 526.37107274),
        (Saturn, 300., 233.87634974),
    ]) {
        assert_eq!(p.body, id);
        assert_eq!(p.required_virupas, required);
        assert!((p.total_virupas() - total).abs() < 1e-6, "{p:?}");
        assert!((p.rupas() * 60. - total).abs() < 1e-6);
        assert!((p.ratio() * required - total).abs() < 1e-6);
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn sunrise_changes_the_day_and_polar_nights_have_no_fallback() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    for (t, date) in [
        ("1900-01-01T00:00:00Z", "1899-12-31"),
        ("2000-01-01T06:03:09.840Z", "1999-12-31"),
        ("2000-01-01T06:03:09.860Z", "2000-01-01"),
        ("2052-12-31T23:59:59Z", "2052-12-31"),
    ] {
        let e = epoch(t);
        let c = e.solar_day(&kernel, 0., 0.).unwrap();
        assert_eq!(c.sunrise_date.to_string(), date);
        assert!((c.sunrise_tt_seconds..c.next_sunrise_tt_seconds).contains(&e.tt_seconds()));
    }
    let e = epoch("2000-01-01T12:00:00Z");
    for lat in [-80., 80.] {
        assert_eq!(e.shadbala(&kernel, 0., lat), Err(Error::UndefinedSolarDay));
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn exact_last_third_of_night_belongs_to_mars() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    // This bracket's second division point is exactly representable in TT.
    for (ns, lord) in [(176, Venus), (177, Mars), (178, Mars)] {
        let e = epoch(&format!("2000-01-07T17:03:54.715429{ns}Z"));
        let s = e.shadbala(&kernel, 135.55123, 0.).unwrap();
        let set = s.clock.sunset_tt_seconds;
        if ns == 177 {
            assert_eq!(
                3. * (e.tt_seconds() - set),
                2. * (s.clock.next_sunrise_tt_seconds - set)
            );
        }
        for p in s.bodies {
            let expected = if p.body == lord || p.body == Jupiter {
                60.
            } else {
                0.
            };
            assert_eq!(p.kala.tribhaga, expected);
        }
    }
}
