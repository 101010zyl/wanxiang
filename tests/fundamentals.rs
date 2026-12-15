//! Golden tables and their chapter and edition references are documented in docs/ganzhi.md.
use proptest::{
    prelude::*,
    test_runner::{FileFailurePersistence, RngSeed},
};
use std::collections::HashSet;
use wanxiang::{
    Branch,
    EarthGrowth::{FollowsFire, FollowsWater},
    Element::{self, *},
    ElementRelation::*,
    GanZhi, GrowthStage, NaYin, Stem, TenGod,
    YinYang::{Yang, Yin},
};

const ELEMENTS: [Element; 5] = [Wood, Fire, Earth, Metal, Water];

#[test]
fn checked_cycles_and_their_projections() {
    for index in [i32::MIN, -60, -1, 60, 256, i32::MAX] {
        assert!(GanZhi::from_index(index).is_none());
        assert!(Stem::from_index(index).is_none());
        assert!(Branch::from_index(index).is_none());
    }
    assert_eq!(Stem::from_index(10), None);
    assert_eq!(Branch::from_index(12), None);
    // A direct simultaneous walk supplies the inverse of the constructor.
    let cycle: Vec<_> = Stem::ALL
        .into_iter()
        .cycle()
        .zip(Branch::ALL.into_iter().cycle())
        .take(60)
        .collect();
    for (i, s) in Stem::ALL.into_iter().enumerate() {
        assert_eq!(Stem::from_index(i as i32), Some(s));
        assert_eq!(s.index() as usize, i);
        assert_eq!(s.yin_yang(), [Yang, Yin][i % 2]);
        assert_eq!(s.element(), ELEMENTS[i / 2]);
        for b in Branch::ALL {
            let pair = GanZhi::new(s, b);
            let index = cycle.iter().position(|&p| p == (s, b));
            assert_eq!(pair.map(|p| p.index() as usize), index);
            assert_eq!(pair.is_some(), s.yin_yang() == b.yin_yang());
            if let Some(p) = pair {
                assert_eq!(GanZhi::from_index(p.index().into()), Some(p));
                assert_eq!((p.stem(), p.branch()), (s, b));
            }
        }
    }
}

fn check_offset(p: GanZhi, n: i32) {
    let q = p.offset(n);
    let expected = (i64::from(p.index()) + i64::from(n)).rem_euclid(60);
    assert_eq!(i64::from(q.index()), expected);
    assert_eq!(q.stem(), p.stem().offset(n));
    assert_eq!(q.branch(), p.branch().offset(n));
    assert_eq!(q.offset(-(n % 60)), p);
}

