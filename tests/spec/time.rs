use super::rows;
use wanxiang::{
    Clock::{Civil, LocalApparent, LocalMean},
    DateTime,
    DayBoundary::Midnight,
    Error, FixedOffset, Longitude, NaiveDateTime, TimeDelta, clock_time, equation_of_time,
    four_pillars, four_pillars_with_clock,
};

const TIME: &str = include_str!("../../docs/spec/time.tsv");

fn cases() -> impl Iterator<Item = [&'static str; 7]> {
    rows(TIME, 'T', 37)
}

fn fixed(input: &str, policy: &str) -> (DateTime<FixedOffset>, Longitude) {
    let (label, seconds) = input.split_once(',').unwrap();
    let offset = FixedOffset::east_opt(seconds.parse().unwrap()).unwrap();
    let t = label
        .parse::<NaiveDateTime>()
        .unwrap()
        .and_local_timezone(offset)
        .unwrap();
    (
        t,
        Longitude::from_microdegrees(policy.parse().unwrap()).unwrap(),
    )
}

fn cross_year(pair: &str, expected: &str) {
    let case = |id| {
        let row = cases().find(|r| r[0] == id).unwrap();
        fixed(row[1], row[2])
    };
    let (left, right) = pair.split_once(',').unwrap();
    let (a, lon) = case(left);
    let (b, other) = case(right);
    assert_eq!((a.naive_utc(), lon), (b.naive_utc(), other));
    let e = equation_of_time(a).unwrap();
    assert_eq!(equation_of_time(b), Ok(e));
    assert!(TimeDelta::minutes(-10) < e && e < TimeDelta::zero());

    let chart = |t, clock| four_pillars_with_clock(t, Midnight, clock).unwrap();
    let indices = |t, clock| {
        let p = chart(t, clock);
        format!(
            "{},{},{},{}",
            p.year.index(),
            p.month.index(),
            p.day.index(),
            p.hour.index()
        )
    };
    let civil = [indices(a, Civil), indices(b, Civil)];
    for mode in [LocalMean(lon), LocalApparent(lon)] {
        assert_eq!(clock_time(a, mode).unwrap(), clock_time(b, mode).unwrap());
        assert_eq!(chart(a, mode), chart(b, mode));
        assert_eq!(
            format!("{}/{}/{}", civil[0], civil[1], indices(a, mode)),
            expected
        );
    }
}

#[test]
fn clock_inputs() {
    let mut paper = Vec::new();
    let mut named = 0;
    for [id, input, policy, data, expected, source, check] in cases() {
        match (check, source, data) {
            ("rule", "proof", "eot") => paper.push(id),
            ("iana", _, "tz") => named += 1,
            ("api", "cycle", "terms+eot") => {
                assert_eq!(policy, "midnight");
                cross_year(input, expected);
            }
            ("api", "gate" | "shift", "terms+eot") => {
                let (t, lon) = fixed(input, policy);
                let modes = [Civil, LocalMean(lon), LocalApparent(lon)];
                if source == "gate" {
                    let err = match expected {
                        "year" => Error::OutOfRange,
                        "leap" => Error::LeapSecond,
                        _ => panic!("unknown rejection {id}"),
                    };
                    assert_eq!(equation_of_time(t), Err(err), "{id}");
                    assert_eq!(four_pillars(t, Midnight), Err(err), "{id}");
                    for mode in modes {
                        assert_eq!(clock_time(t, mode), Err(err), "{id}");
                        assert_eq!(four_pillars_with_clock(t, Midnight, mode), Err(err), "{id}");
                    }
                } else {
                    let mean = expected.parse::<NaiveDateTime>().unwrap();
                    let apparent = mean + equation_of_time(t).unwrap();
                    let civil = four_pillars(t, Midnight).unwrap();
                    for (mode, wall) in modes.into_iter().zip([t.naive_local(), mean, apparent]) {
                        assert_eq!(clock_time(t, mode), Ok(wall), "{id}");
                        let p = four_pillars_with_clock(t, Midnight, mode).unwrap();
                        assert_eq!((p.year, p.month), (civil.year, civil.month), "{id}");
                        if mode == Civil {
                            assert_eq!(p, civil, "{id}");
                        }
                    }
                }
            }
            _ => panic!("unexpected time row {id}"),
        }
    }
    assert_eq!(named, 9); // Exercised by named_zones with the iana feature.
    assert_eq!(paper, ["T28", "T29", "T30", "T31", "T32", "T33"]);
}

#[cfg(feature = "iana")]
#[test]
fn named_zones() {
    use wanxiang::{IANA_TZDB_VERSION, resolve_local};
    assert_eq!(IANA_TZDB_VERSION, "2026f");
    for [id, input, zone, _, expected, _, _] in cases().filter(|r| r[6] == "iana") {
        let local = input.parse().unwrap();
        let result = resolve_local(local, zone.parse().unwrap()).map(|t| {
            assert_eq!(t.naive_local(), local, "{id}");
            t.offset().local_minus_utc()
        });
        let wanted = match expected {
            "gap" => Err(Error::NonexistentTime),
            "fold" => Err(Error::AmbiguousTime),
            "year" => Err(Error::OutOfRange),
            "leap" => Err(Error::LeapSecond),
            n => Ok(n.parse().unwrap()),
        };
        assert_eq!(result, wanted, "{id}");
    }
}

// Data assumptions used in WX-T's find_n error-path analysis.
#[cfg(feature = "iana")]
#[test]
fn zone_data_bounds() {
    use tz::timezone::TransitionRule::{Alternate, Fixed};
    for &name in tzdb::TZ_NAMES {
        let zone = tzdb::tz_by_name(name).unwrap();
        assert!(zone.leap_seconds().is_empty(), "{name}");
        for t in zone.transitions() {
            assert_ne!(t.unix_leap_time(), i64::MIN, "{name}");
        }
        let check = |t: &tz::LocalTimeType| {
            assert!(FixedOffset::east_opt(t.ut_offset()).is_some(), "{name}");
        };
        zone.local_time_types().iter().for_each(check);
        match zone.extra_rule().as_ref().unwrap() {
            Fixed(t) => check(t),
            Alternate(a) => {
                check(a.std());
                check(a.dst());
            }
        }
    }
}
