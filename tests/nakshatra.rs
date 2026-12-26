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
                assert_eq!((n.number(), n.pada()), (number, pada), "{degrees}°");
            }
        }
    }
}

#[test]
fn checked_input_never_wraps() {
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
