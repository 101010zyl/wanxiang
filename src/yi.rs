//! Trigrams, six-line changes and the calendar method of Mei Hua Yi Shu.
//! Line arrays always run from the bottom up. No random draws are made.
//!
//! ```
//! use wanxiang::{Branch, lunisolar::{LunarDate, MonthKind, LeapMonth}};
//! use wanxiang::yi::{Meihua, MutualRule};
//! let d = LunarDate::new(2012, 12, MonthKind::Regular, 17)?;
//! let plum = Meihua::calendar(d, Branch::Shen, LeapMonth::Repeat);
//! assert_eq!((plum.upper_sum(), plum.total(), plum.moving_line()), (34, 43, 1));
//! let cast = plum.cast();
//! assert_eq!(cast.original().name(), "革");
//! assert_eq!(cast.changed().name(), "咸");
//! assert_eq!(cast.mutual(MutualRule::InnerLines).name(), "姤");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use crate::{
    Branch, Element, GanZhi, YinYang,
    lunisolar::{LeapMonth, LunarDate},
};

/// In the numerical order of the Mei Hua calendar method.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Trigram {
    /// 乾
    Qian,
    /// 兑
    Dui,
    /// 离
    Li,
    /// 震
    Zhen,
    /// 巽
    Xun,
    /// 坎
    Kan,
    /// 艮
    Gen,
    /// 坤
    Kun,
}

impl Trigram {
    /// Qian through Kun in number order.
    pub const ALL: [Self; 8] = {
        use Trigram::*;
        [Qian, Dui, Li, Zhen, Xun, Kan, Gen, Kun]
    };

    /// One for Qian through eight for Kun.
    pub const fn number(self) -> u8 {
        self as u8 + 1
    }

    /// Corresponding element.
    pub const fn element(self) -> Element {
        use Trigram::*;
        match self {
            Qian | Dui => Element::Metal,
            Li => Element::Fire,
            Zhen | Xun => Element::Wood,
            Kan => Element::Water,
            Gen | Kun => Element::Earth,
        }
    }

    /// In this order (number − 1) has a set bit for each broken line.
    /// The bottom line has weight four, the top line weight one.
    pub fn lines(self) -> [YinYang; 3] {
        [4, 2, 1].map(|weight| {
            if self as u8 & weight == 0 {
                YinYang::Yang
            } else {
                YinYang::Yin
            }
        })
    }

    /// Read three strokes, bottom first.
    pub fn from_lines(lines: [YinYang; 3]) -> Self {
        let index = lines
            .into_iter()
            .fold(0, |n, line| 2 * n + usize::from(line == YinYang::Yin));
        Self::ALL[index]
    }
}

/// The lower and upper halves of a six-line figure.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Hexagram {
    /// Lines 1 through 3.
    pub lower: Trigram,
    /// Lines 4 through 6.
    pub upper: Trigram,
}

// Received Zhouyi order. Rows are lower trigrams, columns are upper.
// Each dimension runs from Qian through Kun.
const ORDER: [[u8; 8]; 8] = [
    [1, 43, 14, 34, 9, 5, 26, 11],
    [10, 58, 38, 54, 61, 60, 41, 19],
    [13, 49, 30, 55, 37, 63, 22, 36],
    [25, 17, 21, 51, 42, 3, 27, 24],
    [44, 28, 50, 32, 57, 48, 18, 46],
    [6, 47, 64, 40, 59, 29, 4, 7],
    [33, 31, 56, 62, 53, 39, 52, 15],
    [12, 45, 35, 16, 20, 8, 23, 2],
];

const NAMES: [&str; 64] = [
    "乾", "坤", "屯", "蒙", "需", "讼", "师", "比", "小畜", "履", "泰", "否", "同人", "大有", "谦",
    "豫", "随", "蛊", "临", "观", "噬嗑", "贲", "剥", "复", "无妄", "大畜", "颐", "大过", "坎",
    "离", "咸", "恒", "遁", "大壮", "晋", "明夷", "家人", "睽", "蹇", "解", "损", "益", "夬", "姤",
    "萃", "升", "困", "井", "革", "鼎", "震", "艮", "渐", "归妹", "丰", "旅", "巽", "兑", "涣",
    "节", "中孚", "小过", "既济", "未济",
];

impl Hexagram {
    /// One-based number in the received order.
    pub const fn number(self) -> u8 {
        ORDER[self.lower as usize][self.upper as usize]
    }

    /// Reject numbers outside 1 through 64.
    pub fn from_number(number: u8) -> Option<Self> {
        for (lower, row) in Trigram::ALL.into_iter().zip(ORDER) {
            if let Some(index) = row.iter().position(|&n| n == number) {
                return Some(Self {
                    lower,
                    upper: Trigram::ALL[index],
                });
            }
        }
        None
    }

