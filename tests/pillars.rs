//! Public calendar anchors and invariants of the supported clock policies.

use chrono::{Datelike, TimeDelta};
use wanxiang::{
    DateTime,
    DayBoundary::{self, Midnight, SplitZi, ZiStart},
    Error, FixedOffset, FourPillars, four_pillars, solar_terms,
};

fn time(s: &str) -> DateTime<FixedOffset> {
    DateTime::parse_from_rfc3339(s).unwrap()
}

fn chart(t: DateTime<FixedOffset>, policy: DayBoundary) -> FourPillars {
    four_pillars(t, policy).unwrap()
}

#[test]
fn each_late_zi_policy_has_a_distinct_result() {
    // Jia-Zi day: https://ytliu0.github.io/ChineseCalendar/sexagenary.html (1).
    // Month/hour stems: https://www.hko.gov.hk/en/gts/time/stemsandbranches.htm
    let late = time("2019-01-27T23:00:00+08:00");
    for policy in [Midnight, SplitZi, ZiStart] {
        let before = chart(late - TimeDelta::seconds(1), policy);
        let at = chart(late, policy);
        let end = chart(late + TimeDelta::seconds(3599), policy);
        let next = chart(late + TimeDelta::hours(1), policy);
        assert_eq!([before.day.index(), before.hour.index()], [0, 11]);
        assert_eq!(at, end);
        assert_eq!([next.day.index(), next.hour.index()], [1, 12]);
        let expected = match policy {
            Midnight => "戊戌 乙丑 甲子 甲子",
            SplitZi => "戊戌 乙丑 甲子 丙子",
            ZiStart => "戊戌 乙丑 乙丑 丙子",
        };
        assert_eq!(
            format!("{} {} {} {}", at.year, at.month, at.day, at.hour),
            expected
        );
    }
}

#[test]
fn term_times_agree_with_published_minutes() {
    // https://eco.mtk.nao.ac.jp/koyomi/yoko/2024/rekiyou242.html
    // https://www.hko.gov.hk/en/gts/astron2025/files/HKO_almanac_2025.pdf#page=7
    for (longitude, printed) in [
        (315, "2024-02-04T17:27:00+09:00"),
        (0, "2024-03-20T12:06:00+09:00"),
        (255, "2024-12-07T00:17:00+09:00"),
        (315, "2025-02-03T22:10:00+08:00"),
    ] {
        let t = time(printed);
        let event = solar_terms(t.year())
            .unwrap()
            .find(|e| e.longitude == longitude)
            .unwrap();
        assert!(
            event.unix_seconds.abs_diff(t.timestamp()) <= 30,
            "{printed}"
        );
    }
}

#[test]
fn each_jie_starts_a_month_and_only_lichun_starts_a_year() {
    let start = chart(time("1900-01-01T00:00:00Z"), Midnight);
    let mut current = (start.year, start.month);
    for year in 1900..=2052 {
        let terms = solar_terms(year).unwrap();
        assert_eq!(terms.len(), 24);
        for term in terms {
            let at = DateTime::from_timestamp(term.unix_seconds, 0)
                .unwrap()
                .fixed_offset();
            assert_eq!(at.year(), year);
            let before = chart(at - TimeDelta::nanoseconds(1), Midnight);
            let after = chart(at, Midnight);
            // No extra rollover at a Gregorian month or year boundary.
            assert_eq!((before.year, before.month), current, "{at}");
            current = (after.year, after.month);
            let jie = term.longitude % 30 == 15;
            let lichun = term.longitude == 315;
            assert_eq!(
                after.month.index(),
                (before.month.index() + u8::from(jie)) % 60,
                "{at}"
            );
            assert_eq!(
                after.year.index(),
                (before.year.index() + u8::from(lichun)) % 60,
                "{at}"
            );
            // Only the solar pillars are invariant under a change of clock.
            for hours in [-12, 14] {
                let offset = FixedOffset::east_opt(hours * 3600).unwrap();
                let other = chart(at.with_timezone(&offset), SplitZi);
                assert_eq!((other.year, other.month), (after.year, after.month), "{at}");
            }
        }
    }
}

