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
    for system in [HouseSystem::WholeSign, HouseSystem::Equal] {
        assert_eq!(epoch.houses(181., 0., system), Err(Error::InvalidLongitude));
        assert_eq!(epoch.houses(0., -91., system), Err(Error::InvalidLatitude));
        assert_eq!(epoch.houses(0., 90., system), Err(Error::UndefinedAxes));
        for lat in [-85., 0., 51.5, 85.] {
            let asc = epoch.axes(0., lat).unwrap().ascendant;
            let houses = epoch.houses(0., lat, system).unwrap();
            assert_eq!(houses.house_of(asc), Some(1));
            match system {
                HouseSystem::WholeSign => assert_eq!(houses.cusps()[0] % 30., 0.),
                HouseSystem::Equal => assert_eq!(houses.cusps()[0], asc),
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
