//! Zi Wei Dou Shu natal palaces and star positions.
//!
//! Supply a resolved lunar date and hour branch. This module does not choose
//! a time zone, clock or day rollover. The year is the lunar year on that
//! date, even before the next Lichun.
//!
//! ```
//! use wanxiang::{Branch, lunisolar::{LunarDate, MonthKind}};
//! use wanxiang::ziwei::{Chart, LeapMonth, Palace, Star};
//!
//! let date = LunarDate::new(1984, 1, MonthKind::Regular, 1)?;
//! let chart = Chart::new(date, Branch::Zi, LeapMonth::Following);
//! assert_eq!(chart.palace(Palace::Life).to_string(), "丙寅");
//! assert_eq!(chart.bureau().number(), 6);
//! assert_eq!(chart.position(Star::ZiWei), Branch::You);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use crate::{Branch, Element, GanZhi, Stem, lunisolar::LunarDate};

/// Which month to count from Yin for a leap date. Keep the birth day
/// and lunar year for both rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeapMonth {
    /// Count the repeated month by its own number.
    Repeat,
    /// Count the repeated month as the following month.
    Following,
}

/// The twelve natal palaces in order backward from the life palace.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Palace {
    /// 命
    Life,
    /// 兄弟
    Siblings,
    /// 夫妻
    Spouse,
    /// 子女
    Children,
    /// 财帛
    Wealth,
    /// 疾厄
    Health,
    /// 迁移
    Travel,
    /// 交友 (奴仆)
    Friends,
    /// 官禄
    Career,
    /// 田宅
    Property,
    /// 福德
    Fortune,
    /// 父母
    Parents,
}

impl Palace {
    /// All twelve, beginning at the life palace.
    pub const ALL: [Self; 12] = {
        use Palace::*;
        [
            Life, Siblings, Spouse, Children, Wealth, Health, Travel, Friends, Career, Property,
            Fortune, Parents,
        ]
    };
}

/// The first two groups are the fourteen major stars. The final four
/// are the hour and month pairs. A position is a branch, not a sky coordinate.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum Star {
    /// 紫微
    ZiWei,
    /// 天机
    TianJi,
    /// 太阳
    TaiYang,
    /// 武曲
    WuQu,
    /// 天同
    TianTong,
    /// 廉贞
    LianZhen,
    /// 天府
    TianFu,
    /// 太阴
    TaiYin,
    /// 贪狼
    TanLang,
    /// 巨门
    JuMen,
    /// 天相
    TianXiang,
    /// 天梁
    TianLiang,
    /// 七杀
    QiSha,
    /// 破军
    PoJun,
    /// 文昌
    WenChang,
    /// 文曲
    WenQu,
    /// 左辅
    ZuoFu,
    /// 右弼
    YouBi,
}

impl Star {
    /// All eighteen base stars in group order. See [Chart::auxiliary] for ten more.
    pub const ALL: [Self; 18] = {
        use Star::*;
        [
            ZiWei, TianJi, TaiYang, WuQu, TianTong, LianZhen, TianFu, TaiYin, TanLang, JuMen,
            TianXiang, TianLiang, QiSha, PoJun, WenChang, WenQu, ZuoFu, YouBi,
        ]
    };
}

/// Five-element bureau (五行局) from the Na Yin of the life palace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bureau(Element);

impl Bureau {
    /// The element of this bureau.
    pub const fn element(self) -> Element {
        self.0
    }

    /// Divisor used to place Zi Wei on the lunar birth day.
    pub const fn number(self) -> u8 {
        match self.0 {
            Element::Water => 2,
            Element::Wood => 3,
            Element::Metal => 4,
            Element::Earth => 5,
            Element::Fire => 6,
        }
    }

    fn zi_wei(self, day: u8) -> Branch {
        let n = self.number();
        let count = day.div_ceil(n);
        let extra = i32::from(count * n - day);
        let shift = if extra % 2 == 0 { extra } else { -extra };
        Branch::Yin.offset(i32::from(count) - 1 + shift)
    }
}

/// A chart for a chosen lunar date, hour and leap-month convention.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Chart {
    year: GanZhi,
    month_steps: u8,
    hour_steps: u8,
    day: u8,
}

impl Chart {
    /// Build the chart without applying any further clock correction.
    pub fn new(date: LunarDate, hour: Branch, leap: LeapMonth) -> Self {
        let advance = date.is_leap() && leap == LeapMonth::Following;
        Self {
            year: GanZhi::cyclic(date.year() - 1984),
            month_steps: date.month() - 1 + u8::from(advance),
            hour_steps: hour.index(),
            day: date.day(),
        }
    }

