//! Equal subdivisions from the rising degree or sign. See docs/houses.md.
#![cfg(feature = "astro")]
use wanxiang::{
    DateTime, Error,
    astro::{Epoch, HouseSystem, Houses, zodiac_sign},
};

#[test]
fn rising_sign_and_rising_degree_are_distinct_origins() {
    let whole = Houses::whole_sign(345.0).unwrap();
    let equal = Houses::equal(345.0).unwrap();
    assert_eq!(&whole.cusps()[..3], &[330., 0., 30.]);
    assert_eq!(&equal.cusps()[..3], &[345., 15., 45.]);
    assert_eq!(whole.house_of(0.), Some(2));
    assert_eq!(equal.house_of(0.), Some(1));
    assert_eq!(whole.house_of(330.), Some(1));
    assert_eq!(equal.house_of(330.), Some(12));
}

#[test]
fn all_returned_cusps_start_the_new_house() {
    for i in 0..12 {
        let start = f64::from(30 * i);
        for asc in [
            start,
            start.next_up(),
            start + 2.75,
            (start + 30.).next_down(),
        ] {
            assert_eq!(zodiac_sign(asc), Some(i as u8 + 1));
            let whole = Houses::whole_sign(asc).unwrap();
            let equal = Houses::equal(asc).unwrap();
            assert_eq!(whole.cusps()[0], start);
            assert_eq!(equal.cusps()[0], asc);
            for houses in [whole, equal] {
                for (j, &cusp) in houses.cusps().iter().enumerate() {
                    let before = if cusp == 0. {
                        360_f64.next_down()
                    } else {
                        cusp.next_down()
                    };
                    let after = if cusp.next_up() == 360. {
                        0.
                    } else {
                        cusp.next_up()
                    };
                    let num = j as u8 + 1;
                    assert_eq!(
                        houses.house_of(before),
                        Some(if j == 0 { 12 } else { num - 1 })
                    );
                    assert_eq!(houses.house_of(cusp), Some(num));
                    assert_eq!(houses.house_of(after), Some(num));
                }
            }
        }
    }
}

#[test]
fn longitudes_are_checked_without_normalization() {
    for x in [
        0_f64.next_down(),
        360.,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(zodiac_sign(x), None);
        assert_eq!(Houses::whole_sign(x), None);
        assert_eq!(Houses::equal(x), None);
        assert_eq!(Houses::equal(0.).unwrap().house_of(x), None);
    }
}

#[test]
fn epoch_uses_tropical_axes_and_site_checks() {
    let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let epoch = Epoch::new(birth, 0.355, 63.829).unwrap();
    for system in [
        HouseSystem::WholeSign,
        HouseSystem::Equal,
        HouseSystem::Placidus,
    ] {
        assert_eq!(epoch.houses(181., 0., system), Err(Error::InvalidLongitude));
        assert_eq!(epoch.houses(0., -91., system), Err(Error::InvalidLatitude));
        assert_eq!(epoch.houses(0., 90., system), Err(Error::UndefinedAxes));
        for lat in [-85., 0., 51.5, 85.] {
            let asc = epoch.axes(0., lat).unwrap().ascendant;
            if system == HouseSystem::Placidus && lat.abs() == 85.0 {
                assert_eq!(epoch.houses(0., lat, system), Err(Error::UndefinedHouses));
                continue;
            }
            let houses = epoch.houses(0., lat, system).unwrap();
            assert_eq!(houses.house_of(asc), Some(1));
            match system {
                HouseSystem::WholeSign => assert_eq!(houses.cusps()[0] % 30., 0.),
                HouseSystem::Equal | HouseSystem::Placidus => assert_eq!(houses.cusps()[0], asc),
            }
        }
    }
}

#[test]
fn descendant_is_exactly_the_seventh_equal_cusp() {
    // A negative raw rising angle used to round differently on the two paths.
    let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let t = wanxiang::astro::estimate_time(birth).unwrap();
    let epoch = Epoch::new(birth, t.ut1_minus_clock_seconds, t.delta_t_seconds).unwrap();
    for axes in [
        epoch.axes(-15., 0.).unwrap(),
        epoch.lahiri_axes(-15., 0.).unwrap(),
    ] {
        let h = Houses::equal(axes.ascendant).unwrap();
        assert_eq!(h.house_of(axes.descendant), Some(7));
        assert_eq!(h.cusps()[6], axes.descendant);
    }
}

#[test]
fn at_equator_placidus_trisects_right_ascension() {
    // Day and night each span 180° of rotation. Recover RA from each cusp.
    let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let epoch = Epoch::new(birth, 0.355, 63.829).unwrap();
    let cos_eps = epoch.obliquity_deg().to_radians().cos();
    for lon in [-180., -90., 0., 45., 173.5] {
        let h = epoch.houses(lon, 0., HouseSystem::Placidus).unwrap();
        for (i, &cusp) in h.cusps().iter().enumerate() {
            let (s, c) = cusp.to_radians().sin_cos();
            let ra = (s * cos_eps).atan2(c).to_degrees();
            let expected = epoch.gast_deg() + lon + 90. + i as f64 * 30.;
            assert!(((ra - expected + 180.).rem_euclid(360.) - 180.).abs() < 1e-10);
        }
    }
}

#[test]
fn placidus_obeys_the_axes_without_polar_substitution() {
    let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
    let epoch = Epoch::new(birth, 0.355, 63.829).unwrap();
    let limit = 90. - epoch.obliquity_deg();
    for pole in [-1., 1.] {
        for lat in [limit, limit.next_up(), 80.] {
            assert_eq!(
                epoch.houses(15., pole * lat, HouseSystem::Placidus),
                Err(Error::UndefinedHouses)
            );
            assert!(epoch.houses(15., pole * lat, HouseSystem::Equal).is_ok());
        }
        for lat in [45., limit - 1e-8] {
            let a = epoch.axes(15., pole * lat).unwrap();
            let h = epoch
                .houses(15., pole * lat, HouseSystem::Placidus)
                .unwrap();
            let c = h.cusps();
            assert_eq!(
                [c[0], c[3], c[6], c[9]],
                [a.ascendant, a.imum_coeli, a.descendant, a.midheaven]
            );
            for (i, &x) in c.iter().enumerate() {
                assert_eq!(h.house_of(x), Some(i as u8 + 1));
                assert_eq!(h.house_of(x.next_down()), Some((i as u8 + 11) % 12 + 1));
                assert!(((x - c[(i + 6) % 12]).abs() - 180.).abs() < 1e-10);
            }
        }
    }
}

#[test]
fn last_latitude_inside_the_circle_is_not_the_circle() {
    // A product of two rounded tangents previously reached ±1 here.
    for label in ["1942-02-01T12:00:00Z", "1944-10-01T12:00:00Z"] {
        let birth = DateTime::parse_from_rfc3339(label).unwrap();
        let t = wanxiang::astro::estimate_time(birth).unwrap();
        let epoch = Epoch::new(birth, t.ut1_minus_clock_seconds, t.delta_t_seconds).unwrap();
        let limit = 90. - epoch.obliquity_deg();
        for pole in [-1., 1.] {
            let lat = pole * limit.next_down();
            let h = epoch.houses(0., lat, HouseSystem::Placidus).unwrap();
            assert_eq!(h.cusps()[0], epoch.axes(0., lat).unwrap().ascendant);
            assert_eq!(
                epoch.houses(0., pole * limit, HouseSystem::Placidus),
                Err(Error::UndefinedHouses)
            );
        }
    }
}
