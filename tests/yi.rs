//! Six-line changes and calendar examples from Mei Hua Yi Shu.
use wanxiang::{
    Branch, Element,
    YinYang::{Yang, Yin},
    lunisolar::{LeapMonth, LunarDate, MonthKind},
    yi::{Cast, Hexagram, Line, Meihua, MutualRule, Trigram},
};

#[test]
fn line_and_hexagram_numbers_accept_exactly_their_ranges() {
    for n in 0..=u8::MAX {
        assert_eq!(
            Line::from_number(n).map(Line::number),
            (6..=9).contains(&n).then_some(n)
        );
        assert_eq!(
            Hexagram::from_number(n).map(Hexagram::number),
            (1..=64).contains(&n).then_some(n)
        );
    }
}

#[test]
fn every_original_and_changed_pair_defines_one_cast() {
    // 周易啟蒙翼傳, 卦分爻位之陰陽. Each pair of strokes specifies one of four values.
    for n in 1..=64 {
        let original = Hexagram::from_number(n).unwrap();
        let before = original.lines();
        for m in 1..=64 {
            let changed = Hexagram::from_number(m).unwrap();
            let after = changed.lines();
            let lines = std::array::from_fn(|i| {
                let value = match (before[i], after[i]) {
                    (Yin, Yang) => 6,
                    (Yang, Yang) => 7,
                    (Yin, Yin) => 8,
                    (Yang, Yin) => 9,
                };
                let line = Line::from_number(value).unwrap();
                assert_eq!(line.is_moving(), before[i] != after[i]);
                line
            });
            let cast = Cast { lines };
            assert_eq!(cast.original(), original);
            assert_eq!(cast.changed(), changed);

            // 梅花易數, 互卦起例. Only pure 乾 and 坤 can use the changed figure.
            assert_eq!(cast.mutual(MutualRule::InnerLines), original.inner());
            let source = if n == 1 || n == 2 { after } else { before };
            let mutual = cast.mutual(MutualRule::ChangePure);
            assert_eq!(mutual.lower.lines(), source[1..4]);
            assert_eq!(mutual.upper.lines(), source[2..5]);
        }
    }
}

#[test]
fn plum_blossom_example() {
    // 梅花易數, 觀梅占. The example specifies a 辰 year, represented here by 2012.
    let date = LunarDate::new(2012, 12, MonthKind::Regular, 17).unwrap();
    let plum = Meihua::calendar(date, Branch::Shen, LeapMonth::Repeat);
    assert_eq!(plum.upper_sum(), 34);
    assert_eq!(plum.total(), 43);
    assert_eq!(plum.moving_line(), 1);
    assert_eq!(plum.body(), Trigram::Dui);
    assert_eq!(plum.application(), Trigram::Li);
    assert_eq!(plum.body().element(), Element::Metal);
    assert_eq!(plum.application().element(), Element::Fire);
    let cast = plum.cast();
    assert_eq!(cast.lines.map(Line::number), [9, 8, 7, 7, 7, 8]);
    assert_eq!(cast.original().name(), "革");
    assert_eq!(cast.changed().name(), "咸");
    let inner = cast.mutual(MutualRule::InnerLines);
    assert_eq!((inner.upper, inner.lower), (Trigram::Qian, Trigram::Xun));
}

#[test]
fn leap_four_crosses_both_remainder_boundaries() {
    // 辰 5 + month 4 or 5 + day 6, then 申 9. A total of 24 gives 坤 and line six.
    let date = LunarDate::new(2012, 4, MonthKind::Leap, 6).unwrap();
    let repeat = Meihua::calendar(date, Branch::Shen, LeapMonth::Repeat);
    let following = Meihua::calendar(date, Branch::Shen, LeapMonth::Following);
    assert_eq!(repeat.upper_sum(), 15);
    assert_eq!(repeat.total(), 24);
    assert_eq!(repeat.moving_line(), 6);
    assert_eq!(repeat.body(), Trigram::Kun);
    assert_eq!(repeat.application(), Trigram::Gen);
    assert_eq!(repeat.cast().changed().name(), "坤");
    assert_eq!(following.upper_sum(), 16);
    assert_eq!(following.total(), 25);
    assert_eq!(following.moving_line(), 1);
    assert_eq!(following.body(), Trigram::Kun);
    assert_eq!(following.application(), Trigram::Qian);
    assert_eq!(following.cast().changed().name(), "升");
}

#[test]
fn moving_across_the_middle_exchanges_the_role_of_the_upper_trigram() {
    // 子 year + month 1 + day 1 gives 离. Totals 9 and 4 put the moving
    // line on opposite sides of the boundary between the two trigrams.
    let date = LunarDate::new(1984, 1, MonthKind::Regular, 1).unwrap();
    for (hour, line, body, application) in [
        (Branch::Si, 3, Trigram::Li, Trigram::Qian),
        (Branch::Zi, 4, Trigram::Zhen, Trigram::Li),
    ] {
        let m = Meihua::calendar(date, hour, LeapMonth::Repeat);
        assert_eq!(
            (m.moving_line(), m.body(), m.application()),
            (line, body, application)
        );
    }
}
