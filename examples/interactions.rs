//! Two distinct Water groups share the year and month pillars.
use wanxiang::{DateTime, DayBoundary, PunishmentRule, four_pillars};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let birth = DateTime::parse_from_rfc3339("2016-12-12T08:00:00+08:00")?;
    let chart = four_pillars(birth, DayBoundary::Midnight)?;
    for (position, pillar) in chart.ordered() {
        println!("{position:?} {pillar}");
    }
    for pattern in chart.interactions(PunishmentRule::ClosedCycles) {
        println!("{pattern:?}");
    }
    Ok(())
}
