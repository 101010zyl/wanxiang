//! Positive sets from docs/interactions.md. Check every other input too.
use wanxiang::{Branch, Branch::*, Element, Element::*, PunishmentRule::*, Stem};

fn paired<T: Copy + Eq>(pairs: &[[T; 2]], a: T, b: T) -> bool {
    pairs.contains(&[a, b]) || pairs.contains(&[b, a])
}

#[test]
fn all_stem_pairs() {
    use Stem::*;
    let pairs = [[Jia, Ji], [Yi, Geng], [Bing, Xin], [Ding, Ren], [Wu, Gui]];
    for a in Stem::ALL {
        for b in Stem::ALL {
            assert_eq!(a.combines_with(b), paired(&pairs, a, b), "{a:?} {b:?}");
        }
    }
}

#[test]
fn all_symmetric_branch_pairs() {
    let combinations = [
        [Zi, Chou],
        [Yin, Hai],
        [Mao, Xu],
        [Chen, You],
        [Si, Shen],
        [Wu, Wei],
    ];
    let clashes = [
        [Zi, Wu],
        [Chou, Wei],
        [Yin, Shen],
        [Mao, You],
        [Chen, Xu],
        [Si, Hai],
    ];
    let harms = [
        [Zi, Wei],
        [Chou, Wu],
        [Yin, Si],
        [Mao, Chen],
        [Shen, Hai],
        [You, Xu],
    ];
    let breaks = [
        [Zi, You],
        [Yin, Hai],
        [Chen, Chou],
        [Wu, Mao],
        [Shen, Si],
        [Xu, Wei],
    ];
    for a in Branch::ALL {
        for b in Branch::ALL {
            assert_eq!(
                a.combines_with(b),
                paired(&combinations, a, b),
                "{a:?} {b:?}"
            );
            assert_eq!(a.clashes_with(b), paired(&clashes, a, b), "{a:?} {b:?}");
            assert_eq!(a.harms(b), paired(&harms, a, b), "{a:?} {b:?}");
            assert_eq!(a.breaks(b), paired(&breaks, a, b), "{a:?} {b:?}");
        }
    }
}

const HARMONIES: [([Branch; 3], Element); 4] = [
    ([Shen, Zi, Chen], Water),
    ([Yin, Wu, Xu], Fire),
    ([Si, You, Chou], Metal),
    ([Hai, Mao, Wei], Wood),
];
const MEETINGS: [([Branch; 3], Element); 4] = [
    ([Yin, Mao, Chen], Wood),
    ([Si, Wu, Wei], Fire),
    ([Shen, You, Xu], Metal),
    ([Hai, Zi, Chou], Water),
];

#[test]
fn all_directed_punishments() {
    // Align triples as in 三命通會, 論三刑. The open-chain reading is
    // specified separately from the summary and 朋刑 in 六壬大全, 刑.
    let cycles = HARMONIES
        .into_iter()
        .zip(MEETINGS)
        .flat_map(|((left, _), (right, _))| left.into_iter().zip(right));
    let chains = [
        (Yin, Si),
        (Si, Shen),
        (Chou, Xu),
        (Xu, Wei),
        (Zi, Mao),
        (Mao, Zi),
        (Chen, Chen),
        (Wu, Wu),
        (You, You),
        (Hai, Hai),
    ];
    for a in Branch::ALL {
        for b in Branch::ALL {
            let closed = cycles.clone().any(|pair| pair == (a, b));
            assert_eq!(a.punishes(b, ClosedCycles), closed, "{a:?} → {b:?}");
            assert_eq!(
                a.punishes(b, OpenChains),
                chains.contains(&(a, b)),
                "{a:?} → {b:?}"
            );
        }
    }
}

#[test]
fn all_ordered_triples_including_repetitions() {
    for a in Branch::ALL {
        for b in Branch::ALL {
            for c in Branch::ALL {
                let expected = |groups: &[([Branch; 3], Element)]| {
                    groups.iter().find_map(|(members, element)| {
                        members
                            .iter()
                            .all(|x| [a, b, c].contains(x))
                            .then_some(*element)
                    })
                };
                assert_eq!(
                    a.three_harmony(b, c),
                    expected(&HARMONIES),
                    "{a:?} {b:?} {c:?}"
                );
                assert_eq!(
                    a.seasonal_meeting(b, c),
                    expected(&MEETINGS),
                    "{a:?} {b:?} {c:?}"
                );
            }
        }
    }
}

#[test]
fn repeated_chen_has_two_harmonies_and_one_self_pair() {
    use wanxiang::{DateTime, DayBoundary, Interaction::*, PillarPosition::*, four_pillars};
    let birth = DateTime::parse_from_rfc3339("2016-12-12T08:00:00+08:00").unwrap();
    let p = four_pillars(birth, DayBoundary::Midnight).unwrap();
    assert_eq!(p.ordered().map(|(_, g)| g.branch()), [Shen, Zi, Chen, Chen]);
    for rule in [ClosedCycles, OpenChains] {
        assert_eq!(
            p.interactions(rule),
            [
                ThreeHarmony([Year, Month, Day], Water),
                ThreeHarmony([Year, Month, Hour], Water),
                SelfPunishment([Day, Hour]),
            ]
        );
    }
}

#[test]
fn distinct_slots_and_directed_edges_survive_chart_assembly() {
    use wanxiang::{FourPillars, GanZhi, Interaction::*, PillarPosition::*};
    let [year, month, day, hour] = [8, 2, 0, 3].map(GanZhi::cyclic);
    let chart = FourPillars {
        year,
        month,
        day,
        hour,
    }; // 申寅子卯
    let closed = chart.interactions(ClosedCycles);
    let open = chart.interactions(OpenChains);
    assert!(closed.contains(&Clash([Year, Month])));
    assert!(closed.contains(&Punishment([Year, Month])));
    assert!(!open.contains(&Punishment([Year, Month])));
    assert!(open.contains(&Punishment([Day, Hour])));
    assert!(open.contains(&Punishment([Hour, Day])));
    assert_eq!(closed.len(), open.len() + 1);
    let same = GanZhi::cyclic(4);
    let all = FourPillars {
        year: same,
        month: same,
        day: same,
        hour: same,
    };
    assert_eq!(
        all.interactions(OpenChains),
        [
            SelfPunishment([Year, Month]),
            SelfPunishment([Year, Day]),
            SelfPunishment([Year, Hour]),
            SelfPunishment([Month, Day]),
            SelfPunishment([Month, Hour]),
            SelfPunishment([Day, Hour]),
        ]
    );
}
