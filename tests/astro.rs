//! Time scales, tropical axes and the paired sidereal origin.
#![cfg(feature = "astro")]
use wanxiang::{DateTime, Error, FixedOffset, astro::Epoch};

fn birth(text: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(text).unwrap()
}

#[test]
fn greenwich_and_equivalent_labels() {
    // ERFA reference and plane-intersection derivation in docs/astronomy.md.
    let epoch = Epoch::new(birth("2000-01-01T12:00:00Z"), 0.355, 63.829).unwrap();
    let lon = 0.0;
    let a = epoch.axes(lon, 51.5).unwrap();
    assert!((epoch.gast_deg() - 280.4585555769).abs() < 1e-9);
    assert!((epoch.obliquity_deg() - 23.4376768294).abs() < 1e-9);
    assert!((epoch.tdb_seconds() - 64.1839007143).abs() < 1e-9);
    assert!((a.ascendant - 24.29054815).abs() < 1e-8);
    assert!((a.midheaven - 279.61245569).abs() < 1e-8);
    let shifted = Epoch::new(birth("2000-01-02T02:00:00+14:00"), 0.355, 63.829).unwrap();
    assert_eq!(shifted.axes(lon, 51.5).unwrap(), a);
    let east = 180.0;
    let west = -180.0;
    let x = epoch.axes(east, 51.5).unwrap();
    let y = epoch.axes(west, 51.5).unwrap();
    assert!((x.ascendant - y.ascendant).abs() < 1e-10);
    assert!((x.midheaven - a.imum_coeli).abs() < 1e-10);
}

#[test]
fn lahiri_uses_the_true_origin_once() {
    // Noon TT at J2000.0. Mean offset 23°51′25.5324″, Δψ = −13.932003″.
    let epoch = Epoch::new(birth("2000-01-01T12:00:00Z"), 0.0, 0.0).unwrap();
    assert!((epoch.lahiri_deg() * 3600.0 - (85885.5324 - 13.932003)).abs() < 0.0001);
    let lon = 0.0;
    let a = epoch.axes(lon, 0.0).unwrap();
    let b = epoch.lahiri_axes(lon, 0.0).unwrap();
    assert!(b.ascendant > 340.0);
    for (original, shifted) in [
        (a.ascendant, b.ascendant),
        (a.descendant, b.descendant),
        (a.midheaven, b.midheaven),
        (a.imum_coeli, b.imum_coeli),
    ] {
        assert!((0.0..360.0).contains(&shifted));
        assert!(((original - shifted).rem_euclid(360.0) - epoch.lahiri_deg()).abs() < 1e-10);
    }
}

#[test]
fn choose_the_eastern_root_even_above_the_polar_circle() {
    // Check the horizon and east components in the local equatorial basis.
    let epoch = Epoch::new(birth("1964-07-01T19:42:03.125Z"), 0.0, 35.0).unwrap();
    let (se, ce) = epoch.obliquity_deg().to_radians().sin_cos();
    for deg in (-180..180).step_by(15) {
        let lon = f64::from(deg);
        let (s, c) = (epoch.gast_deg() + f64::from(deg)).to_radians().sin_cos();
        for lat in [-89.9, -70.0, -23.0, 0.0, 66.56, 70.0, 89.9] {
            let a = epoch.axes(lon, lat).unwrap();
            let (sp, cp) = lat.to_radians().sin_cos();
            let (y, x) = a.ascendant.to_radians().sin_cos();
            assert!((cp * (c * x + s * ce * y) + sp * se * y).abs() < 1e-12);
            assert!(c * ce * y - s * x > 0.0);
            let (y, x) = a.midheaven.to_radians().sin_cos();
            assert!((c * ce * y - s * x).abs() < 1e-12);
            assert!(c * x + s * ce * y > 0.0);
            assert!(((a.ascendant - a.descendant).abs() - 180.0).abs() < 1e-10);
        }
    }
}

