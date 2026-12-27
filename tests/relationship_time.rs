//! Synthetic TT examples and independent derivations in docs/davison.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime, Error,
    astro::{
        Body::{Moon, Sun},
        De440s, Epoch,
    },
    western::{
        AngleMethod, AspectPair, Birth, Chart, CompositeHouses, CompositePoint, DavisonMethod,
        HouseSystem, ProgressionMethod,
    },
};

fn pair() -> (Birth, Birth) {
    let site = |label, longitude, latitude| Birth {
        epoch: Epoch::new(DateTime::parse_from_rfc3339(label).unwrap(), 0., 0.).unwrap(),
        longitude,
        latitude,
    };
    (
        site("2000-01-01T12:00:00Z", 121.5, 31.2),
        site("2000-03-18T00:00:00Z", -74., 40.7),
    )
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn davison_has_one_sky_but_two_site_conventions() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let k = De440s::new(&bytes).unwrap();
    let (a, b) = pair();
    for (method, x, y, asc, mc) in [
        (
            DavisonMethod::Uncorrected,
            23.75,
            35.95,
            164.799958279,
            73.065988536,
        ),
        (
            DavisonMethod::Spherical,
            179.866985753,
            78.505059843,
            27.769826057,
            230.200829590,
        ),
    ] {
        let d = a.davison(b, &k, method, HouseSystem::Equal).unwrap();
        assert_eq!(d, b.davison(a, &k, method, HouseSystem::Equal).unwrap());
        assert_eq!(d.tt_seconds, 3304800.);
        for (actual, expected) in [
            (d.longitude, x),
            (d.latitude, y),
            (d.chart.axes.ascendant, asc),
            (d.chart.axes.midheaven, mc),
            (
                d.chart.bodies()[0].planet.position.tropical_deg,
                319.279552489,
            ),
            (
                d.chart.bodies()[1].planet.position.tropical_deg,
                356.576448425,
            ),
        ] {
            assert!((actual - expected).abs() < 1e-7);
        }
    }
    assert_eq!(
        a.davison(b, &k, DavisonMethod::Spherical, HouseSystem::Placidus),
        Err(Error::UndefinedHouses)
    );
    let bad = Birth {
        longitude: 190.,
        ..a
    };
    assert_eq!(
        bad.davison(b, &k, DavisonMethod::Uncorrected, HouseSystem::Equal),
        Err(Error::InvalidLongitude)
    );
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn composite_contacts_keep_axes_and_own_the_left_endpoint() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let k = De440s::new(&bytes).unwrap();
    let (a, b) = pair();
    let natal =
        |s: Birth| Chart::new(s.epoch, &k, s.longitude, s.latitude, HouseSystem::Equal).unwrap();
    let c = natal(a)
        .midpoint_composite(&natal(b), CompositeHouses::Equal, 0.)
        .unwrap();
    assert!((c.bodies[0].tropical_deg - 319.032947573).abs() < 1e-7);
    let (start, end) = (757339200., 788961600.);
    let search = |x, y| c.transits(&k, Sun, x, y).unwrap();
    let hits = search(start, end);
    // The Sun completes the full circle once in this particular window.
    assert_eq!(hits.len(), 14 * 8);
    for (point, angle, t) in [
        (CompositePoint::Body(Sun), 0, 760650954.022),
        (CompositePoint::Ascendant, 0, 778878237.068),
        (CompositePoint::Descendant, 180, 778878237.068),
    ] {
        let hit = hits
            .iter()
            .find(|h| h.point == point && h.angle_deg == angle)
            .unwrap();
        assert!((hit.event.tt_seconds - t).abs() < 0.01);
        let chart = c.transit_chart(&k, t, 0.001).unwrap();
        assert!(
            chart
                .aspects
                .iter()
                .any(|a| a.moving == Sun && a.point == point && a.aspect.angle_deg == angle)
        );
    }
    let t = hits[15].event.tt_seconds;
    assert_eq!(
        [search(t - 10., t), search(t, t + 10.)].concat(),
        search(t - 10., t + 10.)
    );
    assert!(search(t, t + 10.).contains(&hits[15]));
    assert_eq!(
        c.transit_chart(&k, f64::NAN, 1.),
        Err(Error::InvalidEventSearch)
    );
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn progressed_partners_share_target_and_keep_individual_ages() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let k = De440s::new(&bytes).unwrap();
    let (a, b) = pair();
    let target = 322178852.16;
    for method in [ProgressionMethod::Secondary, ProgressionMethod::SolarArc] {
        let progress = |s: Birth, t| {
            s.progressed_chart(&k, t, method, HouseSystem::Equal, AngleMethod::NaibodRa)
                .unwrap()
        };
        let (p, q) = (progress(a, target), progress(b, target));
        assert!((p.positions.progressed_tt_seconds - 882096.485513).abs() < 1e-6);
        assert_eq!(q.positions.progressed_tt_seconds, 7473600.);
        assert!((p.positions.bodies[0].tropical_deg - 290.776852102).abs() < 1e-7);
        if method == ProgressionMethod::Secondary {
            let m = q.positions.bodies.iter().find(|b| b.body == Moon).unwrap();
            assert!((m.tropical_deg - 277.451085688).abs() < 1e-7);
        }
        assert_eq!(
            p.to_natal(&p, 3.).unwrap().aspects,
            p.positions.aspects(3.).unwrap()
        );
        let ab = p.to_progressed(&q, 3.).unwrap();
        let ba = q.to_progressed(&p, 3.).unwrap();
        assert!(!ab.aspects.is_empty());
        for hit in ab.aspects {
            assert!(ba.aspects.contains(&AspectPair {
                a: hit.b,
                b: hit.a,
                ..hit
            }));
        }
        for (u, v) in ab.overlays.iter().zip(ba.overlays) {
            assert_eq!((u.a_in_b, u.b_in_a), (v.b_in_a, v.a_in_b));
        }
        assert_eq!(
            p.to_progressed(&progress(b, target + 1.), 3.),
            Err(Error::InvalidEventSearch)
        );
        assert_eq!(p.to_natal(&q, -1.), Err(Error::InvalidAspect));
    }
}
