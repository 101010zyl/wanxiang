//! Visit distinct positions, keeping overlapping patterns and repeated branches.
use wanxiang::{DateTime, DayBoundary, PunishmentRule, four_pillars};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let birth = DateTime::parse_from_rfc3339("2016-12-12T08:00:00+08:00")?;
    let chart = four_pillars(birth, DayBoundary::Midnight)?;
    let pillars = [chart.year, chart.month, chart.day, chart.hour];
    let names = ["Year", "Month", "Day", "Hour"];
    let rule = PunishmentRule::ClosedCycles;

    for (i, left) in pillars.iter().enumerate() {
        let a = left.branch();
        for (j, right) in pillars.iter().enumerate().skip(i + 1) {
            let b = right.branch();
            let (x, y) = (names[i], names[j]);
            for (matched, label) in [
                (left.stem().combines_with(right.stem()), "五合"),
                (a.combines_with(b), "六合"),
                (a.clashes_with(b), "冲"),
                (a.harms(b), "害"),
                (a.breaks(b), "破"),
                (a == b && a.punishes(b, rule), "自刑"),
            ] {
                if matched {
                    println!("{x} {left} + {y} {right}  {label}");
                }
            }
            if a != b && a.punishes(b, rule) {
                println!("{x} {left} → {y} {right}  刑");
            }
            if a != b && b.punishes(a, rule) {
                println!("{y} {right} → {x} {left}  刑");
            }
            for (k, third) in pillars.iter().enumerate().skip(j + 1) {
                let c = third.branch();
                for (group, label) in [
                    (a.three_harmony(b, c), "三合"),
                    (a.seasonal_meeting(b, c), "三会"),
                ] {
                    if let Some(element) = group {
                        println!(
                            "{x} {left} + {y} {right} + {} {third}  {label} {element:?}",
                            names[k]
                        );
                    }
                }
            }
        }
    }
    Ok(())
}
