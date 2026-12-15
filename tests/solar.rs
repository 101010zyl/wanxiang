//! Invariants separating an astronomical instant from the clock used to label it.
use chrono::{Datelike, TimeDelta, Timelike};
use proptest::{
    prelude::*,
    test_runner::{FileFailurePersistence, RngSeed},
};
use wanxiang::{
    Clock::{Civil, LocalApparent, LocalMean},
    DateTime,
    DayBoundary::{Midnight, SplitZi, ZiStart},
    Error, FixedOffset, Longitude, clock_time, equation_of_time, four_pillars,
    four_pillars_with_clock, solar_terms,
};

fn time(s: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(s).unwrap()
}

fn east(degrees: f64) -> Longitude {
    Longitude::from_degrees(degrees).unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        rng_seed: RngSeed::Fixed(20261214),
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn clock_and_instant_control_different_pillars(
        // Leave a margin so both offset representations and the synthetic
        // civil clock used to check the day/hour are in the supported years.
        second in time("1900-01-02T00:00:00Z").timestamp()..time("2052-12-31T00:00:00Z").timestamp(),
        nanos in 0..1_000_000_000u32,
        offset in -86_399..=86_399i32,
        microdegrees in -180_000_000..=179_000_000i32,
    ) {
        let utc = DateTime::from_timestamp(second, nanos).unwrap().fixed_offset();
        let birth = utc.with_timezone(&FixedOffset::east_opt(offset).unwrap());
        let lon = Longitude::from_microdegrees(microdegrees).unwrap();
        let next = Longitude::from_microdegrees(microdegrees + 1_000_000).unwrap();
        let mean = clock_time(birth, LocalMean(lon)).unwrap();
        let eot = equation_of_time(utc).unwrap();
        let tick = TimeDelta::nanoseconds(1);
        let step = |mode| clock_time(birth + tick, mode).unwrap() - clock_time(birth, mode).unwrap();
        prop_assert_eq!(step(LocalMean(lon)), tick);
        prop_assert!((TimeDelta::zero()..=tick * 2).contains(&step(LocalApparent(lon))));
        prop_assert_eq!(eot, equation_of_time(birth).unwrap());
        prop_assert_eq!(mean, utc.naive_utc() + TimeDelta::microseconds(i64::from(microdegrees) * 240));
        prop_assert_eq!(clock_time(birth, LocalMean(next)).unwrap() - mean, TimeDelta::minutes(4));

        prop_assert_eq!(clock_time(birth, Civil).unwrap(), birth.naive_local());
        for rule in [ZiStart, SplitZi, Midnight] {
            let civil = four_pillars(birth, rule).unwrap();
            prop_assert_eq!(four_pillars_with_clock(birth, rule, Civil).unwrap(), civil);
            for (clock, wall) in [(LocalMean(lon), mean), (LocalApparent(lon), mean + eot)] {
                prop_assert_eq!(clock_time(birth, clock).unwrap(), wall);
                let chart = four_pillars_with_clock(birth, rule, clock).unwrap();
                prop_assert_eq!(chart, four_pillars_with_clock(utc, rule, clock).unwrap());
                prop_assert_eq!((chart.year, chart.month), (civil.year, civil.month));
                let surrogate = four_pillars(wall.and_utc().fixed_offset(), rule).unwrap();
                prop_assert_eq!((chart.day, chart.hour), (surrogate.day, surrogate.hour));
            }
        }
    }
}

#[test]
fn crossing_a_term_on_the_corrected_clock_does_not_move_the_instant() {
    // Shift the wall label forward across each event, then backward across it.
    for year in 1900..=2052 {
        for term in solar_terms(year).unwrap() {
            let at = DateTime::from_timestamp(term.unix_seconds, 0)
                .unwrap()
                .fixed_offset();
            for (birth, lon) in [
                (at - TimeDelta::nanoseconds(1), east(180.0)),
                (at, east(-180.0)),
            ] {
                let civil = four_pillars(birth, Midnight).unwrap();
                for mode in [LocalMean(lon), LocalApparent(lon)] {
                    let wall = clock_time(birth, mode).unwrap();
                    assert_eq!(wall < at.naive_utc(), birth == at);
                    let chart = four_pillars_with_clock(birth, Midnight, mode).unwrap();
                    assert_eq!(
                        (chart.year, chart.month),
                        (civil.year, civil.month),
                        "{birth}"
                    );
                }
            }
        }
    }
}

