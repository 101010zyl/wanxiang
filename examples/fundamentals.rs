//! Compose stem and branch calculations for a synthetic chart.
use wanxiang::{Clock, DateTime, DayBoundary, EarthGrowth, four_pillars_with_clock};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let birth = DateTime::parse_from_rfc3339("2024-02-29T14:35:00+08:00")?;
    let chart = four_pillars_with_clock(birth, DayBoundary::Midnight, Clock::Civil)?;
    let day = chart.day.stem();
    let earth = EarthGrowth::FollowsFire;
    for (label, pillar) in [
        ("Year", chart.year),
        ("Month", chart.month),
        ("Day", chart.day),
        ("Hour", chart.hour),
    ] {
        let stem = pillar.stem();
        let branch = pillar.branch();
        let sound = pillar.na_yin();
        let xun = pillar.xun();
        println!(
            "{label} {pillar}  {:?} {:?} / {:?} {:?}",
            stem.yin_yang(),
            stem.element(),
            branch.yin_yang(),
            branch.element()
        );
        println!("  {:?} relative to {day:?}", day.ten_god(stem));
        for hidden in branch.hidden_stems().iter() {
            println!("  Hidden {hidden:?}  {:?}", day.ten_god(hidden));
        }
        println!(
            "  {sound:?} ({:?})  {:?}  void {:?}",
            sound.element(),
            xun,
            xun.void_branches()
        );
        println!(
            "  Day stage {:?}  seated stage {:?}",
            day.growth_stage(branch, earth),
            stem.growth_stage(branch, earth)
        );
    }
    Ok(())
}