#[test]
fn extreme_offsets_never_overflow() {
    for i in 0..60 {
        for n in [i32::MIN, i32::MAX, -61, -60, -1, 0, 1, 60, 61] {
            check_offset(GanZhi::cyclic(i), n);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: RngSeed::Fixed(20261214),
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]
    #[test]
    fn signed_steps_compose(index in any::<i32>(), a in any::<i32>(), b in any::<i32>()) {
        let p = GanZhi::cyclic(index);
        check_offset(p, a);
        prop_assert_eq!(p.offset(a).offset(b), p.offset(a % 60 + b % 60));
    }
}

#[test]
fn directed_element_cycles() {
    // Generating and controlling successors in 評註淵海子平, 論五行相生相剋.
    let generates = [Fire, Earth, Metal, Water, Wood];
    let controls = [Earth, Metal, Water, Wood, Fire];
    for (i, a) in ELEMENTS.into_iter().enumerate() {
        let mut relations = HashSet::new();
        for (j, b) in ELEMENTS.into_iter().enumerate() {
            let r = a.relation_to(b);
            assert!(relations.insert(r));
            assert_eq!(r == Same, a == b);
            assert_eq!(r == Generates, generates[i] == b);
            assert_eq!(r == Controls, controls[i] == b);
            assert_eq!(r == GeneratedBy, generates[j] == a);
            assert_eq!(r == ControlledBy, controls[j] == a);
        }
    }
}

#[test]
fn ten_gods_from_the_two_target_tables() {
    use TenGod::*;
    // 命理探源, 十干生克定名. Columns are reference stems.
    // Rows alternate the polarities, normalizing 敗財 and 偏官.
    let roles = [
        BiJian, JieCai, ShiShen, ShangGuan, PianCai, ZhengCai, QiSha, ZhengGuan, PianYin, ZhengYin,
    ];
    let columns = [
        "0123456789",
        "1032547698",
        "2345678901",
        "3254769810",
        "4567890123",
        "5476981032",
        "6789012345",
        "7698103254",
        "8901234567",
        "9810325476",
    ];
    for (day, column) in Stem::ALL.into_iter().zip(columns) {
        let mut distinct = HashSet::new();
        for (target, role) in column.bytes().zip(roles) {
            let other = Stem::ALL[(target - b'0') as usize];
            assert_eq!(day.ten_god(other), role);
            assert!(distinct.insert(day.ten_god(other)));
            let partner = |s: Stem| Stem::ALL[(s.index() ^ 1) as usize];
            assert_eq!(partner(day).ten_god(partner(other)), role);
            assert_ne!(day.ten_god(partner(other)), role);
            assert_eq!(other.ten_god(day) == role, day.element() == other.element());
        }
        assert_eq!(distinct.len(), 10);
        assert_eq!(day.ten_god(day), BiJian);
    }
}

#[test]
fn branch_polarity_and_fixed_ranks() {
    use Stem::*;
    // 又地支藏遁歌 membership, with the fixed rank order documented in the rule notes.
    let ranked: [&[Stem]; 12] = [
        &[Gui],
        &[Ji, Gui, Xin],
        &[Jia, Bing, Wu],
        &[Yi],
        &[Wu, Yi, Gui],
        &[Bing, Geng, Wu],
        &[Ding, Ji],
        &[Ji, Ding, Yi],
        &[Geng, Ren, Wu],
        &[Xin],
        &[Wu, Xin, Ding],
        &[Ren, Jia],
    ];
    let elements = [
        Water, Earth, Wood, Wood, Earth, Fire, Fire, Earth, Metal, Metal, Earth, Water,
    ];
    for (i, branch) in Branch::ALL.into_iter().enumerate() {
        assert_eq!(Branch::from_index(i as i32), Some(branch));
        assert_eq!(branch.index() as usize, i);
        assert_eq!(branch.yin_yang(), [Yang, Yin][i % 2]);
        assert_eq!(branch.element(), elements[i]);
        let it = branch.hidden_stems().iter();
        assert_eq!(it.len(), ranked[i].len());
        let list = branch.hidden_stems();
        assert_eq!(list.main().element(), elements[i]);
        assert_eq!(list.main(), ranked[i][0]);
        assert_eq!(list.middle(), ranked[i].get(1).copied());
        assert_eq!(list.residual(), ranked[i].get(2).copied());
        assert!(list.iter().eq(ranked[i].iter().copied()));
    }
}

#[test]
fn xun_omits_exactly_two_branches() {
    for start in (0..60).step_by(10) {
        let first = GanZhi::cyclic(start);
        let xun = first.xun();
        assert_eq!(xun.first(), first);
        assert_eq!(first.stem(), Stem::Jia);
        let mut seen = HashSet::new();
        for i in 0..10 {
            let p = first.offset(i);
            assert_eq!(p.xun(), xun);
            seen.insert(p.branch());
        }
        assert!(
            Branch::ALL
                .into_iter()
                .filter(|b| !seen.contains(b))
                .eq(xun.void_branches())
        );
    }
}

#[test]
fn sounds_grouped_by_element() {
    use NaYin::*;
    // 三命通會, vol. 1. Group the names by element, independently of the runtime order.
    let by_element = [
        [
            (2, DaLinMu),
            (9, YangLiuMu),
            (13, SongBaiMu),
            (17, PingDiMu),
            (24, SangZheMu),
            (28, ShiLiuMu),
        ],
        [
            (1, LuZhongHuo),
            (5, ShanTouHuo),
            (12, PiLiHuo),
            (16, ShanXiaHuo),
            (20, FuDengHuo),
            (27, TianShangHuo),
        ],
        [
            (3, LuPangTu),
            (7, ChengTouTu),
            (11, WuShangTu),
            (18, BiShangTu),
            (22, DaYiTu),
            (26, ShaZhongTu),
        ],
        [
            (0, HaiZhongJin),
            (4, JianFengJin),
            (8, BaiLaJin),
            (15, ShaZhongJin),
            (19, JinBoJin),
            (23, ChaiChuanJin),
        ],
        [
            (6, JianXiaShui),
            (10, QuanZhongShui),
            (14, ChangLiuShui),
            (21, TianHeShui),
            (25, DaXiShui),
            (29, DaHaiShui),
        ],
    ];
    let mut distinct = HashSet::new();
    for (element, group) in ELEMENTS.into_iter().zip(by_element) {
        for (i, expected) in group {
            let p = GanZhi::cyclic(i * 2);
            assert_eq!(p.na_yin(), expected);
            assert_eq!(p.offset(1).na_yin(), expected);
            assert_eq!(expected.element(), element);
            assert!(distinct.insert(expected));
        }
    }
}

#[test]
fn growth_from_the_yang_columns_and_yin_reversal() {
    use GrowthStage::*;
    let stages = [
        ChangSheng, MuYu, GuanDai, LinGuan, DiWang, Shuai, Bing, Si, Mu, Jue, Tai, Yang,
    ];
    for earth in [FollowsFire, FollowsWater] {
        // The yin partner begins where its yang partner dies (子平真詮, 論陰陽生死).
        let earth_start = if earth == FollowsFire {
            Branch::Yin
        } else {
            Branch::Shen
        };
        let starts = [
            Branch::Hai,
            Branch::Yin,
            earth_start,
            Branch::Si,
            Branch::Shen,
        ];
        for (stems, start) in Stem::ALL.as_chunks::<2>().0.iter().zip(starts) {
            for (i, stage) in stages.into_iter().enumerate() {
                let yang = start.offset(i as i32);
                let yin = start.offset(7 - i as i32);
                assert_eq!(stems[0].growth_stage(yang, earth), stage);
                assert_eq!(stems[1].growth_stage(yin, earth), stage);
            }
        }
    }
}