    /// Short name in simplified Chinese.
    pub const fn name(self) -> &'static str {
        NAMES[self.number() as usize - 1]
    }

    /// Strokes from bottom to top, without movement information.
    pub fn lines(self) -> [YinYang; 6] {
        let [a, b, c] = self.lower.lines();
        let [d, e, f] = self.upper.lines();
        [a, b, c, d, e, f]
    }

    /// Assemble two trigrams from six strokes.
    pub fn from_lines([a, b, c, d, e, f]: [YinYang; 6]) -> Self {
        Self {
            lower: Trigram::from_lines([a, b, c]),
            upper: Trigram::from_lines([d, e, f]),
        }
    }

    /// Lines 2–4 below and 3–5 above.
    pub fn inner(self) -> Self {
        let [_, b, c, d, e, _] = self.lines();
        Self::from_lines([b, c, d, c, d, e])
    }
}

/// A line value before changes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Line {
    /// 六, broken and moving.
    OldYin = 6,
    /// 七, solid and still.
    YoungYang = 7,
    /// 八, broken and still.
    YoungYin = 8,
    /// 九, solid and moving.
    OldYang = 9,
}

impl Line {
    /// Parse exactly 6, 7, 8 or 9.
    pub const fn from_number(value: u8) -> Option<Self> {
        match value {
            6 => Some(Self::OldYin),
            7 => Some(Self::YoungYang),
            8 => Some(Self::YoungYin),
            9 => Some(Self::OldYang),
            _ => None,
        }
    }

    /// Traditional numeric value.
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// Only the old lines change polarity.
    pub const fn is_moving(self) -> bool {
        matches!(self, Self::OldYin | Self::OldYang)
    }

    /// Stroke in the original figure.
    pub const fn polarity(self) -> YinYang {
        match self {
            Self::OldYin | Self::YoungYin => YinYang::Yin,
            Self::OldYang | Self::YoungYang => YinYang::Yang,
        }
    }

    fn after(self) -> YinYang {
        match self {
            Self::OldYang | Self::YoungYin => YinYang::Yin,
            Self::OldYin | Self::YoungYang => YinYang::Yang,
        }
    }
}

/// How to form the mutual figure (互卦) for pure Qian and Kun.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MutualRule {
    /// Always use the original figure's inner lines.
    InnerLines,
    /// For figures 1 and 2 only, take the inner lines after changes.
    ChangePure,
}

/// One observed set of six line values. Multiple changes are simultaneous.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cast {
    /// Bottom through top, including movement information.
    pub lines: [Line; 6],
}

impl Cast {
    /// 本卦
    pub fn original(self) -> Hexagram {
        Hexagram::from_lines(self.lines.map(Line::polarity))
    }
    /// 变卦
    pub fn changed(self) -> Hexagram {
        Hexagram::from_lines(self.lines.map(Line::after))
    }
    /// 互卦 under a stated rule.
    pub fn mutual(self, rule: MutualRule) -> Hexagram {
        let original = self.original();
        if rule == MutualRule::ChangePure && original.number() <= 2 {
            self.changed().inner()
        } else {
            original.inner()
        }
    }
}

/// Calendar cast using the supplied lunar label and hour branch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Meihua {
    upper_sum: u8,
    total: u8,
}

impl Meihua {
    /// The lunar year branch and hour count from one at Zi.
    /// Count leap months explicitly and preserve the day and year.
    pub fn calendar(date: LunarDate, hour: Branch, leap: LeapMonth) -> Self {
        let year = GanZhi::cyclic(date.year() - 1984).branch().index() + 1;
        let upper_sum = year + date.counted_month(leap) + date.day();
        Self {
            upper_sum,
            total: upper_sum + hour.index() + 1,
        }
    }
    /// Sum of year, month and day counts, before taking a remainder.
    pub const fn upper_sum(self) -> u8 {
        self.upper_sum
    }
    /// Upper sum plus the hour count.
    pub const fn total(self) -> u8 {
        self.total
    }
    /// One-based moving line, with six for exact multiples of six.
    pub const fn moving_line(self) -> u8 {
        (self.total - 1) % 6 + 1
    }

    fn figure(self) -> Hexagram {
        let trigram = |n: u8| Trigram::ALL[usize::from((n - 1) % 8)];
        Hexagram {
            upper: trigram(self.upper_sum),
            lower: trigram(self.total),
        }
    }

    /// The half without the moving line (体).
    pub fn body(self) -> Trigram {
        let h = self.figure();
        if self.moving_line() <= 3 {
            h.upper
        } else {
            h.lower
        }
    }

    /// The half containing the moving line (用).
    pub fn application(self) -> Trigram {
        let h = self.figure();
        if self.moving_line() <= 3 {
            h.lower
        } else {
            h.upper
        }
    }

    /// Convert the single change to the same six values as a manual cast.
    pub fn cast(self) -> Cast {
        use Line::*;
        let mut lines = self.figure().lines().map(|line| match line {
            YinYang::Yin => YoungYin,
            YinYang::Yang => YoungYang,
        });
        let i = usize::from(self.moving_line() - 1);
        lines[i] = match lines[i].polarity() {
            YinYang::Yin => OldYin,
            YinYang::Yang => OldYang,
        };
        Cast { lines }
    }
}
