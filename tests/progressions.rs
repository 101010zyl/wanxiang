//! Day-for-year checks and Skyfield comparisons. See docs/progressions.md.
#![cfg(feature = "astro")]

use wanxiang::{
    DateTime, Error,
    astro::{Body, De440s, Epoch, EventKind::*},
    western::{AspectPhase, PROGRESSION_YEAR_DAYS, ProgressionMethod::*},
};

fn birth(s: &str) -> Epoch {
    Epoch::new(DateTime::parse_from_rfc3339(s).unwrap(), 0., 0.).unwrap()
}

fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} vs {b}");
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn through_aries_and_back_to_birth() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let b = birth("2000-03-18T00:00:00Z");
    let t = b.tt_seconds() + 10. * 86400. * PROGRESSION_YEAR_DAYS;
    let chart = |target, method| b.western_progressions(&kernel, target, method);
    let secondary = chart(t, Secondary).unwrap();
    let arc = chart(t, SolarArc).unwrap();
    assert_eq!(secondary.progressed_tt_seconds, 7_473_600.);
    assert_eq!(secondary.solar_arc_deg, None);
    assert_eq!(secondary.bodies[0], arc.bodies[0]);
    close(secondary.bodies[0].natal_deg, 357.697729865, 1e-7);
    close(secondary.bodies[0].tropical_deg, 7.614296288, 1e-7);
    close(secondary.bodies[1].tropical_deg, 277.451085688, 1e-7);
    close(arc.solar_arc_deg.unwrap(), 9.916566423, 1e-7);
    close(arc.bodies[1].tropical_deg, 159.435441366, 1e-7);
    for p in arc.bodies {
        assert_eq!(p.tropical_deg_per_day, arc.bodies[0].tropical_deg_per_day);
        close(
            (p.tropical_deg - p.natal_deg).rem_euclid(360.),
            arc.solar_arc_deg.unwrap(),
            1e-12,
        );
    }
    for method in [Secondary, SolarArc] {
        let at_birth = chart(b.tt_seconds(), method).unwrap();
        let hits = at_birth.aspects(0.).unwrap();
        assert_eq!(hits.len(), 10);
        assert!(
            hits.iter()
                .all(|h| h.a == h.b && h.aspect.phase == AspectPhase::Exact)
        );
        assert_eq!(at_birth.aspects(11.), Err(Error::InvalidAspect));
        for time in [b.tt_seconds() - 1., 1_672_574_400., f64::NAN] {
            assert_eq!(chart(time, method), Err(Error::InvalidEventSearch));
        }
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn repeated_sextile_and_target_time_ownership() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let b = birth("2000-02-12T00:00:00Z");
    let start = b.tt_seconds();
    let end = 1_672_574_400.;
    let search = |a, z, method| b.progression_events(&kernel, Body::Mercury, a, z, method);
    let rows = search(start, end, Secondary).unwrap();
    assert_eq!(rows[0].contact.event.tt_seconds, start);
    let sextiles: Vec<_> = rows
        .iter()
        .filter(|h| h.contact.natal == Body::Saturn && h.contact.angle_deg == 60)
        .collect();
    assert_eq!(sextiles.len(), 3);
    for (h, (kind, time)) in sextiles.into_iter().zip([
        (Direct, 26_792_344.3),
        (Retrograde, 597_075_137.9),
        (Direct, 1_466_004_213.3),
    ]) {
        let event = h.contact.event;
        assert_eq!(event.kind, kind);
        close(event.tt_seconds, time, 1.);
        let split = event.tt_seconds;
        let left = search(start, split, Secondary).unwrap();
        let right = search(split, end, Secondary).unwrap();
        assert_eq!(right.first(), Some(h));
        assert_eq!([left, right].concat(), rows);
    }
    let directed = search(start, end, SolarArc).unwrap();
    assert!(directed.len() > 1);
    for h in directed {
        let event = h.contact.event;
        assert_eq!(event.kind, Direct);
        let at = b
            .western_progressions(&kernel, event.tt_seconds, SolarArc)
            .unwrap();
        close(at.progressed_tt_seconds, h.progressed_tt_seconds, 1e-8);
        close(at.bodies[2].tropical_deg, event.longitude_deg, 1e-8);
    }
    for (a, z) in [
        (start - 1., end),
        (start, start),
        (end, start),
        (start, end + 1.),
        (start, f64::NAN),
    ] {
        assert_eq!(search(a, z, Secondary), Err(Error::InvalidEventSearch));
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn solar_arc_cannot_reverse_one_float_after_birth() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let b = birth("2000-01-23T21:21:34.422919Z");
    let t = 1_934_494.422_919_1;
    let arc = b.western_progressions(&kernel, t, SolarArc).unwrap();
    assert_eq!(arc.progressed_tt_seconds, b.tt_seconds().next_up());
    assert!(arc.solar_arc_deg.unwrap() >= 0.);
    let secondary = b.western_progressions(&kernel, t, Secondary).unwrap();
    assert_eq!(arc.bodies[0], secondary.bodies[0]);
    for p in arc.bodies {
        close(p.tropical_deg, p.natal_deg, 1e-10);
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn progressed_meridians_cross_aries() {
    use wanxiang::western::{AngleMethod::*, HouseSystem::*};
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let b = birth("2000-03-18T00:00:00Z");
    let t = b.tt_seconds() + 10. * 86400. * PROGRESSION_YEAR_DAYS;
    let saturn = b
        .western_progressions(&kernel, t, Secondary)
        .unwrap()
        .bodies[6];
    // ERFA, Skyfield and Swiss houses_armc. See docs/progressions.md.
    for (key, armc, asc, mc, house) in [
        (NaibodRa, 5.715441097, 120.726238251, 6.225557707, 10),
        (SolarArcMc, 4.960998801, 120.181059948, 5.404606302, 11),
    ] {
        for system in [WholeSign, Equal, Placidus] {
            let at = |t| {
                b.progressed_houses(&kernel, t, 180., 51.5, system, key)
                    .unwrap()
            };
            let start = at(b.tt_seconds());
            assert_eq!(start.axes, b.axes(180., 51.5).unwrap());
            assert_eq!(start.houses, b.houses(180., 51.5, system).unwrap());
            let h = at(t);
            close(h.armc_deg, armc, 1e-7);
            close(h.axes.ascendant, asc, 1e-7);
            close(h.axes.midheaven, mc, 1e-7);
            if system == Placidus {
                assert_eq!(h.houses.house_of(saturn.tropical_deg), Some(house));
                assert_eq!(h.axes.midheaven, h.houses.cusps()[9]);
            }
        }
    }
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn placidus_uses_progressed_obliquity() {
    use wanxiang::western::{AngleMethod::*, HouseSystem::Placidus};
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    // Compare |latitude| to 90° minus true obliquity at the two epochs.
    let first = birth("1900-01-01T00:00:00Z");
    let j2000 = birth("2000-01-01T12:00:00Z");
    let t = 32.5 * 86400. * PROGRESSION_YEAR_DAYS;
    assert_eq!(
        first.houses(-180., 66.5485, Placidus),
        Err(Error::UndefinedHouses)
    );
    assert!(j2000.houses(0., 66.56224, Placidus).is_ok());
    for method in [NaibodRa, SolarArcMc] {
        assert!(
            first
                .progressed_houses(&kernel, 1_672_574_399., -180., 66.5485, Placidus, method)
                .is_ok()
        );
        assert_eq!(
            j2000.progressed_houses(&kernel, t, 0., 66.56224, Placidus, method),
            Err(Error::UndefinedHouses)
        );
    }
}
