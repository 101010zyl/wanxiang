//! Structured annotations for an explicitly requested chart.
use super::{Code, element};
use serde::Deserialize;
use serde_json::{Value, json};
use wanxiang::{
    EarthGrowth, FourPillars, GrowthStage, Interaction, NaYin, PillarPosition, PunishmentRule,
    Stem, TenGod, YinYang,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Options {
    earth_growth: String,
    punishment: String,
}

fn polarity(y: YinYang) -> &'static str {
    match y {
        YinYang::Yang => "yang",
        YinYang::Yin => "yin",
    }
}

fn slot(p: PillarPosition) -> &'static str {
    match p {
        PillarPosition::Year => "year",
        PillarPosition::Month => "month",
        PillarPosition::Day => "day",
        PillarPosition::Hour => "hour",
    }
}

fn stem(stem: Stem, day: Stem) -> Value {
    let god = match day.ten_god(stem) {
        TenGod::BiJian => "bi_jian",
        TenGod::JieCai => "jie_cai",
        TenGod::ShiShen => "shi_shen",
        TenGod::ShangGuan => "shang_guan",
        TenGod::PianCai => "pian_cai",
        TenGod::ZhengCai => "zheng_cai",
        TenGod::QiSha => "qi_sha",
        TenGod::ZhengGuan => "zheng_guan",
        TenGod::PianYin => "pian_yin",
        TenGod::ZhengYin => "zheng_yin",
    };
    json!({"index":stem.index(), "polarity":polarity(stem.yin_yang()),
           "element":element(stem.element()), "ten_god":god})
}

fn stage(value: GrowthStage) -> &'static str {
    use GrowthStage::*;
    match value {
        ChangSheng => "chang_sheng",
        MuYu => "mu_yu",
        GuanDai => "guan_dai",
        LinGuan => "lin_guan",
        DiWang => "di_wang",
        Shuai => "shuai",
        Bing => "bing",
        Si => "si",
        Mu => "mu",
        Jue => "jue",
        Tai => "tai",
        Yang => "yang",
    }
}

fn sound(name: NaYin) -> &'static str {
    use NaYin::*;
    match name {
        HaiZhongJin => "海中金",
        LuZhongHuo => "炉中火",
        DaLinMu => "大林木",
        LuPangTu => "路旁土",
        JianFengJin => "剑锋金",
        ShanTouHuo => "山头火",
        JianXiaShui => "涧下水",
        ChengTouTu => "城头土",
        BaiLaJin => "白蜡金",
        YangLiuMu => "杨柳木",
        QuanZhongShui => "泉中水",
        WuShangTu => "屋上土",
        PiLiHuo => "霹雳火",
        SongBaiMu => "松柏木",
        ChangLiuShui => "长流水",
        ShaZhongJin => "沙中金",
        ShanXiaHuo => "山下火",
        PingDiMu => "平地木",
        BiShangTu => "壁上土",
        JinBoJin => "金箔金",
        FuDengHuo => "覆灯火",
        TianHeShui => "天河水",
        DaYiTu => "大驿土",
        ChaiChuanJin => "钗钏金",
        SangZheMu => "桑柘木",
        DaXiShui => "大溪水",
        ShaZhongTu => "沙中土",
        TianShangHuo => "天上火",
        ShiLiuMu => "石榴木",
        DaHaiShui => "大海水",
    }
}

fn pattern(m: Interaction) -> Value {
    use Interaction::*;
    let (kind, pair) = match m {
        StemCombination(p) => ("stem_combination", p),
        BranchCombination(p) => ("branch_combination", p),
        Clash(p) => ("clash", p),
        Harm(p) => ("harm", p),
        Break(p) => ("break", p),
        Punishment(p) => ("punishment", p),
        SelfPunishment(p) => ("self_punishment", p),
        ThreeHarmony(p, e) => {
            return json!({"kind":"three_harmony", "positions":p.map(slot),"element":element(e)});
        }
        SeasonalMeeting(p, e) => {
            return json!({"kind":"seasonal_meeting", "positions":p.map(slot),"element":element(e)});
        }
    };
    json!({"kind":kind,"positions":pair.map(slot)})
}

pub(super) fn describe(chart: FourPillars, options: Options) -> Result<Value, Code> {
    let earth = match options.earth_growth.as_str() {
        "fire" => EarthGrowth::FollowsFire,
        "water" => EarthGrowth::FollowsWater,
        _ => return Err("invalid_request"),
    };
    let rule = match options.punishment.as_str() {
        "closed_cycles" => PunishmentRule::ClosedCycles,
        "open_chains" => PunishmentRule::OpenChains,
        _ => return Err("invalid_request"),
    };
    let day = chart.day.stem();
    let pillars = chart.ordered().map(|(position, g)| {
        let (s,b) = (g.stem(),g.branch());
        let hidden: Vec<_> = b.hidden_stems().iter().map(|h|stem(h,day)).collect();
        let n = g.na_yin();
        let x = g.xun();
        json!({
            "position":slot(position), "index":g.index(),
            "stem":stem(s,day),
            "branch":{"index":b.index(),"element":element(b.element()),"polarity":polarity(b.yin_yang())},
            "hidden_stems":hidden,
            "na_yin":{"name":sound(n),"element":element(n.element())},
            "xun":{"first":x.first().index(),"void_branches":x.void_branches().map(|b|b.index())},
            "growth":{"day":stage(day.growth_stage(b,earth)), "seated":stage(s.growth_stage(b,earth))}
        })
    });
    let matches: Vec<_> = chart.interactions(rule).into_iter().map(pattern).collect();
    Ok(json!({"pillars":pillars,"interactions":matches}))
}
