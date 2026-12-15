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

/// A valid stem-branch pair, represented by its position in the 60-day cycle.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct GanZhi(u8);

impl GanZhi {
    pub(crate) fn cyclic(index: i32) -> Self {
        Self(index.rem_euclid(60) as u8)
    }

    /// Zero-based position in the cycle, from Jia-Zi (0) to Gui-Hai (59).
    pub const fn index(self) -> u8 {
        self.0
    }

    /// Heavenly stem of this pair.
    pub const fn stem(self) -> Stem {
        use Stem::*;
        [Jia, Yi, Bing, Ding, Wu, Ji, Geng, Xin, Ren, Gui][self.0 as usize % 10]
    }

    /// Earthly branch of this pair.
    pub const fn branch(self) -> Branch {
        use Branch::*;
        [Zi, Chou, Yin, Mao, Chen, Si, Wu, Wei, Shen, You, Xu, Hai][self.0 as usize % 12]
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
