use super::rows;
use wanxiang::lunisolar::{
    CalendarError::{IncompleteYear, InvalidDay, InvalidMonth, NoLeapMonth, OutOfRange},
    LunarDate, MonthKind, days_in_month, leap_month,
};

fn month(label: &str) -> (i32, u8, MonthKind) {
    let fields: Vec<_> = label.split('/').collect();
    let [year, number, kind] = fields[..] else {
        panic!("invalid lunar month {label}");
    };
    let kind = match kind {
        "O" => MonthKind::Regular,
        "L" => MonthKind::Leap,
        _ => panic!("invalid month kind {kind}"),
    };
    (year.parse().unwrap(), number.parse().unwrap(), kind)
}

fn date(label: &str) -> (i32, u8, MonthKind, u8) {
    let (prefix, day) = label.rsplit_once('/').unwrap();
    let (y, m, k) = month(prefix);
    (y, m, k, day.parse().unwrap())
}

#[test]
fn calendar_vectors() {
    for [id, input, policy, data, expected, _, check] in
        rows(include_str!("../../docs/spec/lunar.tsv"), 'L', 55)
    {
        assert_eq!(data, "calendar", "{id}");
        if check == "rule" {
            // These two ownership examples have no event-injection API.
            assert!(matches!(id, "L17" | "L18") && policy == "owner", "{id}");
            continue;
        }
        assert_eq!(check, "api", "{id}");
        if policy == "pair" {
            let gregorian = input.parse().unwrap();
            let (y, m, k, d) = date(expected);
            let actual = LunarDate::from_gregorian(gregorian)
                .map(|l| (l.year(), l.month(), l.month_kind(), l.day()));
            assert_eq!(actual, Ok((y, m, k, d)), "{id}");
            assert_eq!(
                LunarDate::new(y, m, k, d).map(|l| l.to_gregorian()),
                Ok(gregorian),
                "{id}"
            );
            continue;
        }

        let actual = match policy {
            "annual" => leap_month(input.parse().unwrap()),
            "length" => {
                let (y, m, k) = month(input);
                days_in_month(y, m, k).map(Some)
            }
            "gregorian" => LunarDate::from_gregorian(input.parse().unwrap()).map(|_| None),
            "new" => {
                let (y, m, k, d) = date(input);
                LunarDate::new(y, m, k, d).map(|_| None)
            }
            _ => panic!("{id}: unknown policy {policy}"),
        };

        // WX-L keeps the proposed category separate from current diagnostics.
        let upper_leap = input == "2052/12/L" || input.starts_with("2052/12/L/");
        if upper_leap {
            assert_eq!(expected, "reject/range", "{id} coverage before kind");
        }
        let compatible = match expected {
            "reject/range" if policy == "annual" && matches!(input, "1899" | "2052") => {
                Err(IncompleteYear)
            }
            "reject/range" if upper_leap => Err(NoLeapMonth),
            "reject/range" => Err(OutOfRange),
            "reject/month" => Err(InvalidMonth),
            "reject/leap" => Err(NoLeapMonth),
            "reject/day" => Err(InvalidDay),
            n => Ok(Some(n.parse().unwrap())),
        };
        assert_eq!(actual, compatible, "{id}");
    }
}

#[test]
fn partial_year_diagnostics_precede_every_day_value() {
    for day in u8::MIN..=u8::MAX {
        for (y, m, kind, error) in [
            (1899, 11, MonthKind::Regular, OutOfRange),
            (1899, 11, MonthKind::Leap, OutOfRange),
            (2052, 12, MonthKind::Regular, OutOfRange),
            (2052, 12, MonthKind::Leap, NoLeapMonth),
        ] {
            assert_eq!(
                LunarDate::new(y, m, kind, day),
                Err(error),
                "{y}/{m}/{kind:?}/{day}"
            );
        }
    }
}
