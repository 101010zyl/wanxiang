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

#[test]
fn four_transformations_for_every_stem_and_source() {
    use Star::*;
    use wanxiang::{Stem, ziwei::TransformationTable::*};
    // Read vertically by role, following the three sources in docs/ziwei.md.
    let lu = [
        LianZhen, TianJi, TianTong, TaiYin, TanLang, WuQu, TaiYang, JuMen, TianLiang, PoJun,
    ];
    let quan = [
        PoJun, TianLiang, TianJi, TianTong, TaiYin, TanLang, WuQu, TaiYang, ZiWei, JuMen,
    ];
    let ji = [
        TaiYang, TaiYin, LianZhen, JuMen, TianJi, WenQu, TianTong, WenChang, WuQu, TanLang,
    ];
    for (table, wu, geng, ren) in [
        (QuanShu, YouBi, TaiYin, TianFu),
        (DouShuJuan, TaiYang, TianFu, TianFu),
        (YunZhongQing, YouBi, TaiYin, ZuoFu),
    ] {
        let ke = [
            WuQu, ZiWei, WenChang, TianJi, wu, TianLiang, geng, WenQu, ren, TaiYin,
        ];
        let rows = Stem::ALL.map(|s| table.for_stem(s));
        assert_eq!(rows.map(|r| r.lu), lu);
        assert_eq!(rows.map(|r| r.quan), quan);
        assert_eq!(rows.map(|r| r.ke), ke);
        assert_eq!(rows.map(|r| r.ji), ji);
        for year in 1984..2044 {
            let c = Chart::new(regular(year, 1, 1), Zi, LeapMonth::Repeat);
            assert_eq!(c.lunar_year().index(), (year - 1984) as u8);
            assert_eq!(c.transformations(table), rows[(year - 1984) as usize % 10]);
        }
    }
}

#[test]
fn same_palace_does_not_imply_same_transformation() {
    use wanxiang::ziwei::TransformationTable::*;
    let date = LunarDate::new(2012, 4, MonthKind::Leap, 1).unwrap();
    for (policy, fu, zuo) in [
        (LeapMonth::Repeat, Wei, Wei),
        (LeapMonth::Following, Mao, Shen),
    ] {
        let c = Chart::new(date, Zi, policy);
        assert_eq!(c.lunar_year().to_string(), "壬辰");
        let a = c.transformations(QuanShu).ke;
        let b = c.transformations(YunZhongQing).ke;
        assert_eq!((a, b), (Star::TianFu, Star::ZuoFu));
        assert_eq!((c.position(a), c.position(b)), (fu, zuo));
    }
}

#[test]
fn lunar_new_year_even_before_lichun() {
    use wanxiang::ziwei::TransformationTable::QuanShu;
    let date = LunarDate::from_gregorian("1984-02-02".parse().unwrap()).unwrap();
    let c = Chart::new(date, Zi, LeapMonth::Repeat);
    let other = Chart::new(regular(1989, 1, 1), Zi, LeapMonth::Repeat);
    assert_eq!(c.palace(Palace::Life), other.palace(Palace::Life));
    assert_ne!(c, other);
    assert_eq!(c.lunar_year().to_string(), "甲子");
    assert_eq!(c.transformations(QuanShu).lu, Star::LianZhen);
    assert_eq!(other.transformations(QuanShu).lu, Star::WuQu);
}

#[test]
fn auxiliary_positions_across_the_cycle() {
    // The three stem columns and the hour-at-Zi row in docs/ziwei.md,
    // in cycle order. The hourly arrays cross the Hai/Zi seam.
    use wanxiang::ziwei::HorseRule::*;
    let lu = [Yin, Mao, Si, Wu, Si, Wu, Shen, You, Hai, Zi];
    let kui = [Chou, Zi, Hai, Hai, Chou, Zi, Chou, Wu, Mao, Mao];
    let yue = [Wei, Shen, You, You, Wei, Shen, Wei, Yin, Si, Si];
    let kong = [Hai, Xu, You, Shen, Wei, Wu, Si, Chen, Mao, Yin, Chou, Zi];
    let jie = [Hai, Zi, Chou, Yin, Mao, Chen, Si, Wu, Wei, Shen, You, Xu];
    // Year branches Zi to Hai, repeated in groups of four.
    let horses = [Yin, Hai, Shen, Si];
    for index in 0..60 {
        for hour in Branch::ALL {
            let date = regular(1984 + index as i32, 1, 1);
            let c = Chart::new(date, hour, LeapMonth::Repeat);
            let a = c.auxiliary(BirthYear);
            let h = usize::from(hour.index());
            assert_eq!(
                (a.lu_cun, a.tian_kui, a.tian_yue),
                (lu[index % 10], kui[index % 10], yue[index % 10])
            );
            assert_eq!(a.qing_yang.offset(-1), a.lu_cun);
            assert_eq!(a.tuo_luo.offset(1), a.lu_cun);
            assert_eq!((a.di_kong, a.di_jie), (kong[h], jie[h]));
            assert_eq!(a.huo_xing, hour.offset([2, 3, 1, 9][index % 4]));
            assert_eq!(a.ling_xing, hour.offset([10, 10, 3, 10][index % 4]));
            assert_eq!(a.tian_ma, horses[index % 4]);
            assert_eq!(
                c.auxiliary(CountedMonth),
                wanxiang::ziwei::Auxiliary { tian_ma: Shen, ..a }
            );
        }
    }
}

