//! Independent examples, extreme birth dates and every term at the adjacent ticks.
use wanxiang::{
    DateTime, DayBoundary, Error, FixedOffset, TimeDelta, four_pillars,
    luck::{
        Cycle,
        Direction::{self, Forward, Reverse},
        Sex, StartAge,
    },
    solar_terms, year_month,
};

fn t(s: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(s).unwrap()
}

#[test]
fn direction_and_month_anchor() {
    use wanxiang::Stem;
    for (i, s) in Stem::ALL.into_iter().enumerate() {
        let (m, f) = if i % 2 == 0 {
            (Forward, Reverse)
        } else {
            (Reverse, Forward)
        };
        assert_eq!(Direction::from_year(s, Sex::Male), m);
        assert_eq!(Direction::from_year(s, Sex::Female), f);
    }
    // The 63 double hours in the example from 三命通會 yield 630 nominal days.
    for (birth, dir, first, start) in [
        (
            "2024-01-30T02:27:08Z",
            Forward,
            "丙寅",
            "2025-10-30T02:27:08Z",
        ),
        (
            "2024-02-09T14:27:08Z",
            Reverse,
            "乙丑",
            "2025-11-09T14:27:08Z",
        ),
    ] {
        let c = Cycle::new(t(birth), dir).unwrap();
        assert_eq!(c.jie().longitude, 315);
        assert_eq!(
            c.start_age(),
            StartAge {
                years: 1,
                months: 9,
                days: 0,
                subday: TimeDelta::zero()
            }
        );
        assert_eq!(c.period(0).pillar.to_string(), first);
        assert_eq!(c.period(0).start, t(start));
        assert_eq!(c.period(1).start, t(&start.replace("2025", "2035")));
        assert_eq!(c.period(60).pillar, c.period(0).pillar);
        assert!(c.period(255).start > c.period(254).start);
    }
}

#[test]
fn every_month_boundary_and_intervening_term() {
    let terms: Vec<_> = (1900..=2052)
        .flat_map(|y| solar_terms(y).unwrap())
        .collect();
    let tick = TimeDelta::nanoseconds(1);
    for (i, &term) in terms.iter().enumerate() {
        let at = DateTime::from_timestamp(term.unix_seconds, 0)
            .unwrap()
            .fixed_offset();
        let before = year_month(at - tick).unwrap();
        let after = year_month(at).unwrap();
        assert_eq!(year_month(at + tick).unwrap(), after);
        assert_eq!(before.0 != after.0, term.longitude == 315);
        if i % 2 == 0 {
            assert_eq!(before.1.offset(1), after.1);
            let prev = Cycle::new(at, Reverse).unwrap();
            assert_eq!(prev.jie(), term);
            assert_eq!(prev.period(0).start, at);
            assert_eq!(prev.period(0).pillar, before.1);
            let next = Cycle::new(at - tick, Forward).unwrap();
            assert_eq!(next.jie(), term);
            assert_eq!(next.period(0).pillar, after.1);
            assert_eq!(next.start_age().subday, tick * 120);
            assert_eq!(
                Cycle::new(at + tick, Reverse).unwrap().start_age().subday,
                tick * 120
            );
        } else {
            assert_eq!(before, after);
            assert_eq!(Cycle::new(at, Reverse).unwrap().jie(), terms[i - 1]);
        }
        if let Some(&next) = terms.get(i + 2 - i % 2) {
            assert_eq!(Cycle::new(at, Forward).unwrap().jie(), next);
        }
        let chart = four_pillars(at, DayBoundary::ZiStart).unwrap();
        assert_eq!(after, (chart.year, chart.month));
    }
}

#[test]
fn padding_and_rejections() {
    for (stamp, direction, boundary) in [
        ("1900-01-01T00:00:00+14:00", Reverse, -2211123328),
        ("2052-12-31T23:59:59-12:00", Forward, 2619639382),
    ] {
        let cycle = Cycle::new(t(stamp), direction).unwrap();
        assert_eq!(cycle.jie().unix_seconds, boundary);
        assert!(cycle.period(0).start > t(stamp));
    }
    for (stamp, err) in [
        ("1899-12-31T23:59:59Z", Error::OutOfRange),
        ("2053-01-01T00:00:00Z", Error::OutOfRange),
        ("2016-12-31T23:59:60Z", Error::LeapSecond),
    ] {
        assert_eq!(Cycle::new(t(stamp), Forward).unwrap_err(), err);
        assert_eq!(year_month(t(stamp)), Err(err));
    }
}

#[test]
fn clamp_once_and_keep_the_original_offset() {
    // Lichun is exactly 17 six-hour units later. A single addition
    // of 17 calendar months to Jan 31 reaches June 30 of the next year.
    let birth = t("2024-01-31T02:27:08Z");
    let utc = Cycle::new(birth, Forward).unwrap();
    assert_eq!(utc.period(0).start, t("2025-06-30T02:27:08Z"));
    let west = Cycle::new(t("2024-01-30T21:27:08-05:00"), Forward).unwrap();
    assert_eq!(utc.start_age(), west.start_age());
    assert_eq!(west.period(0).start, t("2025-06-30T21:27:08-05:00"));
    assert_eq!(west.period(0).start.offset().local_minus_utc(), -18000);
    assert_ne!(utc.period(0).start, west.period(0).start);
}

#[test]
fn leap_day_is_retained_when_the_final_month_has_a_29th() {
    // The hand calculation in docs/luck.md adds all 19 months at once.
    let cycle = Cycle::new(t("2024-02-29T14:35:17+08:00"), Forward).unwrap();
    assert_eq!(cycle.jie().unix_seconds, 1709605366);
    assert_eq!(cycle.period(0).start, t("2025-10-08T13:33:17+08:00"));
}