    // The twelve stem assignments always start at Yin. Wrap the branch
    // first, since stepping twelve pairs does not restore the original stem.
    fn at_steps(self, steps: i32) -> GanZhi {
        // Each year moves the first pair twelve places forward from Bing-Yin.
        let yin = GanZhi::cyclic(2 + 12 * i32::from(self.year.index()));
        yin.offset(steps.rem_euclid(12))
    }

    /// The cycle pair of the supplied lunar year. This can differ from
    /// the solar year pillar between Lunar New Year and Lichun.
    pub const fn lunar_year(self) -> GanZhi {
        self.year
    }

    /// The four birth-year stars. Look up each branch with [Self::position].
    pub const fn transformations(self, table: TransformationTable) -> Transformations {
        table.for_stem(self.year.stem())
    }

    /// Return the stem and branch of a natal palace.
    pub fn palace(self, palace: Palace) -> GanZhi {
        self.at_steps(i32::from(self.month_steps) - i32::from(self.hour_steps) - palace as i32)
    }

    /// Body palace (身宫), which shares a position with a natal palace.
    pub fn body(self) -> GanZhi {
        self.at_steps(i32::from(self.month_steps) + i32::from(self.hour_steps))
    }

    /// The life palace determines the bureau even when the body palace differs.
    pub fn bureau(self) -> Bureau {
        Bureau(self.palace(Palace::Life).na_yin().element())
    }

    /// Branch occupied by a star. Several stars may occupy the same branch.
    pub fn position(self, star: Star) -> Branch {
        use Star::*;
        let zi = self.bureau().zi_wei(self.day);
        let fu = Branch::Yin.offset(2 - i32::from(zi.index()));
        match star {
            ZiWei => zi,
            TianJi => zi.offset(-1),
            TaiYang => zi.offset(-3),
            WuQu => zi.offset(-4),
            TianTong => zi.offset(-5),
            LianZhen => zi.offset(-8),
            TianFu => fu,
            TaiYin => fu.offset(1),
            TanLang => fu.offset(2),
            JuMen => fu.offset(3),
            TianXiang => fu.offset(4),
            TianLiang => fu.offset(5),
            QiSha => fu.offset(6),
            PoJun => fu.offset(10),
            WenChang => Branch::Xu.offset(-i32::from(self.hour_steps)),
            WenQu => Branch::Chen.offset(i32::from(self.hour_steps)),
            ZuoFu => Branch::Chen.offset(i32::from(self.month_steps)),
            YouBi => Branch::Xu.offset(-i32::from(self.month_steps)),
        }
    }
}

/// One complete source for the four transformations (四化).
/// The source names identify specific readings, not entire schools.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum TransformationTable {
    /// 紫微斗數全書, volume 2, Wikisource revision 1963110.
    QuanShu,
    /// 葉漢良, 斗數卷五, 星象本紀, part 9.
    DouShuJuan,
    /// 云中清, 斗数中的四化 (2023).
    YunZhongQing,
}

/// Stars assigned to the four named roles. Preserve star identities
/// even when two sources place different stars in the same branch.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Transformations {
    /// 化禄
    pub lu: Star,
    /// 化权
    pub quan: Star,
    /// 化科
    pub ke: Star,
    /// 化忌
    pub ji: Star,
}

impl TransformationTable {
    /// Read a row in Lu, Quan, Ke, Ji order using a specified stem.
    pub const fn for_stem(self, stem: Stem) -> Transformations {
        use Star::*;
        use TransformationTable::*;
        // The three sources differ in Ke for Wu, Geng and Ren only.
        let [lu, quan, ke, ji] = match (stem, self) {
            (Stem::Jia, _) => [LianZhen, PoJun, WuQu, TaiYang],
            (Stem::Yi, _) => [TianJi, TianLiang, ZiWei, TaiYin],
            (Stem::Bing, _) => [TianTong, TianJi, WenChang, LianZhen],
            (Stem::Ding, _) => [TaiYin, TianTong, TianJi, JuMen],
            (Stem::Wu, DouShuJuan) => [TanLang, TaiYin, TaiYang, TianJi],
            (Stem::Wu, QuanShu | YunZhongQing) => [TanLang, TaiYin, YouBi, TianJi],
            (Stem::Ji, _) => [WuQu, TanLang, TianLiang, WenQu],
            (Stem::Geng, DouShuJuan) => [TaiYang, WuQu, TianFu, TianTong],
            (Stem::Geng, QuanShu | YunZhongQing) => [TaiYang, WuQu, TaiYin, TianTong],
            (Stem::Xin, _) => [JuMen, TaiYang, WenQu, WenChang],
            (Stem::Ren, YunZhongQing) => [TianLiang, ZiWei, ZuoFu, WuQu],
            (Stem::Ren, QuanShu | DouShuJuan) => [TianLiang, ZiWei, TianFu, WuQu],
            (Stem::Gui, _) => [PoJun, JuMen, TaiYin, TanLang],
        };
        Transformations { lu, quan, ke, ji }
    }
}

