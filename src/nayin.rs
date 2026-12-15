//! Thirty traditional sound names, each assigned to two successive pairs.
use crate::{Element, GanZhi};

/// NaYin names in sexagenary order. See the rule notes for spelling variants.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum NaYin {
    /// 海中金
    HaiZhongJin,
    /// 炉中火
    LuZhongHuo,
    /// 大林木
    DaLinMu,
    /// 路旁土
    LuPangTu,
    /// 剑锋金
    JianFengJin,
    /// 山头火
    ShanTouHuo,
    /// 涧下水
    JianXiaShui,
    /// 城头土
    ChengTouTu,
    /// 白蜡金
    BaiLaJin,
    /// 杨柳木
    YangLiuMu,
    /// 泉中水
    QuanZhongShui,
    /// 屋上土
    WuShangTu,
    /// 霹雳火
    PiLiHuo,
    /// 松柏木
    SongBaiMu,
    /// 长流水
    ChangLiuShui,
    /// 沙中金
    ShaZhongJin,
    /// 山下火
    ShanXiaHuo,
    /// 平地木
    PingDiMu,
    /// 壁上土
    BiShangTu,
    /// 金箔金
    JinBoJin,
    /// 覆灯火
    FuDengHuo,
    /// 天河水
    TianHeShui,
    /// 大驿土
    DaYiTu,
    /// 钗钏金
    ChaiChuanJin,
    /// 桑柘木
    SangZheMu,
    /// 大溪水
    DaXiShui,
    /// 沙中土
    ShaZhongTu,
    /// 天上火
    TianShangHuo,
    /// 石榴木
    ShiLiuMu,
    /// 大海水
    DaHaiShui,
}

impl GanZhi {
    /// Fixed NaYin name for this pair. Adjacent pairs share a name starting at Jia-Zi.
    pub const fn na_yin(self) -> NaYin {
        use NaYin::*;
        const NAMES: [NaYin; 30] = [
            HaiZhongJin,
            LuZhongHuo,
            DaLinMu,
            LuPangTu,
            JianFengJin,
            ShanTouHuo,
            JianXiaShui,
            ChengTouTu,
            BaiLaJin,
            YangLiuMu,
            QuanZhongShui,
            WuShangTu,
            PiLiHuo,
            SongBaiMu,
            ChangLiuShui,
            ShaZhongJin,
            ShanXiaHuo,
            PingDiMu,
            BiShangTu,
            JinBoJin,
            FuDengHuo,
            TianHeShui,
            DaYiTu,
            ChaiChuanJin,
            SangZheMu,
            DaXiShui,
            ShaZhongTu,
            TianShangHuo,
            ShiLiuMu,
            DaHaiShui,
        ];
        NAMES[self.index() as usize / 2]
    }
}

impl NaYin {
    /// Element of the sound name, independent of the stem and branch elements.
    pub const fn element(self) -> Element {
        use NaYin::*;
        match self {
            DaLinMu | YangLiuMu | SongBaiMu | PingDiMu | SangZheMu | ShiLiuMu => Element::Wood,
            LuZhongHuo | ShanTouHuo | PiLiHuo | ShanXiaHuo | FuDengHuo | TianShangHuo => {
                Element::Fire
            }
            LuPangTu | ChengTouTu | WuShangTu | BiShangTu | DaYiTu | ShaZhongTu => Element::Earth,
            HaiZhongJin | JianFengJin | BaiLaJin | ShaZhongJin | JinBoJin | ChaiChuanJin => {
                Element::Metal
            }
            JianXiaShui | QuanZhongShui | ChangLiuShui | TianHeShui | DaXiShui | DaHaiShui => {
                Element::Water
            }
        }
    }
}
