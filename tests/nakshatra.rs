//! Equal sidereal divisions and the 200 arcminute quarter in docs/nakshatra.md.
#![cfg(feature = "astro")]
use wanxiang::astro::Nakshatra;

#[test]
fn all_quarters_include_only_their_lower_edge() {
    for number in 1..=27 {
        for pada in 1..=4 {
            let minutes = 800 * (i32::from(number) - 1) + 200 * (i32::from(pada) - 1);
            let start = f64::from(minutes) / 60.0;
            let end = f64::from(minutes + 200) / 60.0;
            for degrees in [start, start.next_up(), end.next_down()] {
                let n = Nakshatra::from_sidereal(degrees).unwrap();
                // First ninth of each sign per BPHS 6.12. Advance one sign per part.
                let first = [1, 10, 7, 4, 1, 10, 7, 4, 1, 10, 7, 4];
                let sign = minutes / 1800;
                let part = (minutes % 1800) / 200;
                assert_eq!(i32::from(n.rashi()), sign + 1);
                assert_eq!(
                    i32::from(n.navamsha()),
                    (first[sign as usize] + part - 1) % 12 + 1
                );
                assert_eq!(Nakshatra::from_quarter((number - 1) * 4 + pada), Some(n));
                assert_eq!((n.number(), n.pada()), (number, pada), "{degrees}°");
            }
        }
    }
}

#[test]
fn checked_input_never_wraps() {
    for q in [0, 109, u8::MAX] {
        assert_eq!(Nakshatra::from_quarter(q), None);
    }
    assert_eq!(
        Nakshatra::from_sidereal(-0.0),
        Nakshatra::from_sidereal(0.0)
    );
    for degrees in [
        0.0_f64.next_down(),
        360.0,
        360.0_f64.next_up(),
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(Nakshatra::from_sidereal(degrees), None);
    }
}

#[test]
fn names_follow_the_panchang_order() {
    let names = (0..27)
        .map(|i| {
            Nakshatra::from_sidereal(f64::from(i * 800 + 400) / 60.0)
                .unwrap()
                .name()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        names.join(", "),
        "Ashwini, Bharani, Krittika, Rohini, Mrigashira, Ardra, Punarvasu, Pushya, Ashlesha, \
         Magha, Purva Phalguni, Uttara Phalguni, Hasta, Chitra, Swati, Vishakha, Anuradha, \
         Jyeshtha, Mula, Purva Ashadha, Uttara Ashadha, Shravana, Dhanishtha, Shatabhisha, \
         Purva Bhadrapada, Uttara Bhadrapada, Revati"
    );
}

#[test]
fn each_chart_counts_houses_from_its_own_ascendant() {
    // Rao, Vedic Astrology, §6.2.9, example 16, using Gemini as the rising sign.
    let asc = Nakshatra::from_sidereal(71.0).unwrap();
    let body = Nakshatra::from_sidereal(229.0).unwrap();
    assert_eq!((asc.navamsha(), body.navamsha()), (10, 9));
    assert_eq!((body.rashi_house(asc), body.navamsha_house(asc)), (6, 12));

    let quarters =
        (0..108).map(|i| Nakshatra::from_sidereal(f64::from(200 * i + 100) / 60.0).unwrap());
    for asc in quarters.clone() {
        for point in quarters.clone() {
            for (house, start, sign) in [
                (point.rashi_house(asc), asc.rashi(), point.rashi()),
                (point.navamsha_house(asc), asc.navamsha(), point.navamsha()),
            ] {
                assert!((1..=12).contains(&house));
                assert_eq!((start + house - 2) % 12 + 1, sign);
            }
        }
    }
}
