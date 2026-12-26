//! Optional, offline adapter shared by Python and JavaScript.
use serde::Deserialize;
use serde_json::{Value, json};
use wanxiang::{
    Clock, DateTime, DayBoundary, Error, FixedOffset, Longitude, NaiveDate, NaiveDateTime,
    clock_time, four_pillars_with_clock,
    luck::{Cycle, Direction, Sex},
    lunisolar::{CalendarError, LunarDate, MonthKind},
    resolve_local,
};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Request {
    Chart(#[serde(deserialize_with = "object")] Chart),
    ToLunar(String),
    ToGregorian(#[serde(deserialize_with = "object")] Lunar),
    Terms(i32),
}

// Serde also accepts positional arrays for structs. A birth record must
// name its fields so declaration order never becomes part of the API.
fn object<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<T, D::Error> {
    use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
    use std::{fmt, marker::PhantomData};
    struct Object<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, fields: A) -> Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(fields))
        }
    }
    d.deserialize_map(Object(PhantomData))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lunar {
    year: i32,
    month: u8,
    leap: bool,
    day: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Chart {
    local: String,
    zone: Zone,
    clock: Reading,
    boundary: Boundary,
    luck: Option<Luck>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Zone {
    Iana(String),
    OffsetSeconds(i32),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Reading {
    Civil,
    Mean(f64),
    Apparent(f64),
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Boundary {
    Midnight,
    ZiStart,
    Split,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Luck {
    Male,
    Female,
    Forward,
    Reverse,
}

type Code = &'static str;
type Birth = DateTime<FixedOffset>;

fn error(e: Error) -> Code {
    match e {
        Error::OutOfRange => "out_of_range",
        Error::InvalidLongitude => "invalid_longitude",
        Error::LeapSecond => "leap_second",
        Error::UnknownZone => "unknown_zone",
        Error::NonexistentTime => "nonexistent_time",
        Error::AmbiguousTime => "ambiguous_time",
        _ => "calculation_error",
    }
}

fn calendar_error(e: CalendarError) -> Code {
    match e {
        CalendarError::OutOfRange => "out_of_range",
        CalendarError::IncompleteYear => "incomplete_year",
        CalendarError::InvalidMonth => "invalid_month",
        CalendarError::NoLeapMonth => "no_leap_month",
        CalendarError::InvalidDay => "invalid_day",
        _ => "calendar_error",
    }
}

// Chrono accepts more than nine fractional digits and drops the excess.
// Reject those before choosing a side of a one-nanosecond boundary.
fn local_time(input: &str) -> Result<NaiveDateTime, Code> {
    let (whole, fraction) = input.split_once('.').unwrap_or((input, "0"));
    if whole.len() != 19
        || whole.as_bytes()[10] != b'T'
        || !matches!(fraction.len(), 1..=9)
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("invalid_time");
    }
    let t: NaiveDateTime = input.parse().map_err(|_| "invalid_time")?;
    if t.format("%Y-%m-%dT%H:%M:%S").to_string() != whole {
        return Err("invalid_time");
    }
    Ok(t)
}

fn label(t: NaiveDateTime) -> String {
    t.format("%Y-%m-%dT%H:%M:%S%.f").to_string()
}

fn resolve(local: NaiveDateTime, zone: Zone) -> Result<Birth, Code> {
    match zone {
        Zone::Iana(name) => resolve_local(local, name.parse().map_err(error)?).map_err(error),
        Zone::OffsetSeconds(s) => local
            .and_local_timezone(FixedOffset::east_opt(s).ok_or("invalid_offset")?)
            .single()
            .ok_or("invalid_time"),
    }
}

fn periods(birth: Birth, direction: Direction) -> Result<Value, Code> {
    let cycle = Cycle::new(birth, direction).map_err(error)?;
    let age = cycle.start_age();
    let jie = cycle.jie();
    let periods: Vec<_> = (0..8)
        .map(|i| {
            let p = cycle.period(i);
            json!({"pillar":p.pillar.to_string(), "local":label(p.start.naive_local())})
        })
        .collect();
    Ok(json!({
        "direction":match direction {Direction::Forward=>"forward", Direction::Reverse=>"reverse"},
        "jie":{"longitude":jie.longitude, "unix_seconds":jie.unix_seconds},
        "age":{"years":age.years, "months":age.months, "days":age.days,
               "subday_ns":age.subday.num_nanoseconds()},
        "periods":periods
    }))
}

fn chart(input: Chart) -> Result<Value, Code> {
    let birth = resolve(local_time(&input.local)?, input.zone)?;
    let clock = match input.clock {
        Reading::Civil => Clock::Civil,
        Reading::Mean(lon) => Clock::LocalMean(Longitude::from_degrees(lon).map_err(error)?),
        Reading::Apparent(lon) => {
            Clock::LocalApparent(Longitude::from_degrees(lon).map_err(error)?)
        }
    };
    let boundary = match input.boundary {
        Boundary::Midnight => DayBoundary::Midnight,
        Boundary::ZiStart => DayBoundary::ZiStart,
        Boundary::Split => DayBoundary::SplitZi,
    };
    let p = four_pillars_with_clock(birth, boundary, clock).map_err(error)?;
    let mut result = json!({
        "offset_seconds": birth.offset().local_minus_utc(),
        "unix_seconds": birth.timestamp(), "nanosecond": birth.timestamp_subsec_nanos(),
        "clock":label(clock_time(birth, clock).map_err(error)?),
        "pillars":([p.year, p.month, p.day, p.hour].map(|x| x.to_string()))
    });
    if let Some(choice) = input.luck {
        let direction = match choice {
            Luck::Male => Direction::from_year(p.year.stem(), Sex::Male),
            Luck::Female => Direction::from_year(p.year.stem(), Sex::Female),
            Luck::Forward => Direction::Forward,
            Luck::Reverse => Direction::Reverse,
        };
        result["luck"] = periods(birth, direction)?;
    }
    Ok(result)
}

fn run(request: Request) -> Result<Value, Code> {
    match request {
        Request::Chart(input) => chart(input),
        Request::ToLunar(s) => {
            let date: NaiveDate = s.parse().map_err(|_| "invalid_date")?;
            if date.to_string() != s {
                return Err("invalid_date");
            }
            let lunar = LunarDate::from_gregorian(date).map_err(calendar_error)?;
            Ok(json!({"year":lunar.year(), "month":lunar.month(),
                      "leap":lunar.is_leap(), "day":lunar.day()}))
        }
        Request::ToGregorian(d) => {
            let kind = if d.leap {
                MonthKind::Leap
            } else {
                MonthKind::Regular
            };
            let date = LunarDate::new(d.year, d.month, kind, d.day).map_err(calendar_error)?;
            Ok(json!(date.to_gregorian().to_string()))
        }
        Request::Terms(year) => Ok(Value::Array(
            wanxiang::solar_terms(year)
                .map_err(error)?
                .map(|e| json!({"longitude":e.longitude, "unix_seconds":e.unix_seconds}))
                .collect(),
        )),
    }
}

/// Accept one JSON request and return either an ok value or an error code.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
#[cfg_attr(not(target_arch = "wasm32"), pyo3::pyfunction)]
pub fn calculate(input: &str) -> String {
    match serde_json::from_str(input)
        .map_err(|_| "invalid_request")
        .and_then(run)
    {
        Ok(value) => json!({"ok":value}),
        Err(code) => json!({"error":code}),
    }
    .to_string()
}

#[cfg(not(target_arch = "wasm32"))]
#[pyo3::pymodule]
mod wanxiang_bindings {
    #[pymodule_export]
    use super::calculate;
}
