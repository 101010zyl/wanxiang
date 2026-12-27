use super::rows;
use wanxiang::{
    DateTime, Error,
    astro::{De440s, Epoch, EventKind, clock_from_tt},
};

fn cases() -> impl Iterator<Item = [&'static str; 7]> {
    rows(include_str!("../../docs/spec/astronomy.tsv"), 'A', 12)
}

fn pair(input: &str) -> (f64, f64) {
    let (a, b) = input.split_once(',').unwrap();
    (a.parse().unwrap(), b.parse().unwrap())
}

fn epoch(input: &str, policy: &str) -> Epoch {
    let (dut1, delta_t) = pair(policy);
    Epoch::new(DateTime::parse_from_rfc3339(input).unwrap(), dut1, delta_t).unwrap()
}

#[test]
fn tt_and_clock() {
    let mut windows = Vec::new();
    for [id, input, policy, data, expected, source, check] in cases() {
        match (check, data, source) {
            ("astro", "explicit", "sum") => {
                assert_eq!(
                    epoch(input, policy).tt_seconds(),
                    expected.parse::<f64>().unwrap(),
                    "{id}"
                );
            }
            ("astro", "leaps", "offset")
            | ("astro", "delta_t+leaps", "switch")
            | ("astro", "range", "limit") => {
                assert_eq!(policy, "clock");
                let wanted = match expected {
                    "LeapSecond" => Err(Error::LeapSecond),
                    "ClockGap" => Err(Error::ClockGap),
                    "OutOfRange" => Err(Error::OutOfRange),
                    label => Ok(DateTime::parse_from_rfc3339(label).unwrap()),
                };
                let actual = clock_from_tt(input.parse().unwrap());
                assert_eq!(actual, wanted, "{id}");
                if let Ok(t) = actual {
                    assert_eq!(t.offset().local_minus_utc(), 0, "{id}");
                }
            }
            ("de440s", "de440s", "window") => windows.push(id),
            _ => panic!("unexpected astronomy row {id}"),
        }
    }
    assert_eq!(windows, ["A10", "A11", "A12"]);
}

#[test]
#[ignore = "supply the original DE440s file via DE440S"]
fn solar_return_windows() {
    let bytes = std::fs::read(std::env::var_os("DE440S").unwrap()).unwrap();
    let kernel = De440s::new(&bytes).unwrap();
    let [_, label, corrections, ..] = cases().next().unwrap();
    let birth = epoch(label, corrections);
    for [id, input, policy, _, expected, _, _] in cases().filter(|r| r[6] == "de440s") {
        assert_eq!(policy, "solar@A01");
        let (start, end) = pair(input);
        let result = birth.solar_returns(&kernel, start, end);
        match expected {
            "none" => assert!(result.unwrap().is_empty(), "{id}"),
            "Direct@0" => {
                let hits = result.unwrap();
                assert_eq!(hits.len(), 1, "{id}");
                assert_eq!(
                    (hits[0].kind, hits[0].tt_seconds),
                    (EventKind::Direct, 0.),
                    "{id}"
                );
            }
            "InvalidEventSearch" => assert_eq!(result, Err(Error::InvalidEventSearch), "{id}"),
            _ => panic!("unexpected solar return {id}"),
        }
    }
}