#[test]
fn monthly_horse_tracks_only_the_counted_month() {
    use wanxiang::ziwei::HorseRule::*;
    let months = [Shen, Si, Yin, Hai, Shen, Si, Yin, Hai, Shen, Si, Yin, Hai];
    for (i, expected) in months.into_iter().enumerate() {
        let c = Chart::new(regular(2012, i as u8 + 1, 1), Mao, LeapMonth::Following);
        assert_eq!(c.auxiliary(CountedMonth).tian_ma, expected);
        assert_eq!(c.auxiliary(BirthYear).tian_ma, Yin);
    }
    let d = LunarDate::new(2012, 4, MonthKind::Leap, 1).unwrap();
    let same = Chart::new(d, Mao, LeapMonth::Repeat);
    let next = Chart::new(d, Mao, LeapMonth::Following);
    assert_eq!(same.auxiliary(BirthYear), next.auxiliary(BirthYear));
    let a = same.auxiliary(BirthYear);
    assert_eq!((a.huo_xing, a.ling_xing, a.tian_ma), (Si, Chou, Yin));
    assert_eq!(same.auxiliary(CountedMonth).tian_ma, Hai);
    assert_eq!(next.auxiliary(CountedMonth).tian_ma, Shen);
}

#[test]
fn decades_begin_in_life_and_minor_years_at_the_birth_group_anchor() {
    use wanxiang::luck::{Direction::*, Sex::*};
    // 1984-02-02 is lunar Jia-Zi, before the solar year changes.
    // The Fire bureau starts at age six in Yin. Annual age one is Xu.
    let c = Chart::new(regular(1984, 1, 1), Zi, LeapMonth::Repeat);
    for (sex, step, next) in [
        (Male, Forward, Palace::Parents),
        (Female, Reverse, Palace::Siblings),
    ] {
        let schedule = c.limits(sex);
        assert_eq!(
            (schedule.decade_direction(), schedule.minor_direction()),
            (step, step)
        );
        let a = schedule.ages(Palace::Life);
        assert_eq!((a.decade_start, a.decade_end), (6, 15));
        assert_eq!(schedule.ages(next).decade_start, 16);
        assert_eq!(schedule.ages(Palace::Wealth).minor_start, 1);
        assert_eq!(a.minor_start, if sex == Male { 5 } else { 9 });
    }
    // Yi-Chou is Yin. Only the decade direction reverses from Jia-Zi.
    let yin = Chart::new(regular(1985, 1, 1), Zi, LeapMonth::Repeat);
    assert_eq!(yin.limits(Male).decade_direction(), Reverse);
    assert_eq!(yin.limits(Male).minor_direction(), Forward);
    assert_eq!(yin.limits(Female).decade_direction(), Forward);
    assert_eq!(yin.limits(Female).minor_direction(), Reverse);
}

#[test]
fn all_palaces_receive_each_age_band_once() {
    use wanxiang::luck::Sex::*;
    let mut coverage = HashSet::new();
    let starts = [Xu, Wei, Chen, Chou];
    for year in 1984..2044 {
        for hour in Branch::ALL {
            let c = Chart::new(regular(year, 1, 1), hour, LeapMonth::Repeat);
            for sex in [Male, Female] {
                let schedule = c.limits(sex);
                let first = c.bureau().number();
                coverage.insert((first, sex == Male, year % 2));
                let mut decades = vec![];
                let mut annual = vec![];
                for p in Palace::ALL {
                    let a = schedule.ages(p);
                    assert_eq!(a.decade_end, a.decade_start + 9);
                    decades.push(a.decade_start);
                    annual.push(a.minor_start);
                    let branch = c.palace(p).branch();
                    let offset = i32::from(a.minor_start) - 1;
                    let anchor = starts[(year % 4) as usize];
                    assert_eq!(
                        branch,
                        anchor.offset(if sex == Male { offset } else { -offset })
                    );
                }
                decades.sort_unstable();
                annual.sort_unstable();
                assert_eq!(decades, (0..12).map(|i| first + i * 10).collect::<Vec<_>>());
                assert_eq!(annual, (1..=12).collect::<Vec<_>>());
            }
        }
    }
    assert_eq!(coverage.len(), 20);
}
