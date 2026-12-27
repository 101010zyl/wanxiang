//! IERS Bulletin A samples and interpolation derivation in docs/eop.md.
#![cfg(feature = "astro")]
use wanxiang::{
    DateTime, Error, FixedOffset,
    astro::{EopSample, Epoch, PolarMotion, TimeModel, earth_orientation, estimate_time},
};

fn at(label: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(label).unwrap()
}

fn sample(mjd: i32, dut1_seconds: f64, xp_arcsec: f64, yp_arcsec: f64) -> EopSample {
    EopSample {
        mjd,
        dut1_seconds,
        polar_motion: PolarMotion {
            xp_arcsec,
            yp_arcsec,
        },
        dut1_predicted: false,
        polar_motion_predicted: false,
    }
}

#[test]
fn leap_day_interpolates_ut1_minus_tai_over_86401_seconds() {
    let a = sample(57753, -0.4077601, 0.081400, 0.263094);
    let b = sample(57754, 0.5912821, 0.080504, 0.263145);
    let t = at("2016-12-31T12:00:00.5Z");
    let mid = earth_orientation(t, a, Some(b)).unwrap();
    assert_eq!(mid.fraction, 0.5);
    assert_eq!(mid.tai_minus_utc_seconds, 36.);
    assert!((mid.dut1_seconds + 0.408239).abs() < 1e-15);
    assert!((mid.delta_t_seconds - 68.592239).abs() < 1e-12);
    assert!((mid.polar_motion.xp_arcsec - 0.080952).abs() < 1e-15);
    assert!((mid.polar_motion.yp_arcsec - 0.2631195).abs() < 1e-15);
    let epoch = Epoch::new(t, mid.dut1_seconds, mid.delta_t_seconds).unwrap();
    assert_eq!(epoch.tt_seconds(), 536457668.684);

    let left = earth_orientation(at("2016-12-31T23:59:59.999999999Z"), a, Some(b)).unwrap();
    assert!((left.dut1_seconds + 0.40871788891448015).abs() < 1e-15);
    assert_eq!(
        earth_orientation(at("2016-12-31T23:59:60Z"), a, Some(b)),
        Err(Error::LeapSecond)
    );
    let right = earth_orientation(at("2016-12-31T19:00:00-05:00"), b, None).unwrap();
    assert_eq!(right.mjd, 57754);
    assert_eq!(right.tai_minus_utc_seconds, 37.);
    assert_eq!(right.dut1_seconds, b.dut1_seconds);
    assert_eq!(right.polar_motion, b.polar_motion);
}

#[test]
fn only_nonzero_weights_carry_predictions() {
    let a = sample(60908, 0.0777693, 0.225870, 0.403088);
    let mut b = sample(60909, 0.0785791, 0.226985, 0.401825);
    b.dut1_predicted = true;
    b.polar_motion_predicted = true;
    let t = at("2025-08-21T00:00:00Z");
    let start = earth_orientation(t, a, Some(b)).unwrap();
    assert_eq!(start, earth_orientation(t, a, None).unwrap());
    assert!(!start.dut1_predicted && !start.polar_motion_predicted);
    let tick = earth_orientation(at("2025-08-21T00:00:00.000000001Z"), a, Some(b)).unwrap();
    assert_eq!(tick.fraction, 1e-9 / 86400.);
    assert!(tick.dut1_predicted && tick.polar_motion_predicted);
    let noon = at("2025-08-22T02:00:00+14:00");
    let mid = earth_orientation(noon, a, Some(b)).unwrap();
    assert_eq!(mid.fraction, 0.5);
    assert!((mid.dut1_seconds - 0.0781742).abs() < 1e-15);

    // Simulate separate prediction cutovers in the two Bulletin A fields.
    b.dut1_predicted = false;
    let pole = earth_orientation(noon, a, Some(b)).unwrap();
    assert!(!pole.dut1_predicted && pole.polar_motion_predicted);
    b.polar_motion_predicted = false;
    let dut1 = earth_orientation(
        noon,
        EopSample {
            dut1_predicted: true,
            ..a
        },
        Some(b),
    )
    .unwrap();
    assert!(dut1.dut1_predicted && !dut1.polar_motion_predicted);
}

#[test]
fn precise_clock_requires_matching_samples_and_known_leaps() {
    let midnight = |label, mjd| earth_orientation(at(label), sample(mjd, 0., 0., 0.), None);
    assert_eq!(
        midnight("1971-12-31T19:00:00-05:00", 41317)
            .unwrap()
            .tai_minus_utc_seconds,
        10.
    );
    assert_eq!(
        midnight("2027-01-01T00:00:00Z", 61406)
            .unwrap()
            .tai_minus_utc_seconds,
        37.
    );
    let before = "1971-12-31T00:00:00Z";
    assert_eq!(
        estimate_time(at(before)).unwrap().model,
        TimeModel::Historical
    );
    assert_eq!(midnight(before, 41316), Err(Error::OutsideEop));
    assert_eq!(
        midnight("2027-01-02T00:00:00Z", 61407),
        Err(Error::OutsideEop)
    );
    assert_eq!(
        midnight("2024-01-01T00:00:00Z", 60309),
        Err(Error::OutsideEop)
    );
    let t = at("2024-01-01T00:00:00.000000001Z");
    let today = sample(60310, 0., 0., 0.);
    for next in [None, Some(today), Some(sample(60312, 0., 0., 0.))] {
        assert_eq!(earth_orientation(t, today, next), Err(Error::OutsideEop));
    }
    let t = at("2027-01-01T00:00:00.000000001Z");
    assert_eq!(
        earth_orientation(
            t,
            sample(61406, 0., 0., 0.),
            Some(sample(61407, 0., 0., 0.))
        ),
        Err(Error::OutsideEop)
    );
}

#[test]
fn validate_both_samples_and_the_pre_leap_limit() {
    let t = at("2016-12-31T12:00:00Z");
    let a = sample(57753, -0.4, 0., 0.);
    // A zero after the leap would put the pre-step limit at −1 s.
    for v in [f64::NAN, f64::INFINITY, -0.91, 0.91, 0.] {
        let b = sample(57754, v, 0., 0.);
        assert_eq!(earth_orientation(t, a, Some(b)), Err(Error::InvalidDut1));
    }
    for v in [f64::NAN, f64::INFINITY, -10.01, 10.01] {
        let b = sample(57754, 0.6, v, 0.);
        assert_eq!(
            earth_orientation(t, a, Some(b)),
            Err(Error::InvalidPolarMotion)
        );
        let bad = sample(57753, -0.4, 0., v);
        assert_eq!(
            earth_orientation(t, bad, None),
            Err(Error::InvalidPolarMotion)
        );
    }
}