#[test]
fn corrected_zi_and_midnight_boundaries_are_inclusive() {
    // At 15°E, 22:00 UTC is 23:00 mean time on the Jia-Zi date from
    // https://ytliu0.github.io/ChineseCalendar/sexagenary.html (1).
    let start = time("2019-01-27T22:00:00Z");
    let end = start + TimeDelta::hours(1);
    for (rule, late) in [(ZiStart, [1, 12]), (SplitZi, [0, 12]), (Midnight, [0, 0])] {
        let indices = |t| {
            let p = four_pillars_with_clock(t, rule, LocalMean(east(15.0))).unwrap();
            [p.day.index(), p.hour.index()]
        };
        assert_eq!(indices(start - TimeDelta::nanoseconds(1)), [0, 11]);
        assert_eq!(indices(start), late);
        assert_eq!(indices(end - TimeDelta::nanoseconds(1)), late);
        assert_eq!(indices(end), [1, 12]);
    }
}

#[test]
fn apparent_clock_agrees_with_published_equation_of_time() {
    // NAOJ 2024, pp. 2, 8, 20, 26. The EoT column is for 0h UT1 with
    // DUT1 assumed zero. Allow for 0.1 s display precision and interpolation.
    // https://eco.mtk.nao.ac.jp/koyomi/cande/pdf/cande2024.pdf
    for (stamp, millis) in [
        ("2024-02-04T00:00:00Z", -826_700),
        ("2024-02-12T00:00:00Z", -851_700),
        ("2024-08-01T00:00:00Z", -381_000),
        ("2024-11-03T00:00:00Z", 987_200),
    ] {
        let birth = time(stamp);
        let error = equation_of_time(birth).unwrap() - TimeDelta::milliseconds(millis);
        assert!(error.abs() < TimeDelta::milliseconds(200), "{stamp}");
        let apparent = clock_time(birth, LocalApparent(east(0.0))).unwrap();
        let expected = birth.naive_utc() + TimeDelta::milliseconds(millis);
        assert_eq!(
            (apparent.date(), apparent.hour()),
            (expected.date(), expected.hour())
        );
    }
}

#[test]
fn the_two_date_line_labels_are_one_day_apart() {
    let t = time("2024-02-29T12:00:00Z");
    for mode in [LocalMean, LocalApparent] {
        let west = clock_time(t, mode(east(-180.0))).unwrap();
        let east = clock_time(t, mode(east(180.0))).unwrap();
        assert_eq!(east - west, TimeDelta::days(1));
    }
}

#[test]
fn range_checks_apply_before_clock_correction() {
    for (birth, lon, corrected) in [
        (time("1900-01-01T00:00:00+14:00"), east(-180.0), 1899),
        (time("2052-12-31T23:59:59-12:00"), east(180.0), 2053),
    ] {
        for mode in [LocalMean(lon), LocalApparent(lon)] {
            assert_eq!(clock_time(birth, mode).unwrap().year(), corrected);
            assert!(four_pillars_with_clock(birth, ZiStart, mode).is_ok());
            let outside = birth.to_utc().fixed_offset();
            assert_eq!(clock_time(outside, mode), Err(Error::OutOfRange));
            assert_eq!(
                four_pillars_with_clock(outside, ZiStart, mode),
                Err(Error::OutOfRange)
            );
        }
    }

    let leap = time("2016-12-31T23:59:60Z");
    assert_eq!(equation_of_time(leap), Err(Error::LeapSecond));
    for mode in [Civil, LocalMean(east(0.0)), LocalApparent(east(0.0))] {
        assert_eq!(clock_time(leap, mode), Err(Error::LeapSecond));
    }
}

