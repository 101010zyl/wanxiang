//! Vimshottari rules and worked example in docs/vimshottari.md.
#![cfg(feature = "astro")]
use wanxiang::astro::{DashaLord::*, DashaYear::*, vimshottari};

#[test]
fn fixed_years_and_proportional_subperiods() {
    assert_eq!(Gregorian.seconds() * 400, 146_097 * 86_400);
    assert_eq!(Days360.seconds(), 360 * 86_400);
    // BPHS 46, counted from Krittika. Rao table 38 gives Mercury 17 years.
    let lords = [Sun, Moon, Mars, Rahu, Jupiter, Saturn, Mercury, Ketu, Venus];
    let years = [6, 10, 7, 18, 16, 19, 17, 7, 20];
    for year in [Gregorian, Days360] {
        let year_us = year.seconds() * 1_000_000;
        for k in 0..27 {
            let start = (800 * k) as f64 / 60.0;
            let end = (800 * (k + 1)) as f64 / 60.0;
            let mut cursor = 0;
            for (i, major) in vimshottari(start, year).unwrap().iter().enumerate() {
                let m = (k + 7 + i) % 9;
                let p = major.period;
                assert_eq!((p.lord, p.start_us), (lords[m], cursor));
                assert_eq!(p.end_us - p.start_us, years[m] * year_us);
                for (j, sub) in major.antardashas.iter().enumerate() {
                    let s = (m + j) % 9;
                    assert_eq!((sub.lord, sub.start_us), (lords[s], cursor));
                    assert_eq!(
                        (sub.end_us - sub.start_us) * 120,
                        years[s] * years[m] * year_us
                    );
                    cursor = sub.end_us;
                }
                assert_eq!(cursor, p.end_us);
            }
            assert_eq!(cursor, 120 * year_us);

            let last = vimshottari(end.next_down(), year).unwrap()[0].period;
            assert_eq!(last.lord, lords[(k + 7) % 9]);
            // A step of at most 2^-44 degrees spans under 3 µs even for Venus.
            assert!(last.start_us < 0 && (1..=3).contains(&last.end_us));
        }
    }
}

#[test]
fn birth_on_the_ketu_venus_boundary() {
    // The first 7/120 of Ashwini spans 7/9 degree.
    let edge = 7.0_f64 / 9.0;
    for year in [Gregorian, Days360] {
        let before = vimshottari(edge.next_down(), year).unwrap()[0];
        assert_eq!(before.antardashas[0].end_us, 1);
        let at = vimshottari(edge, year).unwrap()[0];
        assert_eq!(at.antardashas[0].end_us, 0);
        assert_eq!(at.antardashas[1].start_us, 0);
        assert_eq!(at.antardashas[1].lord, Venus);
    }
}

#[test]
fn rao_example_50_in_dhanishtha() {
    for year in [Gregorian, Days360] {
        let first = vimshottari(302.0 + 23.0 / 60.0, year).unwrap()[0];
        assert_eq!(first.period.lord, Mars);
        // 257 of 800 arcminutes remain, giving 2.24875 of the seven years.
        assert!((first.period.end_us - year.seconds() * 2_248_750).abs() <= 1);
        let sub = first.antardashas[5];
        assert_eq!(sub.lord, Ketu);
        assert!(sub.start_us < 0 && sub.end_us > 0);
    }
}

#[test]
fn invalid_longitudes_do_not_wrap() {
    for moon in [
        0.0_f64.next_down(),
        360.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(vimshottari(moon, Gregorian), None);
    }
}