#[test]
fn time_and_site_limits() {
    for label in [
        "1900-01-01T00:00:00+14:00",
        "2052-12-31T23:59:59.999999999-12:00",
    ] {
        assert!(Epoch::new(birth(label), 0.0, 0.0).is_ok());
    }
    assert_eq!(
        Epoch::new(birth("2053-01-01T00:00:00+14:00"), 0.0, 0.0).unwrap_err(),
        Error::OutOfRange
    );
    assert_eq!(
        Epoch::new(birth("2016-12-31T23:59:60Z"), 0.0, 0.0).unwrap_err(),
        Error::LeapSecond
    );
    let t = birth("2020-06-01T12:00:00Z");
    for v in [f64::NAN, f64::INFINITY, -86400.0, 86400.0] {
        assert_eq!(
            Epoch::new(t, v, 0.0).unwrap_err(),
            Error::InvalidTimeCorrection
        );
        assert_eq!(
            Epoch::new(t, 0.0, v).unwrap_err(),
            Error::InvalidTimeCorrection
        );
    }
    let epoch = Epoch::new(t, 0.0, 69.184).unwrap();
    let lon = 0.0;
    for bad in [f64::NAN, -180.00001, 180.00001] {
        assert_eq!(epoch.axes(bad, 0.0), Err(Error::InvalidLongitude));
    }
    for lat in [-90.0, 90.0] {
        assert_eq!(epoch.axes(lon, lat), Err(Error::UndefinedAxes));
    }
    for lat in [f64::NAN, -90.00001, 90.00001] {
        assert_eq!(epoch.axes(lon, lat), Err(Error::InvalidLatitude));
    }
}

#[test]
fn estimates_use_the_greenwich_date_and_known_leaps() {
    use wanxiang::astro::{TimeModel, estimate_time};
    let at = |s| estimate_time(birth(s)).unwrap();
    let before = at("1972-01-01T07:59:59+08:00");
    assert_eq!(before.model, TimeModel::Historical);
    assert_eq!(before.ut1_minus_clock_seconds, 0.0);
    let first = at("1971-12-31T19:00:00-05:00");
    assert_eq!(first.model, TimeModel::Estimated);
    // IERS schedule, TAI−UTC initially 10 s. Leap insertions change
    // TT−UTC immediately, leaving interpolated TT−UT1 continuous.
    assert!((first.ut1_minus_clock_seconds + first.delta_t_seconds - 42.184).abs() < 1e-12);
    let left = at("2016-12-31T23:59:59.999999999Z");
    let right = at("2017-01-01T09:00:00+09:00");
    assert!((left.delta_t_seconds - right.delta_t_seconds).abs() < 1e-10);
    assert!((right.ut1_minus_clock_seconds - left.ut1_minus_clock_seconds - 1.0).abs() < 1e-10);
    assert!((right.ut1_minus_clock_seconds + right.delta_t_seconds - 69.184).abs() < 1e-12);
    assert_eq!(at("2025-07-01T00:00:00+01:00").model, TimeModel::Estimated);
    assert_eq!(at("2025-06-30T23:00:00-01:00").model, TimeModel::Projected);
    assert_eq!(
        estimate_time(birth("2016-12-31T23:59:60Z")),
        Err(Error::LeapSecond)
    );
    assert_eq!(
        estimate_time(birth("2053-01-01T00:00:00+01:00")),
        Err(Error::OutOfRange)
    );
}

#[test]
fn estimates_cover_civil_offsets_and_interpolate_delta_t() {
    use wanxiang::astro::{TimeModel, estimate_time};
    let at = |s| estimate_time(birth(s)).unwrap();
    assert_eq!(at("1900-01-01T00:00:00+23:59").model, TimeModel::Historical);
    assert_eq!(
        at("2052-12-31T23:59:59.999999999-23:59").model,
        TimeModel::Projected
    );
    // Skyfield 1.55 at 1900-01-01 UT1 gives −1.975434 s and at
    // 2000-01-01 UTC gives 63.8285221 s before sampling and rounding.
    assert!((at("1900-01-01T00:00:00Z").delta_t_seconds + 1.975434).abs() < 0.0005);
    let midnight = at("2000-01-01T00:00:00Z");
    assert!((midnight.delta_t_seconds - 63.8285221).abs() < 0.01);
    assert_eq!(at("2000-01-01T08:00:00+08:00"), midnight);
}