#[test]
fn civil_day_cycle_survives_leap_days_and_noon() {
    let first = time("1900-01-01T00:00:00+05:45");
    let last = time("2052-12-31T00:00:00+05:45");
    let initial = chart(first, Midnight).day.index();
    for n in 0..=(last - first).num_days() {
        let t = first + TimeDelta::days(n);
        let day = chart(t, Midnight).day;
        assert_eq!(day.index(), (initial + (n % 60) as u8) % 60, "{t}");
        assert_eq!(day, chart(t + TimeDelta::hours(12), Midnight).day, "{t}");
    }
}

#[test]
fn double_hours_advance_on_odd_hours() {
    // Under both continuous Zi policies, five civil dates span 60 double hours.
    let start = time("2000-02-27T23:00:00-03:30");
    for policy in [ZiStart, SplitZi] {
        let first = chart(start, policy).hour.index();
        for n in 0..60 {
            let t = start + TimeDelta::hours(n * 2);
            let hour = chart(t, policy).hour;
            assert_eq!(hour.index(), (first + n as u8) % 60, "{t}");
            assert_eq!(hour, chart(t + TimeDelta::seconds(7199), policy).hour);
        }
    }
}

#[test]
fn year_limits_apply_to_the_local_date() {
    let first = time("1900-01-01T00:00:00+14:00");
    let last = time("2052-12-31T23:59:59-12:00");
    for t in [first, last] {
        assert!(four_pillars(t, ZiStart).is_ok());
        assert_eq!(
            four_pillars(t.to_utc().fixed_offset(), ZiStart),
            Err(Error::OutOfRange)
        );
    }
    for year in [i32::MIN, 1899, 2053, i32::MAX] {
        assert!(matches!(solar_terms(year), Err(Error::OutOfRange)));
    }
    let leap = time("2016-12-31T23:59:60Z");
    assert_eq!(four_pillars(leap, Midnight), Err(Error::LeapSecond));
}

#[cfg(feature = "iana")]
#[test]
fn local_resolution_rejects_dst_gaps_and_folds() {
    use wanxiang::{Tz, resolve_local};
    for (zone, gap, fold, summer) in [
        (
            "Asia/Shanghai".parse::<Tz>().unwrap(),
            "1986-05-04T02:30:00",
            "1986-09-14T01:30:00",
            "1986-06-01T12:00:00+09:00",
        ),
        (
            "America/Chicago".parse::<Tz>().unwrap(),
            "2024-03-10T02:30:00",
            "2024-11-03T01:30:00",
            "2024-06-01T12:00:00-05:00",
        ),
    ] {
        assert_eq!(
            resolve_local(gap.parse().unwrap(), zone),
            Err(Error::NonexistentTime)
        );
        assert_eq!(
            resolve_local(fold.parse().unwrap(), zone),
            Err(Error::AmbiguousTime)
        );
        let expected = time(summer);
        let resolved = resolve_local(expected.naive_local(), zone).unwrap();
        assert_eq!(resolved.offset(), expected.offset());
        assert_eq!(resolved, expected);
    }
}

#[cfg(feature = "iana")]
#[test]
fn vancouver_keeps_pacific_time_in_november_2026() {
    // https://archive.news.gov.bc.ca/releases/news_releases_2024-2028/2026AG0013-000209.pdf
    let zone = "America/Vancouver".parse().unwrap();
    for hour in [0, 1, 2, 23] {
        let t = format!("2026-11-01T{hour:02}:00:00").parse().unwrap();
        let resolved = wanxiang::resolve_local(t, zone).unwrap();
        assert_eq!(resolved.offset().local_minus_utc(), -7 * 3600);
    }
    assert!(matches!(
        "Invalid/Zone".parse::<wanxiang::Tz>(),
        Err(Error::UnknownZone)
    ));
}
