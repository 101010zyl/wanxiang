//! Structural patterns on supplied stems and branches.
use crate::{Branch, Element, Stem};

/// Which directed 刑 pairs to count. Mutual and self pairs agree.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum PunishmentRule {
    /// 寅 → 巳 → 申 → 寅 and 丑 → 戌 → 未 → 丑 (三命通會).
    ClosedCycles,
    /// 寅 → 巳 → 申 and 丑 → 戌 → 未 (朋刑 reading of 六壬大全).
    OpenChains,
}

impl Stem {
    /// Membership in one of the five stem pairs (五合), regardless of transformation.
    pub const fn combines_with(self, other: Self) -> bool {
        self.index().abs_diff(other.index()) == 5
    }
}

impl Branch {
    /// Membership in one of the six branch pairs (六合).
    pub const fn combines_with(self, other: Self) -> bool {
        (self.index() + other.index()) % 12 == 1
    }

    /// Opposite positions in the branch cycle (六冲).
    pub const fn clashes_with(self, other: Self) -> bool {
        self.index().abs_diff(other.index()) == 6
    }

    /// Symmetric 六害 membership. One branch clashes with the other's 六合 partner.
    pub const fn harms(self, other: Self) -> bool {
        (self.index() + other.index()) % 12 == 7
    }

    /// Symmetric 六破 pairs from 六壬大全. A pair can also match 六合.
    pub const fn breaks(self, other: Self) -> bool {
        let steps = if self.index().is_multiple_of(2) {
            -3
        } else {
            3
        };
        self.offset(steps).index() == other.index()
    }

    /// Directed 刑 from this branch to `target`. Compare distinct positions
    /// in a chart, including repeated values for 辰, 午, 酉 and 亥 (自刑).
    ///
    /// ```
    /// use wanxiang::{Branch::*, PunishmentRule::*};
    /// assert!(Shen.punishes(Yin, ClosedCycles));
    /// assert!(!Shen.punishes(Yin, OpenChains));
    /// assert!(!Yin.punishes(Shen, ClosedCycles));
    /// assert!(Chen.punishes(Chen, OpenChains));
    /// ```
    pub const fn punishes(self, target: Self, rule: PunishmentRule) -> bool {
        use Branch::*;
        let to = match self {
            Yin => Si,
            Si => Shen,
            Chou => Xu,
            Xu => Wei,
            Shen | Wei if matches!(rule, PunishmentRule::OpenChains) => return false,
            Shen => Yin,
            Wei => Chou,
            Zi => Mao,
            Mao => Zi,
            Chen | Wu | You | Hai => self,
        };
        to.index() == target.index()
    }

    /// Element labeling a complete 三合 in any order. Repeats cannot fill
    /// a missing place. The label makes no claim of transformation.
    pub fn three_harmony(self, b: Self, c: Self) -> Option<Element> {
        use Element::*;
        self.complete_group(b, c, |x| [Water, Metal, Fire, Wood][x.index() as usize % 4])
    }

    /// Element labeling a complete seasonal group (三会) in any order.
    ///
    /// ```
    /// use wanxiang::{Branch::*, Element};
    /// assert_eq!(Zi.seasonal_meeting(Chou, Hai), Some(Element::Water));
    /// assert_eq!(Zi.three_harmony(Chen, Shen), Some(Element::Water));
    /// assert_eq!(Zi.three_harmony(Chen, Chen), None);
    /// ```
    pub fn seasonal_meeting(self, b: Self, c: Self) -> Option<Element> {
        use Element::*;
        // Seasons start at Yin, Si, Shen and Hai.
        self.complete_group(b, c, |x| {
            [Wood, Fire, Metal, Water][x.offset(-2).index() as usize / 3]
        })
    }

    fn complete_group(self, b: Self, c: Self, group: impl Fn(Self) -> Element) -> Option<Element> {
        let element = group(self);
        (self != b && self != c && b != c && group(b) == element && group(c) == element)
            .then_some(element)
    }
}

/// Which input pillar participated in a structural match.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum PillarPosition {
    /// Solar year.
    Year,
    /// Solar month.
    Month,
    /// Day on the selected clock.
    Day,
    /// Double hour.
    Hour,
}

/// One match between distinct positions. Positions are chronological
/// except for directed punishment, which lists the source first.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Interaction {
    /// 天干五合
    StemCombination([PillarPosition; 2]),
    /// 地支六合
    BranchCombination([PillarPosition; 2]),
    /// 六冲
    Clash([PillarPosition; 2]),
    /// 六害
    Harm([PillarPosition; 2]),
    /// 六破
    Break([PillarPosition; 2]),
    /// 刑 between different branches, in source–target order.
    Punishment([PillarPosition; 2]),
    /// 自刑 between equal branches in two positions.
    SelfPunishment([PillarPosition; 2]),
    /// 三合 and the element of the group.
    ThreeHarmony([PillarPosition; 3], Element),
    /// 三会 and the element of the group.
    SeasonalMeeting([PillarPosition; 3], Element),
}

impl crate::FourPillars {
    /// Year, month, day and hour, retaining positions when labels repeat.
    pub const fn ordered(self) -> [(PillarPosition, crate::GanZhi); 4] {
        use PillarPosition::*;
        [
            (Year, self.year),
            (Month, self.month),
            (Day, self.day),
            (Hour, self.hour),
        ]
    }

    /// All structural matches. Visit pairs in chronological order, then
    /// triples beginning with each pair. Keep overlaps and both directions
    /// of a mutual punishment. Each self pair is reported just once.
    pub fn interactions(self, rule: PunishmentRule) -> Vec<Interaction> {
        use Interaction::*;
        let pillars = self.ordered();
        let mut matches = Vec::new();
        for (i, &(x, left)) in pillars.iter().enumerate() {
            let a = left.branch();
            for (j, &(y, right)) in pillars.iter().enumerate().skip(i + 1) {
                let b = right.branch();
                let pair = [x, y];
                for (matched, result) in [
                    (
                        left.stem().combines_with(right.stem()),
                        StemCombination(pair),
                    ),
                    (a.combines_with(b), BranchCombination(pair)),
                    (a.clashes_with(b), Clash(pair)),
                    (a.harms(b), Harm(pair)),
                    (a.breaks(b), Break(pair)),
                ] {
                    if matched {
                        matches.push(result);
                    }
                }
                if a.punishes(b, rule) {
                    matches.push(if a == b {
                        SelfPunishment(pair)
                    } else {
                        Punishment(pair)
                    });
                }
                if a != b && b.punishes(a, rule) {
                    matches.push(Punishment([y, x]));
                }
                for &(z, third) in &pillars[j + 1..] {
                    let c = third.branch();
                    if let Some(element) = a.three_harmony(b, c) {
                        matches.push(ThreeHarmony([x, y, z], element));
                    }
                    if let Some(element) = a.seasonal_meeting(b, c) {
                        matches.push(SeasonalMeeting([x, y, z], element));
                    }
                }
            }
        }
        matches
    }
}
