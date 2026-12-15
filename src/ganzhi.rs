//! Sexagenary cycle values and their traditional display.
use std::fmt;

/// Heavenly stem, in cycle order.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[allow(missing_docs)]
pub enum Stem {
    Jia,
    Yi,
    Bing,
    Ding,
    Wu,
    Ji,
    Geng,
    Xin,
    Ren,
    Gui,
}

/// Earthly branch, in cycle order.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[allow(missing_docs)]
pub enum Branch {
    Zi,
    Chou,
    Yin,
    Mao,
    Chen,
    Si,
    Wu,
    Wei,
    Shen,
    You,
    Xu,
    Hai,
}

impl Stem {
    /// Jia through Gui, indexed from zero.
    pub const ALL: [Self; 10] = {
        use Stem::*;
        [Jia, Yi, Bing, Ding, Wu, Ji, Geng, Xin, Ren, Gui]
    };

    /// Return None outside 0..10.
    pub fn from_index(index: i32) -> Option<Self> {
        Self::ALL.get(index as usize).copied()
    }

    /// Zero-based position in the ten stems.
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Move by a signed number of stems, wrapping at either end.
    #[must_use]
    pub const fn offset(self, steps: i32) -> Self {
        Self::ALL[(self as usize + steps.rem_euclid(10) as usize) % 10]
    }
}

impl Branch {
    /// Zi through Hai, indexed from zero.
    pub const ALL: [Self; 12] = {
        use Branch::*;
        [Zi, Chou, Yin, Mao, Chen, Si, Wu, Wei, Shen, You, Xu, Hai]
    };

    /// Return None outside 0..12.
    pub fn from_index(index: i32) -> Option<Self> {
        Self::ALL.get(index as usize).copied()
    }

    /// Zero-based position in the twelve branches.
    pub const fn index(self) -> u8 {
        self as u8
    }

    /// Move by a signed number of branches, wrapping at either end.
    #[must_use]
    pub const fn offset(self, steps: i32) -> Self {
        Self::ALL[(self as usize + steps.rem_euclid(12) as usize) % 12]
    }
}

/// A valid stem-branch pair, represented by its position in the 60-day cycle.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct GanZhi(u8);

impl GanZhi {
    /// Construct a pair only if its stem and branch have matching polarity.
    ///
    /// ```
    /// use wanxiang::{Branch, GanZhi, Stem};
    /// let first = GanZhi::new(Stem::Jia, Branch::Zi).unwrap();
    /// assert_eq!(first.offset(-1).index(), 59);
    /// assert_eq!(GanZhi::new(Stem::Jia, Branch::Chou), None);
    /// ```
    pub const fn new(stem: Stem, branch: Branch) -> Option<Self> {
        // The five occurrences of this branch advance the stem by two each time.
        let delta = (stem as i32 - branch as i32).rem_euclid(10);
        if delta % 2 != 0 {
            return None;
        }
        Some(Self(branch.index() + 12 * (delta as u8 / 2)))
    }

    /// Checked zero-based index. Use [Self::cyclic] to wrap instead.
    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            0..60 => Some(Self(index as u8)),
            _ => None,
        }
    }

    /// Wrap a signed zero-based index around the sixty pairs.
    pub const fn cyclic(index: i32) -> Self {
        Self(index.rem_euclid(60) as u8)
    }

    /// Zero-based position in the cycle, from Jia-Zi (0) to Gui-Hai (59).
    pub const fn index(self) -> u8 {
        self.0
    }

    /// Move forward or backward by any signed number of pairs.
    #[must_use]
    pub const fn offset(self, steps: i32) -> Self {
        Self::cyclic(self.0 as i32 + steps % 60)
    }

    /// Heavenly stem of this pair.
    pub const fn stem(self) -> Stem {
        Stem::ALL[self.0 as usize % 10]
    }

    /// Earthly branch of this pair.
    pub const fn branch(self) -> Branch {
        Branch::ALL[self.0 as usize % 12]
    }
}

/// A group of ten consecutive pairs, named after the first pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[allow(missing_docs)]
pub enum Xun {
    JiaZi,
    JiaXu,
    JiaShen,
    JiaWu,
    JiaChen,
    JiaYin,
}

impl GanZhi {
    /// The ten-pair group containing this pair.
    pub const fn xun(self) -> Xun {
        use Xun::*;
        [JiaZi, JiaXu, JiaShen, JiaWu, JiaChen, JiaYin][self.0 as usize / 10]
    }
}

impl Xun {
    /// The Jia pair at the beginning of this group.
    pub const fn first(self) -> GanZhi {
        GanZhi(self as u8 * 10)
    }

    /// The two branches omitted by this group, in cycle order (旬空).
    pub const fn void_branches(self) -> [Branch; 2] {
        let start = self.first().branch();
        [start.offset(10), start.offset(11)]
    }
}

impl fmt::Display for GanZhi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let stems = ['甲', '乙', '丙', '丁', '戊', '己', '庚', '辛', '壬', '癸'];
        let branches = [
            '子', '丑', '寅', '卯', '辰', '巳', '午', '未', '申', '酉', '戌', '亥',
        ];
        write!(
            f,
            "{}{}",
            stems[self.stem() as usize],
            branches[self.branch() as usize]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_pairs_are_unique_and_have_matching_parity() {
        let mut pairs = HashSet::new();
        for index in 0..60 {
            let value = GanZhi::cyclic(index);
            assert_eq!(value, GanZhi::cyclic(index - 60));
            assert_eq!(value.stem() as u8 % 2, value.branch() as u8 % 2);
            assert!(pairs.insert((value.stem(), value.branch())));
        }
    }
}
