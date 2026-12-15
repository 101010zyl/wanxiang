use super::rows;
use std::collections::HashSet;
use wanxiang::{Branch, EarthGrowth, GrowthStage::*, Stem};

#[test]
fn fixed_slots_and_growth() {
    let stages = [
        ChangSheng, MuYu, GuanDai, LinGuan, DiWang, Shuai, Bing, Si, Mu, Jue, Tai, Yang,
    ];
    let mut seen = HashSet::new();
    for [id, input, policy, data, expected, source, check] in
        rows(include_str!("../../docs/spec/relations.tsv"), 'R', 32)
    {
        assert_eq!((data, check), ("cycles", "api"), "{id}");
        let i = input.parse::<usize>().unwrap();
        assert!(seen.insert((policy, i)), "{id}");
        let values = expected.split(',').map(|v| v.parse::<usize>().unwrap());
        if policy == "slots" {
            assert_eq!(source, "table", "{id}");
            let wanted: Vec<_> = values.map(|s| Stem::ALL[s]).collect();
            let slots = Branch::ALL[i].hidden_stems();
            let members: HashSet<_> = slots.iter().collect();
            assert_eq!(members, wanted.iter().copied().collect(), "{id} membership");
            assert_eq!(slots.main(), wanted[0], "{id}");
            assert_eq!(slots.middle(), wanted.get(1).copied(), "{id}");
            assert_eq!(slots.residual(), wanted.get(2).copied(), "{id}");
            assert!(slots.iter().eq(wanted), "{id} order");
        } else {
            assert_eq!(source, "walk", "{id}");
            let earth = match policy {
                "fire" => EarthGrowth::FollowsFire,
                "water" => EarthGrowth::FollowsWater,
                _ => panic!("{id} unknown policy"),
            };
            let wanted: Vec<_> = values.map(|n| stages[n]).collect();
            assert_eq!(wanted.len(), 12, "{id}");
            for (b, stage) in Branch::ALL.into_iter().zip(wanted) {
                assert_eq!(
                    Stem::ALL[i].growth_stage(b, earth),
                    stage,
                    "{id} branch {}",
                    b.index()
                );
            }
        }
    }
    assert_eq!(seen.len(), 12 + 2 * 10);
}
