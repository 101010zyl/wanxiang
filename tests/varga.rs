//! Parashari divisions per Brihat Parashara Hora Shastra ch. 6 and
//! P. V. R. Narasimha Rao, Vedic Astrology, §6.2.
#![cfg(feature = "astro")]

use wanxiang::indian::{Division, Nakshatra, Placement, Varga};

#[test]
fn only_supported_factors_and_finite_sidereal_longitudes() {
    let factors = [1, 2, 3, 4, 7, 9, 10, 12, 16, 20, 24, 27, 30, 40, 45, 60];
    for f in 0..=u8::MAX {
        let division = Division::new(f);
        assert_eq!(division.is_some(), factors.contains(&f));
        let Some(d) = division else { continue };
        assert_eq!(d.factor(), f);
        assert_eq!(d.placement(-0., -0.), d.placement(0., 0.));
        for bad in [
            0_f64.next_down(),
            360.,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ] {
            assert_eq!(d.placement(bad, 0.), None);
            assert_eq!(d.placement(0., bad), None);
        }
    }
}

fn check_range(factor: u8, part: u8, sign: u8, start: f64, end: f64) {
    let d = Division::new(factor).unwrap();
    let asc = d.placement(71., 71.).unwrap();
    assert_eq!(asc.house, 1);
    let house = (asc.sign..=12)
        .chain(1..asc.sign)
        .position(|s| s == sign)
        .unwrap() as u8
        + 1;
    for p in [start, start.next_up(), (start + end) / 2., end.next_down()] {
        assert_eq!(
            d.placement(p, 71.),
            Some(Varga { part, sign, house }),
            "D{factor} at {p}°"
        );
        let reverse = d.placement(71., p).unwrap();
        assert_eq!((sign + reverse.house - 2) % 12 + 1, asc.sign);
    }
}

#[test]
fn first_sign_and_stride_of_each_sequence() {
    // Expand the starting signs for Aries through Pisces, then count forward.
    let own = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let aries_leo_sagittarius = [1, 5, 9, 1, 5, 9, 1, 5, 9, 1, 5, 9];
    for (factor, stride, starts) in [
        (1, 1, own),
        (3, 4, own),
        (4, 3, own),
        (7, 1, [1, 8, 3, 10, 5, 12, 7, 2, 9, 4, 11, 6]),
        (9, 1, [1, 10, 7, 4, 1, 10, 7, 4, 1, 10, 7, 4]),
        (10, 1, [1, 10, 3, 12, 5, 2, 7, 4, 9, 6, 11, 8]),
        (12, 1, own),
        (16, 1, aries_leo_sagittarius),
        (20, 1, [1, 9, 5, 1, 9, 5, 1, 9, 5, 1, 9, 5]),
        (24, 1, [5, 4, 5, 4, 5, 4, 5, 4, 5, 4, 5, 4]),
        (27, 1, [1, 4, 7, 10, 1, 4, 7, 10, 1, 4, 7, 10]),
        (40, 1, [1, 7, 1, 7, 1, 7, 1, 7, 1, 7, 1, 7]),
        (45, 1, aries_leo_sagittarius),
        (60, 1, own),
    ] {
        for (s, first) in starts.into_iter().enumerate() {
            // Integer arcminutes in the numerator, even for fractional-minute parts.
            let edge = |p: u8| {
                let minutes = 1800 * (s * usize::from(factor) + usize::from(p));
                minutes as f64 / (60. * f64::from(factor))
            };
            for p in 0..factor {
                let sign = (first - 1 + stride * p) % 12 + 1;
                check_range(factor, p + 1, sign, edge(p), edge(p + 1));
            }
        }
    }
}

#[test]
fn hora_and_trimshamsha_by_sign_parity() {
    for sign in 1..=12 {
        let mut start = f64::from(30 * (sign - 1));
        let (halves, bands) = if sign % 2 == 1 {
            ([5, 4], [(5, 1), (5, 11), (8, 9), (7, 3), (5, 7)])
        } else {
            ([4, 5], [(5, 2), (7, 6), (8, 12), (5, 10), (5, 8)])
        };
        check_range(2, 1, halves[0], start, start + 15.);
        check_range(2, 2, halves[1], start + 15., start + 30.);
        for (i, (width, target)) in bands.into_iter().enumerate() {
            let end = start + f64::from(width);
            check_range(30, i as u8 + 1, target, start, end);
            start = end;
        }
    }
}

#[test]
fn d1_and_d9_agree_with_natal_placements_for_all_quarter_pairs() {
    let quarters = (0..108).map(|q| f64::from(q * 10) / 3.);
    for asc in quarters.clone() {
        for point in quarters.clone() {
            let natal = Placement::new(
                Nakshatra::from_sidereal(point).unwrap(),
                Nakshatra::from_sidereal(asc).unwrap(),
            );
            let d1 = Division::new(1).unwrap().placement(point, asc).unwrap();
            let d9 = Division::new(9).unwrap().placement(point, asc).unwrap();
            assert_eq!((d1.sign, d1.house), (natal.d1_sign, natal.d1_house));
            assert_eq!((d9.sign, d9.house), (natal.d9_sign, natal.d9_house));
        }
    }
}
