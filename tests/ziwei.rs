//! Derivations and competing table readings are in docs/ziwei.md.
use std::collections::HashSet;
use wanxiang::{
    Branch::{self, *},
    Element, GanZhi, NaiveDate,
    lunisolar::{LunarDate, MonthKind},
    ziwei::{Chart, LeapMonth, Palace, Star},
};

fn regular(year: i32, month: u8, day: u8) -> LunarDate {
    LunarDate::new(year, month, MonthKind::Regular, day).unwrap()
}

#[test]
fn first_day_of_a_jia_year() {
    // Volume 2 gives Bing-Yin, Fire Six and You. Count the two groups
    // separately from You and Wei, then place the four auxiliary stars.
    let chart = Chart::new(regular(1984, 1, 1), Zi, LeapMonth::Following);
    assert_eq!(chart.palace(Palace::Life).to_string(), "丙寅");
    assert_eq!(chart.body(), chart.palace(Palace::Life));
    assert_eq!(chart.bureau().element(), Element::Fire);
    assert_eq!(chart.bureau().number(), 6);
    assert_eq!(
        Star::ALL.map(|s| chart.position(s)),
        [
            You, Shen, Wu, Si, Chen, Chou, Wei, Shen, You, Xu, Hai, Zi, Chou, Si, Xu, Chen, Chen,
            Xu
        ]
    );
    // The next palace crosses the stem assignment seam at Yin.
    assert_eq!(chart.palace(Palace::Siblings).to_string(), "丁丑");
    assert_eq!(chart.palace(Palace::Parents).to_string(), "丁卯");
    let chou = Chart::new(regular(1984, 1, 1), Chou, LeapMonth::Following);
    assert_eq!(chou.palace(Palace::Life).to_string(), "丁丑");
    assert_eq!(chou.body().to_string(), "丁卯");
    assert_eq!(chou.position(Star::WenChang), You);
    assert_eq!(chou.position(Star::WenQu), Si);
}

#[test]
fn every_bureau_and_birth_day() {
    // Five consecutive lunar years start at Bing, Wu, Geng, Ren, Jia.
    // The first n days of each bureau end at Yin, see docs/ziwei.md.
    let seeds = [You, Wu, Hai, Chen, Chou, Yin];
    let mut seen = HashSet::new();
    for year in 1984..1989 {
        for month in 1..=12 {
            for day in 1..=30 {
                let Ok(date) = LunarDate::new(year, month, MonthKind::Regular, day) else {
                    continue;
                };
                for hour in Branch::ALL {
                    let c = Chart::new(date, hour, LeapMonth::Following);
                    let n = c.bureau().number();
                    seen.insert((n, day));
                    let first = seeds[usize::from(6 - n + (day - 1) % n)];
                    assert_eq!(
                        c.position(Star::ZiWei),
                        first.offset(i32::from((day - 1) / n))
                    );
                    let zi = c.position(Star::ZiWei).index();
                    let fu = c.position(Star::TianFu).index();
                    assert_eq!((zi + fu) % 12, 4);
                    assert_eq!(zi == fu, zi == Yin.index() || zi == Shen.index());
                }
            }
        }
    }
    assert_eq!(seen.len(), 150);
}

#[test]
fn twelve_labels_for_every_month_and_hour() {
    let first = ["丙寅", "戊寅", "庚寅", "壬寅", "甲寅"];
    for year in 1984..1994 {
        for month in 1..=12 {
            for hour in Branch::ALL {
                let date = regular(year, month, 1);
                let c = Chart::new(date, hour, LeapMonth::Repeat);
                assert_eq!(c, Chart::new(date, hour, LeapMonth::Following));
                let ring = Palace::ALL.map(|p| c.palace(p));
                assert_eq!(
                    ring.map(GanZhi::branch)
                        .into_iter()
                        .collect::<HashSet<_>>()
                        .len(),
                    12
                );
                let i = ring.iter().position(|g| g.branch() == Yin).unwrap();
                assert_eq!(ring[i].to_string(), first[(year - 1984) as usize % 5]);
                for step in 0..12 {
                    assert_eq!(ring[(i + 12 - step) % 12], ring[i].offset(step as i32));
                }
                assert!(ring.contains(&c.body()));
                let body = ring.iter().position(|g| *g == c.body()).unwrap();
                assert_eq!(body % 2, 0);
            }
        }
    }
}

#[test]
fn leap_month_policy_is_local_to_month_counting() {
    let date = LunarDate::from_gregorian("2033-12-22".parse::<NaiveDate>().unwrap()).unwrap();
    assert!(date.is_leap());
    let same = Chart::new(date, Zi, LeapMonth::Repeat);
    let next = Chart::new(date, Zi, LeapMonth::Following);
    assert_eq!(
        same,
        Chart::new(regular(2033, 11, 1), Zi, LeapMonth::Following)
    );
    assert_eq!(
        next,
        Chart::new(regular(2033, 12, 1), Zi, LeapMonth::Repeat)
    );
    assert_eq!(same.palace(Palace::Life).branch(), Zi);
    assert_eq!(next.palace(Palace::Life).branch(), Chou);
    assert_eq!(same.position(Star::WenChang), next.position(Star::WenChang));
    assert_eq!(
        same.position(Star::ZuoFu).offset(1),
        next.position(Star::ZuoFu)
    );
    assert_eq!(
        same.position(Star::YouBi).offset(-1),
        next.position(Star::YouBi)
    );
}