#[test]
fn invalid_longitudes_are_not_wrapped_or_clamped() {
    for degrees in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -180.0000001,
        180.0000001,
    ] {
        assert!(Longitude::from_degrees(degrees).is_err());
    }
    for value in [i32::MIN, -180_000_001, 180_000_001, i32::MAX] {
        assert!(Longitude::from_microdegrees(value).is_err());
    }
}

#[cfg(feature = "iana")]
#[test]
fn daylight_saving_is_removed_exactly_once() {
    use wanxiang::resolve_local;
    let zone = "America/Chicago".parse().unwrap();
    let resolve = |s: &str| resolve_local(s.parse().unwrap(), zone);
    let solar = |t| clock_time(t, LocalMean(east(-90.0))).unwrap();

    assert_eq!(resolve("2024-03-10T02:30:00"), Err(Error::NonexistentTime));
    let before = resolve("2024-03-10T01:59:59").unwrap();
    let after = resolve("2024-03-10T03:00:00").unwrap();
    assert_eq!(solar(after) - solar(before), TimeDelta::seconds(1));

    assert_eq!(resolve("2024-11-03T01:30:00"), Err(Error::AmbiguousTime));
    let early = time("2024-11-03T01:30:00-05:00");
    let late = time("2024-11-03T01:30:00-06:00");
    assert_eq!(solar(early), early.naive_local() - TimeDelta::hours(1));
    assert_eq!(solar(late), late.naive_local());
}

fn assert_forward(stamp: &str, longitude: f64) {
    let first = time(stamp);
    let second = first + TimeDelta::nanoseconds(1);
    let clock = LocalApparent(east(longitude));
    let wall = |t| clock_time(t, clock).unwrap();
    let chart = |t| four_pillars_with_clock(t, Midnight, clock).unwrap();
    let (a, b) = (chart(first), chart(second));
    assert!(
        wall(first) <= wall(second),
        "{} {}/{} -> {} {}/{}",
        wall(first),
        a.day,
        a.hour,
        wall(second),
        b.day,
        b.hour
    );
    assert_eq!(a, b);
    assert_eq!(wall(second) - wall(first), TimeDelta::nanoseconds(1));
}

#[test]
fn nanosecond_step_at_beijing_midnight() {
    assert_forward("2002-01-13T00:22:45.139656396+08:00", 116.4);
}

#[test]
fn nanosecond_step_near_greenwich_midnight() {
    assert_forward("2024-01-01T00:03:04.798036095Z", 0.000006);
}

#[test]
fn apparent_clock_crosses_each_pillar_boundary_only_once() {
    let tick = TimeDelta::nanoseconds(1);
    for date in ["1900-02-05", "2002-01-13", "2024-01-01", "2052-12-15"] {
        for hour in ["23", "00", "01"] {
            let target = time(&format!("{date}T{hour}:00:00Z")).naive_utc();
            let mode = LocalApparent(east(116.4));
            // Solve for the first physical tick at or after the wall boundary.
            let mut low = (target - TimeDelta::hours(9)).and_utc().fixed_offset();
            let mut high = low + TimeDelta::hours(2);
            let wall = |t| clock_time(t, mode).unwrap();
            while high - low > tick {
                let mid = low + (high - low) / 2;
                if wall(mid) < target {
                    low = mid
                } else {
                    high = mid
                }
            }
            assert!(wall(low) < target && target <= wall(high));
            for rule in [Midnight, SplitZi, ZiStart] {
                let pair = |t| {
                    let p = four_pillars_with_clock(t, rule, mode).unwrap();
                    (p.day, p.hour)
                };
                let (before, after) = (pair(low), pair(high));
                for i in -1024..=1024 {
                    let t = high + tick * i;
                    assert_eq!(pair(t), if i < 0 { before } else { after });
                    assert!(wall(t) <= wall(t + tick));
                }
            }
        }
    }
}
