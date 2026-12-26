//! Compare two explicit rules at the start of leap month eleven.
use wanxiang::{
    Branch,
    lunisolar::LunarDate,
    ziwei::{Chart, LeapMonth, Palace, Star},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let date = LunarDate::from_gregorian("2033-12-22".parse()?)?;
    for rule in [LeapMonth::Repeat, LeapMonth::Following] {
        let chart = Chart::new(date, Branch::Zi, rule);
        println!(
            "{rule:?}   Body {}   {:?} {}",
            chart.body(),
            chart.bureau().element(),
            chart.bureau().number()
        );
        for palace in Palace::ALL {
            let label = chart.palace(palace);
            print!("{label}  {palace:?}");
            for star in Star::ALL {
                if chart.position(star) == label.branch() {
                    print!("  {star:?}");
                }
            }
            println!();
        }
    }
    Ok(())
}
