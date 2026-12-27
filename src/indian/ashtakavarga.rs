use super::{Body, Chart};
use Body::*;

/// One planet's Ashtakavarga, with sign columns from Aries to Pisces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bhinnashtakavarga {
    /// Planet receiving points.
    pub body: Body,
    /// One binary row per contributor in [Chart::bodies] order, then the ascendant.
    pub prastara: [[u8; 12]; 8],
    /// Favorable points per sign before reductions, from 0 to 8.
    pub bindus: [u8; 12],
    /// Counts after trinal reduction.
    pub trikona: [u8; 12],
    /// Counts after both trinal and common-lord reductions.
    pub ekadhipatya: [u8; 12],
    /// Reduced counts weighted by sign.
    pub rashi_pinda: u16,
    /// Reduced counts weighted by occupying planet.
    pub graha_pinda: u16,
}

impl Bhinnashtakavarga {
    /// Sum of sign and planetary products after both reductions.
    pub fn shodhya_pinda(&self) -> u16 {
        self.rashi_pinda + self.graha_pinda
    }
}

/// Parashari D1 Ashtakavarga for the seven classical planets.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ashtakavarga {
    /// Sun, Moon, Mercury, Venus, Mars, Jupiter and Saturn.
    pub bodies: [Bhinnashtakavarga; 7],
    /// Sums of the seven raw rows from Aries to Pisces, totaling 337.
    pub sarva: [u8; 12],
}

// Rao, Tables 19–25. Each list counts the contributor's own sign as 1.
// Both dimensions use chart order, with the ascendant contributing last.
const HOUSES: [(Body, [&[u8]; 8]); 7] = [
    (
        Sun,
        [
            &[1, 2, 4, 7, 8, 9, 10, 11],
            &[3, 6, 10, 11],
            &[3, 5, 6, 9, 10, 11, 12],
            &[6, 7, 12],
            &[1, 2, 4, 7, 8, 9, 10, 11],
            &[5, 6, 9, 11],
            &[1, 2, 4, 7, 8, 9, 10, 11],
            &[3, 4, 6, 10, 11, 12],
        ],
    ),
    (
        Moon,
        [
            &[3, 6, 7, 8, 10, 11],
            &[1, 3, 6, 7, 9, 10, 11],
            &[1, 3, 4, 5, 7, 8, 10, 11],
            &[3, 4, 5, 7, 9, 10, 11],
            &[2, 3, 5, 6, 10, 11],
            &[1, 2, 4, 7, 8, 10, 11],
            &[3, 5, 6, 11],
            &[3, 6, 10, 11],
        ],
    ),
    (
        Mercury,
        [
            &[5, 6, 9, 11, 12],
            &[2, 4, 6, 8, 10, 11],
            &[1, 3, 5, 6, 9, 10, 11, 12],
            &[1, 2, 3, 4, 5, 8, 9, 11],
            &[1, 2, 4, 7, 8, 9, 10, 11],
            &[6, 8, 11, 12],
            &[1, 2, 4, 7, 8, 9, 10, 11],
            &[1, 2, 4, 6, 8, 10, 11],
        ],
    ),
    (
        Venus,
        [
            &[8, 11, 12],
            &[1, 2, 3, 4, 5, 8, 9, 11, 12],
            &[3, 5, 6, 9, 11],
            &[1, 2, 3, 4, 5, 8, 9, 10, 11],
            &[3, 4, 6, 9, 11, 12],
            &[5, 8, 9, 10, 11],
            &[3, 4, 5, 8, 9, 10, 11],
            &[1, 2, 3, 4, 5, 8, 9, 11],
        ],
    ),
    (
        Mars,
        [
            &[3, 5, 6, 10, 11],
            &[3, 6, 11],
            &[3, 5, 6, 11],
            &[6, 8, 11, 12],
            &[1, 2, 4, 7, 8, 10, 11],
            &[6, 10, 11, 12],
            &[1, 4, 7, 8, 9, 10, 11],
            &[1, 3, 6, 10, 11],
        ],
    ),
    (
        Jupiter,
        [
            &[1, 2, 3, 4, 7, 8, 9, 10, 11],
            &[2, 5, 7, 9, 11],
            &[1, 2, 4, 5, 6, 9, 10, 11],
            &[2, 5, 6, 9, 10, 11],
            &[1, 2, 4, 7, 8, 10, 11],
            &[1, 2, 3, 4, 7, 8, 10, 11],
            &[3, 5, 6, 12],
            &[1, 2, 4, 5, 6, 7, 9, 10, 11],
        ],
    ),
    (
        Saturn,
        [
            &[1, 2, 4, 7, 8, 10, 11],
            &[3, 6, 11],
            &[6, 8, 9, 10, 11, 12],
            &[6, 11, 12],
            &[3, 5, 6, 10, 11, 12],
            &[5, 6, 11, 12],
            &[3, 5, 6, 11],
            &[1, 3, 4, 6, 10, 11],
        ],
    ),
];

fn reduce_pair(a: u8, b: u8, occupied_a: bool, occupied_b: bool) -> (u8, u8) {
    if a == 0 || b == 0 {
        return (a, b);
    }
    match (occupied_a, occupied_b) {
        (true, true) => (a, b),
        (true, false) => (a, if b > a { a } else { 0 }),
        (false, true) => (if a > b { b } else { 0 }, b),
        (false, false) if a == b => (0, 0),
        (false, false) => (a.min(b), a.min(b)),
    }
}

