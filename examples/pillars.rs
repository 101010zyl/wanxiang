//! Resolve a birth once, then select the clock used for the day and hour.
use std::{env, process::ExitCode};
use wanxiang::luck::{Cycle, Direction};
use wanxiang::{
    Clock, DateTime, DayBoundary, FixedOffset, Longitude, clock_time, four_pillars_with_clock,
};

fn resolve(
    timestamp: &str,
    zone: Option<&str>,
) -> Result<DateTime<FixedOffset>, Box<dyn std::error::Error>> {
    if let Some(name) = zone {
        #[cfg(feature = "iana")]
        return Ok(wanxiang::resolve_local(timestamp.parse()?, name.parse()?)?);
        #[cfg(not(feature = "iana"))]
        return Err(format!("enable --features iana to resolve {name}").into());
    }
    if timestamp.ends_with("-00:00") {
        return Err("unknown local offset, choose Z or a known offset".into());
    }
    Ok(DateTime::parse_from_rfc3339(timestamp)?)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let usage = "usage: pillars [--zone IANA] <timestamp> <zi|split|midnight> [mean|apparent <east degrees>] [--luck forward|reverse]";
    let mut args = env::args().skip(1).peekable();
    let zone = if args.next_if(|s| s == "--zone").is_some() {
        Some(args.next().ok_or(usage)?)
    } else {
        None
    };
    let birth = resolve(&args.next().ok_or(usage)?, zone.as_deref())?;
    let boundary = match args.next().as_deref() {
        Some("zi") => DayBoundary::ZiStart,
        Some("split") => DayBoundary::SplitZi,
        Some("midnight") => DayBoundary::Midnight,
        _ => return Err(usage.into()),
    };
    let clock = match args.next_if(|s| s != "--luck").as_deref() {
        None => Clock::Civil,
        Some(name @ ("mean" | "apparent")) => {
            let lon = Longitude::from_degrees(args.next().ok_or(usage)?.parse()?)?;
            if name == "mean" {
                Clock::LocalMean(lon)
            } else {
                Clock::LocalApparent(lon)
            }
        }
        _ => return Err(usage.into()),
    };
    let direction = match args.next().as_deref() {
        None => None,
        Some("--luck") => match args.next().as_deref() {
            Some("forward") => Some(Direction::Forward),
            Some("reverse") => Some(Direction::Reverse),
            _ => return Err(usage.into()),
        },
        _ => return Err(usage.into()),
    };
    if args.next().is_some() {
        return Err(usage.into());
    }
    let p = four_pillars_with_clock(birth, boundary, clock)?;
    if zone.is_some() {
        eprintln!("Resolved birth: {birth}");
    }
    if clock != Clock::Civil {
        eprintln!("Day/hour clock: {}", clock_time(birth, clock)?);
    }
    println!("{} {} {} {}", p.year, p.month, p.day, p.hour);
    if let Some(direction) = direction {
        let cycle = Cycle::new(birth, direction)?;
        let age = cycle.start_age();
        println!(
            "Jie {}° at epoch second {}",
            cycle.jie().longitude,
            cycle.jie().unix_seconds
        );
        println!(
            "Start age {}y {}m {}d + {}",
            age.years,
            age.months,
            age.days,
            chrono::NaiveTime::MIN + age.subday
        );
        for n in 0..8 {
            let period = cycle.period(n);
            println!("{}  {}", period.pillar, period.start);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(all(test, feature = "iana"))]
mod tests {
    use super::*;
    use wanxiang::Error;

    #[test]
    fn resolve_once_before_selecting_a_clock() {
        let name = Some("America/New_York");
        for (local, error) in [
            ("2025-03-09T02:30:00", Error::NonexistentTime),
            ("2025-11-02T01:30:00", Error::AmbiguousTime),
        ] {
            let e = resolve(local, name).unwrap_err();
            assert_eq!(e.downcast_ref(), Some(&error));
        }
        assert!(resolve("2025-11-02T01:30:00-04:00", name).is_err());
        assert!(resolve("2025-11-02T01:30:00-00:00", None).is_err());
        let earlier = resolve("2025-11-02T01:30:00-04:00", None).unwrap();
        let later = resolve("2025-11-02T01:30:00-05:00", None).unwrap();
        assert_eq!(later.timestamp() - earlier.timestamp(), 3600);
        let birth = resolve("2024-02-04T16:30:00", Some("Asia/Shanghai")).unwrap();
        assert_eq!(birth, resolve("2024-02-04T16:30:00+08:00", None).unwrap());
        let clock = Clock::LocalApparent(Longitude::from_degrees(116.4).unwrap());
        let label = clock_time(birth, clock).unwrap();
        let lichun = wanxiang::solar_terms(2024).unwrap().nth(2).unwrap();
        assert!(label.and_utc().timestamp() - 8 * 3600 < lichun.unix_seconds);
        assert!(birth.timestamp() > lichun.unix_seconds);
        let p = four_pillars_with_clock(birth, DayBoundary::SplitZi, clock).unwrap();
        assert_eq!((p.year.index(), p.month.index()), (40, 2));
    }
}
