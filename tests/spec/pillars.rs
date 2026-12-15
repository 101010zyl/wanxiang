use super::rows;
use wanxiang::{
    Clock, DateTime,
    DayBoundary::{Midnight, SplitZi, ZiStart},
    Longitude, TimeDelta, clock_time, four_pillars_with_clock, solar_terms,
};

fn three(s: &str, separator: char) -> [&str; 3] {
    s.split(separator).collect::<Vec<_>>().try_into().unwrap()
}

#[test]
fn jie_and_zi() {
    let mut rule_only = Vec::new();
    for [id, input, policy, data, expected, source, check] in
        rows(include_str!("../../docs/spec/pillars.tsv"), 'P', 14)
    {
        let center = match (source, check, data) {
            ("given", "rule", "cycles") => {
                // No public injection point for synthetic crossings.
                rule_only.push(id);
                continue;
            }
            ("table", "api", "terms" | "terms+eot") => {
                let (year, column) = input.split_once('/').unwrap();
                let term = solar_terms(year.parse().unwrap())
                    .unwrap()
                    .nth(column.parse().unwrap())
                    .unwrap();
                DateTime::from_timestamp(term.unix_seconds, 0)
                    .unwrap()
                    .fixed_offset()
            }
            ("days", "api", "cycles") => DateTime::parse_from_rfc3339(input).unwrap(),
            _ => panic!("invalid row {id}"),
        };
        let longitude = |s: &str| Longitude::from_degrees(s.parse().unwrap()).unwrap();
        let clock = match policy.split_at(1) {
            ("c", "") => Clock::Civil,
            ("m", degrees) => Clock::LocalMean(longitude(degrees)),
            ("a", degrees) => Clock::LocalApparent(longitude(degrees)),
            _ => panic!("invalid clock {id}"),
        };
        for (ns, result) in [-1, 0, 1].into_iter().zip(three(expected, '|')) {
            let t = center + TimeDelta::nanoseconds(ns);
            if source == "table" {
                let chart = four_pillars_with_clock(t, SplitZi, clock).unwrap();
                let side = clock_time(t, clock).unwrap().cmp(&center.naive_utc()) as i8;
                let actual = format!("{},{},{side}", chart.year.index(), chart.month.index());
                assert_eq!(actual, result, "{id} at {ns} ns");
            } else {
                for (boundary, indices) in [ZiStart, SplitZi, Midnight]
                    .into_iter()
                    .zip(three(result, '/'))
                {
                    let [day, basis, hour] = three(indices, ',').map(|s| s.parse::<u8>().unwrap());
                    let chart = four_pillars_with_clock(t, boundary, clock).unwrap();
                    assert!(basis == day || basis == (day + 1) % 60, "{id} at {ns} ns");
                    let stem = (2 * basis + hour % 12) % 10;
                    assert_eq!(
                        [
                            chart.day.index(),
                            chart.hour.index(),
                            chart.hour.stem().index()
                        ],
                        [day, hour, stem],
                        "{id} at {ns} ns, {boundary:?}"
                    );
                }
            }
        }
    }
    assert_eq!(rule_only, ["P01", "P02"]);
}