/// Which branch supplies the three-branch group for Tian Ma (天马).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HorseRule {
    /// 年马 uses the lunar year branch.
    BirthYear,
    /// 月马 counts from Yin with the chart's leap-month rule.
    CountedMonth,
}

/// Ten further placements. The hour pair Di Kong and Di Jie starts at Hai.
/// Fire and Bell both advance from their start at the Zi hour.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Auxiliary {
    /// 禄存
    pub lu_cun: Branch,
    /// 擎羊
    pub qing_yang: Branch,
    /// 陀罗
    pub tuo_luo: Branch,
    /// 天魁
    pub tian_kui: Branch,
    /// 天钺
    pub tian_yue: Branch,
    /// 地空, counted backward from Hai by the hour.
    pub di_kong: Branch,
    /// 地劫
    pub di_jie: Branch,
    /// 火星
    pub huo_xing: Branch,
    /// 铃星
    pub ling_xing: Branch,
    /// 天马
    pub tian_ma: Branch,
}

// Fire and Bell at Zi hour, then Horse, in the four 三合 groups.
fn group_starts(branch: Branch) -> (Branch, Branch, Branch) {
    use Branch::*;
    match branch {
        Yin | Wu | Xu => (Chou, Mao, Shen),
        Shen | Zi | Chen => (Yin, Xu, Yin),
        Si | You | Chou => (Mao, Xu, Hai),
        Hai | Mao | Wei => (You, Xu, Si),
    }
}

impl Chart {
    /// Place ten additional stars. Only Tian Ma uses the horse rule.
    /// Changing that choice preserves the eighteen [Star] positions.
    ///
    /// ```
    /// use wanxiang::{Branch, lunisolar::LunarDate, ziwei::{Chart, HorseRule, LeapMonth}};
    /// let date = LunarDate::from_gregorian("2012-05-21".parse()?)?;
    /// let c = Chart::new(date, Branch::Zi, LeapMonth::Repeat);
    /// assert_eq!(c.auxiliary(HorseRule::BirthYear).tian_ma, Branch::Yin);
    /// assert_eq!(c.auxiliary(HorseRule::CountedMonth).tian_ma, Branch::Hai);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn auxiliary(self, horse: HorseRule) -> Auxiliary {
        use Branch::*;
        let (lu_cun, tian_kui, tian_yue) = match self.year.stem() {
            Stem::Jia => (Yin, Chou, Wei),
            Stem::Yi => (Mao, Zi, Shen),
            Stem::Bing => (Si, Hai, You),
            Stem::Ding => (Wu, Hai, You),
            Stem::Wu => (Si, Chou, Wei),
            Stem::Ji => (Wu, Zi, Shen),
            Stem::Geng => (Shen, Chou, Wei),
            Stem::Xin => (You, Wu, Yin),
            Stem::Ren => (Hai, Mao, Si),
            Stem::Gui => (Zi, Mao, Si),
        };
        let hour = i32::from(self.hour_steps);
        let (fire, bell, annual) = group_starts(self.year.branch());
        let tian_ma = match horse {
            HorseRule::BirthYear => annual,
            HorseRule::CountedMonth => group_starts(Yin.offset(i32::from(self.month_steps))).2,
        };
        Auxiliary {
            lu_cun,
            qing_yang: lu_cun.offset(1),
            tuo_luo: lu_cun.offset(-1),
            tian_kui,
            tian_yue,
            di_kong: Hai.offset(-hour),
            di_jie: Hai.offset(hour),
            huo_xing: fire.offset(hour),
            ling_xing: bell.offset(hour),
            tian_ma,
        }
    }
}