// Zero-based D1 signs in contributor order.
fn calculate(signs: [usize; 8]) -> Ashtakavarga {
    let planets = &signs[..7];
    let bodies = HOUSES.map(|(body, houses)| {
        let prastara = std::array::from_fn(|i| {
            let mut row = [0; 12];
            for &count in houses[i] {
                row[(signs[i] + usize::from(count) - 1) % 12] = 1;
            }
            row
        });
        let bindus = std::array::from_fn(|s| prastara.iter().map(|row| row[s]).sum::<u8>());
        let mut trikona = bindus;
        for s in 0..4 {
            let low = bindus[s].min(bindus[s + 4]).min(bindus[s + 8]);
            for t in [s, s + 4, s + 8] {
                trikona[t] -= low;
            }
        }
        let mut ekadhipatya = trikona;
        for (a, b) in [(0, 7), (1, 6), (2, 5), (8, 11), (9, 10)] {
            (ekadhipatya[a], ekadhipatya[b]) = reduce_pair(
                trikona[a],
                trikona[b],
                planets.contains(&a),
                planets.contains(&b),
            );
        }
        // Rao, Tables 28–29. Each occupant counts, even in a shared sign.
        let rashi_pinda = ekadhipatya
            .iter()
            .zip([7, 10, 8, 4, 10, 6, 7, 8, 9, 5, 11, 12])
            .map(|(&n, weight)| u16::from(n) * weight)
            .sum();
        let graha_pinda = planets
            .iter()
            .zip([5, 5, 5, 7, 8, 10, 5])
            .map(|(&s, weight)| u16::from(ekadhipatya[s]) * weight)
            .sum();
        Bhinnashtakavarga {
            body,
            prastara,
            bindus,
            trikona,
            ekadhipatya,
            rashi_pinda,
            graha_pinda,
        }
    });
    let sarva = std::array::from_fn(|s| bodies.iter().map(|p| p.bindus[s]).sum());
    Ashtakavarga { bodies, sarva }
}

impl Chart {
    /// Compute D1 points, reductions and pindas. Neither lunar node participates.
    pub fn ashtakavarga(&self) -> Ashtakavarga {
        let mut signs = [usize::from(self.ascendant.nakshatra.rashi() - 1); 8];
        for (sign, p) in signs.iter_mut().zip(self.bodies()) {
            *sign = usize::from(p.placement.d1_sign - 1);
        }
        calculate(signs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rao_chart_six() {
        // Rao, Exercises 18–20 and Examples 40–43. Virgo rising.
        let av = calculate([2, 11, 2, 0, 2, 4, 4, 5]);
        let expected = [
            [5, 3, 5, 3, 4, 4, 2, 3, 5, 4, 5, 5],
            [3, 2, 5, 3, 6, 3, 4, 5, 5, 5, 3, 5],
            [7, 4, 7, 4, 4, 3, 4, 4, 4, 3, 6, 4],
            [8, 7, 4, 3, 3, 2, 4, 6, 4, 4, 4, 3],
            [4, 3, 4, 3, 4, 3, 2, 5, 1, 3, 3, 4],
            [4, 3, 5, 6, 3, 7, 4, 3, 5, 6, 5, 5],
            [3, 3, 4, 3, 2, 3, 2, 3, 4, 5, 3, 4],
        ];
        assert_eq!(av.bodies.each_ref().map(|b| b.bindus), expected);
        assert_eq!(av.sarva, [34, 25, 34, 25, 26, 25, 22, 29, 28, 30, 29, 30]);
        let m = &av.bodies[2];
        assert_eq!(m.body, Mercury);
        assert_eq!(m.prastara[7], [1, 0, 1, 1, 0, 1, 1, 0, 1, 0, 1, 0]);
        assert_eq!(m.trikona, [3, 1, 3, 0, 0, 0, 0, 0, 0, 0, 2, 0]);
        assert_eq!(m.ekadhipatya, m.trikona);
        assert_eq!(
            (m.rashi_pinda, m.graha_pinda, m.shodhya_pinda()),
            (77, 75, 152)
        );
    }

    #[test]
    fn every_contributor_rotates_independently() {
        let base = calculate([0; 8]);
        for i in 0..8 {
            for offset in 0..12 {
                let mut signs = [0; 8];
                signs[i] = offset;
                let av = calculate(signs);
                for (b, original) in av.bodies.iter().zip(&base.bodies) {
                    let mut expected = original.prastara;
                    expected[i].rotate_right(offset);
                    assert_eq!(b.prastara, expected);
                }
                assert_eq!(
                    av.bodies.map(|b| b.bindus.iter().sum::<u8>()),
                    [48, 49, 54, 52, 39, 56, 39]
                );
                assert_eq!(av.sarva.map(u16::from).iter().sum::<u16>(), 337);
            }
        }
    }

    #[test]
    fn common_lord_reduction_is_symmetric() {
        // Rao Example 42 and Phaladipika's tie rule, v.20.
        for (a, b, occupied_a, occupied_b, expected) in [
            (0, 2, true, false, (0, 2)),
            (4, 2, true, true, (4, 2)),
            (4, 2, true, false, (4, 0)),
            (4, 2, false, true, (2, 2)),
            (4, 2, false, false, (2, 2)),
            (2, 2, false, false, (0, 0)),
            (2, 2, true, false, (2, 0)),
        ] {
            assert_eq!(reduce_pair(a, b, occupied_a, occupied_b), expected);
            assert_eq!(
                reduce_pair(b, a, occupied_b, occupied_a),
                (expected.1, expected.0)
            );
        }
    }
}
