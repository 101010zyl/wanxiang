//! Compute a single chart from an RFC 3339 timestamp.
use std::{env, process::ExitCode};
use wanxiang::{Clock, DateTime, DayBoundary, Longitude, clock_time, four_pillars_with_clock};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let usage =
        "usage: pillars <RFC3339 with offset> <zi|split|midnight> [mean|apparent <east degrees>]";
    let mut args = env::args().skip(1);
    let timestamp = args.next().ok_or(usage)?;
    if timestamp.ends_with("-00:00") {
        return Err("unknown local offset, choose Z or a known offset".into());
    }
    let birth = DateTime::parse_from_rfc3339(&timestamp)?;
    let boundary = match args.next().as_deref() {
        Some("zi") => DayBoundary::ZiStart,
        Some("split") => DayBoundary::SplitZi,
        Some("midnight") => DayBoundary::Midnight,
        _ => return Err(usage.into()),
    };
    let clock = match args.next().as_deref() {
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
    if args.next().is_some() {
        return Err(usage.into());
    }
    let p = four_pillars_with_clock(birth, boundary, clock)?;
    if clock != Clock::Civil {
        eprintln!("Day/hour clock: {}", clock_time(birth, clock)?);
    }
    println!("{} {} {} {}", p.year, p.month, p.day, p.hour);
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
