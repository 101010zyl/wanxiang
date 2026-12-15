//! Fixed correspondences and directed stem relationships.
use crate::{Branch, Stem};

/// Cycle polarity, alternating from Yang at index zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[allow(missing_docs)]
pub enum YinYang {
    Yang,
    Yin,
}

impl YinYang {
    const fn at(index: u8) -> Self {
        if index.is_multiple_of(2) {
            Self::Yang
        } else {
            Self::Yin
        }
    }
}

/// The five phases in generating order.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[allow(missing_docs)]
pub enum Element {
    Wood,
    Fire,
    Earth,
    Metal,
    Water,
}

/// Direction is from the reference element to the target.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[allow(missing_docs)]
pub enum ElementRelation {
    Same,
    Generates,
    Controls,
    ControlledBy,
    GeneratedBy,
}

impl Element {
    /// Classify the target. For example Wood generates Fire and controls Earth.
    pub const fn relation_to(self, target: Self) -> ElementRelation {
        use ElementRelation::*;
        // Generation advances one place, control advances two.
        [Same, Generates, Controls, ControlledBy, GeneratedBy]
            [(target as usize + 5 - self as usize) % 5]
    }
}

/// Ten stem relationships (十神). The day stem is a common reference.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum TenGod {
    /// 比肩
    BiJian,
    /// 劫财
    JieCai,
    /// 食神
    ShiShen,
    /// 伤官
    ShangGuan,
    /// 偏财
    PianCai,
    /// 正财
    ZhengCai,
    /// 七杀, also called 偏官
    QiSha,
    /// 正官
    ZhengGuan,
    /// 偏印
    PianYin,
    /// 正印
    ZhengYin,
}

/// Where Wu and Ji begin their twelve stages. Specify this at each lookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum EarthGrowth {
    /// Wu begins at Yin and Ji at You, as for Bing and Ding.
    FollowsFire,
    /// Wu begins at Shen and Ji at Mao. A disputed alternative.
    FollowsWater,
}

/// The twelve growth stages of a **stem** in traversal order.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum GrowthStage {
    /// 长生
    ChangSheng,
    /// 沐浴
    MuYu,
    /// 冠带
    GuanDai,
    /// 临官
    LinGuan,
    /// 帝旺
    DiWang,
    /// 衰
    Shuai,
    /// 病
    Bing,
    /// 死
    Si,
    /// 墓
    Mu,
    /// 绝
    Jue,
    /// 胎
    Tai,
    /// 养
    Yang,
}

impl Stem {
    /// Polarity of the stem.
    pub const fn yin_yang(self) -> YinYang {
        YinYang::at(self.index())
    }

    /// Element shared by each consecutive Yang and Yin pair.
    pub const fn element(self) -> Element {
        use Element::*;
        [Wood, Fire, Earth, Metal, Water][self as usize / 2]
    }

    /// Relationship of `target` to this reference stem.
    /// A stem compared with itself yields [TenGod::BiJian], even for the day pillar.
    ///
    /// ```
    /// use wanxiang::{Stem, TenGod};
    /// assert_eq!(Stem::Jia.ten_god(Stem::Bing), TenGod::ShiShen);
    /// assert_eq!(Stem::Bing.ten_god(Stem::Jia), TenGod::PianYin);
    /// ```
    pub fn ten_god(self, target: Stem) -> TenGod {
        use ElementRelation::*;
        use TenGod::*;
        let (same, opposite) = match self.element().relation_to(target.element()) {
            Same => (BiJian, JieCai),
            Generates => (ShiShen, ShangGuan),
            Controls => (PianCai, ZhengCai),
            ControlledBy => (QiSha, ZhengGuan),
            GeneratedBy => (PianYin, ZhengYin),
        };
        if self.yin_yang() == target.yin_yang() {
            same
        } else {
            opposite
        }
    }

    /// Look up this stem at any branch. Use the day stem for a chart-wide
    /// comparison, or the pillar's own stem for its seated stage (自坐).
    pub const fn growth_stage(self, branch: Branch, earth: EarthGrowth) -> GrowthStage {
        use Branch::*;
        use GrowthStage::*;
        let start = match (self, earth) {
            (Stem::Jia, _) => Hai,
            (Stem::Yi, _) => Wu,
            (Stem::Bing, _) | (Stem::Wu, EarthGrowth::FollowsFire) => Yin,
            (Stem::Ding, _) | (Stem::Ji, EarthGrowth::FollowsFire) => You,
            (Stem::Geng, _) => Branch::Si,
            (Stem::Xin, _) => Zi,
            (Stem::Ren, _) | (Stem::Wu, EarthGrowth::FollowsWater) => Shen,
            (Stem::Gui, _) | (Stem::Ji, EarthGrowth::FollowsWater) => Mao,
        };
        let distance = branch as i32 - start as i32;
        let steps = match self.yin_yang() {
            YinYang::Yang => distance,
            YinYang::Yin => -distance,
        };
        [
            ChangSheng,
            MuYu,
            GuanDai,
            LinGuan,
            DiWang,
            Shuai,
            Bing,
            GrowthStage::Si,
            Mu,
            Jue,
            Tai,
            Yang,
        ][steps.rem_euclid(12) as usize]
    }
}

/// A nonempty, ranked list of fixed hidden stems. No weights or seasonal timing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct HiddenStems(&'static [Stem]);

impl HiddenStems {
    /// The primary stem (本气).
    pub const fn main(self) -> Stem {
        self.0[0]
    }

    /// The second stem (中气), when present.
    pub fn middle(self) -> Option<Stem> {
        self.0.get(1).copied()
    }

    /// The third stem (余气), when present.
    pub fn residual(self) -> Option<Stem> {
        self.0.get(2).copied()
    }

    /// Visit the stems from primary to residual without allocating.
    pub fn iter(self) -> impl ExactSizeIterator<Item = Stem> {
        self.0.iter().copied()
    }
}

impl Branch {
    /// Polarity of the branch itself, independent of the hidden stems.
    pub const fn yin_yang(self) -> YinYang {
        YinYang::at(self.index())
    }

    /// Basic element of the branch.
    pub const fn element(self) -> Element {
        use Branch::*;
        match self {
            Yin | Mao => Element::Wood,
            Si | Wu => Element::Fire,
            Chen | Xu | Chou | Wei => Element::Earth,
            Shen | You => Element::Metal,
            Hai | Zi => Element::Water,
        }
    }

    /// Fixed hidden stems in primary, middle and residual order.
    pub const fn hidden_stems(self) -> HiddenStems {
        use Stem::*;
        HiddenStems(match self {
            Self::Zi => &[Gui],
            Self::Chou => &[Ji, Gui, Xin],
            Self::Yin => &[Jia, Bing, Wu],
            Self::Mao => &[Yi],
            Self::Chen => &[Wu, Yi, Gui],
            Self::Si => &[Bing, Geng, Wu],
            Self::Wu => &[Ding, Ji],
            Self::Wei => &[Ji, Ding, Yi],
            Self::Shen => &[Geng, Ren, Wu],
            Self::You => &[Xin],
            Self::Xu => &[Wu, Xin, Ding],
            Self::Hai => &[Ren, Jia],
        })
    }
}
