//! Calendar dates use a fixed +08 meridian, independent of the birth clock.
use proptest::{
    prelude::*,
    test_runner::{FileFailurePersistence, RngSeed},
};
use wanxiang::{
    DateTime, FixedOffset, NaiveDate, TimeDelta,
    lunisolar::{
        CalendarError::{IncompleteYear, InvalidDay, InvalidMonth, NoLeapMonth, OutOfRange},
        LunarDate,
        MonthKind::{self, Leap, Regular},
        days_in_month, leap_month,
    },
    solar_terms,
};

fn date(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

fn check(s: &str, year: i32, month: u8, kind: MonthKind, day: u8) {
    let d = date(s);
    let expected = LunarDate::new(year, month, kind, day).unwrap();
    assert_eq!(LunarDate::from_gregorian(d), Ok(expected), "{s}");
    assert_eq!(expected.to_gregorian(), d);
}

#[test]
fn every_gregorian_date_round_trips() {
    let first = date("1900-01-01");
    let last = date("2052-12-31");
    assert_eq!((last - first).num_days() + 1, 55_883);
    let mut previous = None;
    for d in first.iter_days().take_while(|&d| d <= last) {
        let lunar = LunarDate::from_gregorian(d).unwrap();
        assert_eq!(lunar.to_gregorian(), d);
        assert!(previous.is_none_or(|prev| prev < lunar), "{d}");
        previous = Some(lunar);
    }
}

#[test]
fn accepted_lunar_dates_cover_each_gregorian_date_once_in_order() {
    // Enumerate the input space without consulting either month-length or
    // leap-month metadata. A consecutive output stream detects aliases and gaps.
    let mut next = date("1900-01-01");
    for year in 1899..=2052 {
        let mut regular = 0;
        let mut leap = None;
        for month in 1..=12 {
            for kind in [Regular, Leap] {
                let mut accepted = 0;
                for day in 1..=30 {
                    let Ok(lunar) = LunarDate::new(year, month, kind, day) else {
                        continue;
                    };
                    accepted += 1;
                    assert_eq!(lunar.month_kind(), kind);
                    assert_eq!(day, accepted, "{lunar:?}");
                    assert_eq!(
                        (lunar.year(), lunar.month(), lunar.is_leap(), lunar.day()),
                        (year, month, kind == Leap, day)
                    );
                    assert_eq!(lunar.to_gregorian(), next, "{lunar:?}");
                    assert_eq!(LunarDate::from_gregorian(next), Ok(lunar));
                    next = next.succ_opt().unwrap();
                }
                if accepted == 0 {
                    continue;
                }
                let length = days_in_month(year, month, kind).unwrap();
                assert!(matches!(length, 29 | 30));
                if (year, month) != (2052, 11) {
                    assert_eq!(length, accepted);
                }
                match kind {
                    Regular => regular += 1,
                    Leap => assert!(leap.replace(month).is_none()),
                }
            }
        }
        if (1900..=2051).contains(&year) {
            assert_eq!(regular, 12, "{year}");
            assert_eq!(leap_month(year), Ok(leap), "{year}");
        }
    }
    assert_eq!(next, date("2053-01-01"));
}

#[test]
fn principal_terms_belong_to_regular_months_on_the_calendar_date() {
    let zone = FixedOffset::east_opt(8 * 3600).unwrap();
    for year in 1900..=2052 {
        for term in solar_terms(year).unwrap().filter(|t| t.longitude % 30 == 0) {
            let d = DateTime::from_timestamp(term.unix_seconds, 0)
                .unwrap()
                .with_timezone(&zone)
                .date_naive();
            let lunar = LunarDate::from_gregorian(d).unwrap();
            assert!(!lunar.is_leap(), "{d}");
            if term.longitude == 270 {
                assert_eq!((lunar.year(), lunar.month()), (year, 11), "{d}");
            }
            // The 1951 solstice is just after midnight, the 1979 Major
            // Cold just before it. Rounding to minutes can shift the date.
            // https://www.hko.gov.hk/en/gts/time/calendar/pdf/files/1951e.pdf
            // https://ytliu0.github.io/ChineseCalendar/computation_simp.html
            // https://ytliu0.github.io/ChineseCalendar/examples.html
            match (year, term.longitude) {
                (1951, 270) => assert_eq!(d, date("1951-12-23")),
                (1979, 300) => assert_eq!(d, date("1979-01-20")),
                (2034, 300) => assert_eq!(d, date("2034-01-20")),
                _ => {}
            }
        }
    }
}

#[test]
fn leap_month_selection_depends_on_the_solstice_interval() {
    // https://ytliu0.github.io/ChineseCalendar/examples.html
    // Three months lack a principal term. The first belongs to a 12-month
    // solstice interval, the next two to the same 13-month interval.
    check("2033-08-25", 2033, 8, Regular, 1);
    check("2033-11-22", 2033, 11, Regular, 1);
    check("2033-12-22", 2033, 11, Leap, 1);
    // Major Cold precedes conjunction but shares its +08 date. Month 12
    // owns it and the next principal term on February 18.
    check("2034-01-20", 2033, 12, Regular, 1);
    check("2034-02-18", 2033, 12, Regular, 30);
    check("2034-02-19", 2034, 1, Regular, 1);
    // https://www.hko.gov.hk/en/gts/time/calendar/pdf/files/1984e.pdf
    // https://www.hko.gov.hk/en/gts/time/calendar/pdf/files/1985e.pdf
    // The two principal terms on Dec 22 and Jan 20 fall in month 11.
    // No principal term falls in [Feb 20, Mar 21) of 1985.
    check("1984-11-23", 1984, 10, Leap, 1);
    check("1984-12-22", 1984, 11, Regular, 1);
    check("1985-02-20", 1985, 1, Regular, 1);
}

#[test]
fn conjunction_dates_use_the_modern_reference_meridian() {
    // https://ytliu0.github.io/ChineseCalendar/computation_simp.html
    // All three conjunctions occurred just after midnight at UT1+08,
    // one calendar day later than the published Beijing mean-time dates.
    check("1914-11-18", 1914, 10, Regular, 1);
    check("1916-02-04", 1916, 1, Regular, 1);
    check("1920-11-11", 1920, 10, Regular, 1);
    // https://eclipse.gsfc.nasa.gov/phase/phases1901.html
    // The solstice and Major Cold belong to the months beginning
    // on 1951-11-29 and 1978-12-30, respectively, at +08.
    check("1951-12-23", 1951, 11, Regular, 25);
    check("1979-01-20", 1978, 12, Regular, 22);
    // June contains two conjunctions. The second predates the UTC leap
    // second at the end of June 30.
    check("1992-06-01", 1992, 5, Regular, 1);
    check("1992-06-30", 1992, 6, Regular, 1);
    // https://eclipse.gsfc.nasa.gov/phase/phases2001.html
    // The May 22 conjunction falls on May 23 at +08. The summer
    // solstice shares the next conjunction date, June 21.
    check("2020-04-23", 2020, 4, Regular, 1);
    check("2020-05-23", 2020, 4, Leap, 1);
}

#[test]
fn partial_years_are_clipped_by_gregorian_date() {
    // NASA phase tables, converted to +08. Month 12 begins Jan 1 in
    // 1900. The last winter month spans [2052-12-21, 2053-01-20).
    // https://eclipse.gsfc.nasa.gov/phase/phases1801.html
    // https://eclipse.gsfc.nasa.gov/phase/phases2001.html
    check("1900-01-01", 1899, 12, Regular, 1);
    check("1900-01-31", 1900, 1, Regular, 1);
    check("2052-12-21", 2052, 11, Regular, 1);
    check("2052-12-31", 2052, 11, Regular, 11);
    assert_eq!(days_in_month(2052, 11, Regular), Ok(30));
    assert_eq!(LunarDate::new(1899, 11, Regular, 29), Err(OutOfRange));
    assert_eq!(LunarDate::new(2052, 11, Regular, 12), Err(OutOfRange));
    for year in [1899, 2052] {
        assert_eq!(leap_month(year), Err(IncompleteYear));
    }
    for d in [
        NaiveDate::MIN,
        date("1899-12-31"),
        date("2053-01-01"),
        NaiveDate::MAX,
    ] {
        assert_eq!(LunarDate::from_gregorian(d), Err(OutOfRange));
    }
}

#[test]
fn invalid_inputs_are_rejected_before_normalization() {
    for year in [i32::MIN, 1898, 2053, i32::MAX] {
        assert_eq!(LunarDate::new(year, 1, Regular, 1), Err(OutOfRange));
        assert_eq!(days_in_month(year, 1, Regular), Err(OutOfRange));
        assert_eq!(leap_month(year), Err(OutOfRange));
    }
    for month in [0, 13, u8::MAX] {
        assert_eq!(LunarDate::new(2033, month, Regular, 1), Err(InvalidMonth));
        assert_eq!(days_in_month(2033, month, Regular), Err(InvalidMonth));
    }
    for day in [0, 30, 31, u8::MAX] {
        assert_eq!(LunarDate::new(2033, 11, Leap, day), Err(InvalidDay));
    }
    assert_eq!(LunarDate::new(2033, 8, Leap, 1), Err(NoLeapMonth));
    assert_eq!(days_in_month(2034, 1, Leap), Err(NoLeapMonth));
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        rng_seed: RngSeed::Fixed(20261214),
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn distance_between_regular_months_includes_the_intervening_leap_month(
        year in 1900..=2051i32, month in 1..=12u8, day in 1..=29u8,
    ) {
        let start = LunarDate::new(year, month, Regular, day).unwrap();
        let mut span = days_in_month(year, month, Regular).unwrap();
        if leap_month(year).unwrap() == Some(month) {
            span += days_in_month(year, month, Leap).unwrap();
        }
        let end = LunarDate::new(year + i32::from(month == 12), month % 12 + 1, Regular, day).unwrap();
        prop_assert_eq!(end.to_gregorian() - start.to_gregorian(), TimeDelta::days(span.into()));
    }
}
