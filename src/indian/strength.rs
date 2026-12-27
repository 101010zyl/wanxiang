use super::{Body, Chart, Division, Graha, sign_lord};

/// One term of a Vimsopaka Bala calculation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DivisionScore {
    /// Division in which the body was placed.
    pub division: Division,
    /// One-based divisional sign.
    pub sign: u8,
    /// Classical ruler of the divisional sign.
    pub lord: Body,
    /// Own sign or compound relationship score before weighting.
    pub points: u8,
}

/// Four Vimsopaka Bala scores out of 20, using D1 temporary relationships.
#[derive(Clone, Debug, PartialEq)]
pub struct Vimsopaka {
    /// Six-division score.
    pub shadvarga: f64,
    /// Seven-division score.
    pub saptavarga: f64,
    /// Ten-division score.
    pub dashavarga: f64,
    /// Sixteen-division score.
    pub shodashavarga: f64,
    /// Terms in increasing division order. See docs/strength.md for weights.
    pub divisions: [DivisionScore; 16],
}

// BPHS 7.17–26. Twice each weight, in groups of 6, 7, 10 and 16 divisions.
const WEIGHTS: [(u8, [u8; 4]); 16] = [
    (1, [12, 10, 6, 7]),
    (2, [4, 4, 3, 2]),
    (3, [8, 6, 3, 2]),
    (4, [0, 0, 0, 1]),
    (7, [0, 2, 3, 1]),
    (9, [10, 5, 3, 6]),
    (10, [0, 0, 3, 1]),
    (12, [4, 9, 3, 1]),
    (16, [0, 0, 3, 4]),
    (20, [0, 0, 0, 1]),
    (24, [0, 0, 0, 1]),
    (27, [0, 0, 0, 1]),
    (30, [2, 4, 3, 2]),
    (40, [0, 0, 0, 1]),
    (45, [0, 0, 0, 1]),
    (60, [0, 0, 10, 8]),
];

fn points(body: Body, lord: Body, lord_house: u8) -> u8 {
    use Body::*;
    if body == lord {
        return 20;
    }
    // The body's attitude to its host is directional. The Moon counts
    // Mercury as a friend, but Mercury counts the Moon as an enemy.
    let natural = match (body, lord) {
        (Sun, Moon | Mars | Jupiter)
        | (Moon, Sun | Mercury)
        | (Mercury, Sun | Venus)
        | (Venus, Mercury | Saturn)
        | (Mars, Sun | Moon | Jupiter)
        | (Jupiter, Sun | Moon | Mars)
        | (Saturn, Mercury | Venus) => 1,
        (Sun, Venus | Saturn)
        | (Mercury, Moon)
        | (Venus, Sun | Moon)
        | (Mars, Mercury)
        | (Jupiter, Mercury | Venus)
        | (Saturn, Sun | Moon | Mars) => -1,
        _ => 0,
    };
    let friendly = matches!(lord_house, 2..=4 | 10..=12);
    match (natural, friendly) {
        (1, true) => 18,
        (0, true) => 15,
        (0, false) => 7,
        (-1, false) => 5,
        _ => 10,
    }
}

impl Chart {
    pub(super) fn division_score(&self, p: &Graha, factor: u8) -> DivisionScore {
        let body = p.planet.body;
        let division = Division::new(factor).unwrap();
        let (_, sign) = division
            .part_and_sign(p.planet.position.lahiri_deg)
            .unwrap();
        let lord = sign_lord(sign);
        let r = self.placement(lord).unwrap().placement.nakshatra;
        let points = points(body, lord, r.rashi_house(p.placement.nakshatra));
        DivisionScore {
            division,
            sign,
            lord,
            points,
        }
    }

    /// Score one classical planet over all four division groups.
    /// Use the D1 positions of the body and each sign lord for temporary
    /// friendship throughout. Outer planets return `None`.
    pub fn vimsopaka(&self, body: Body) -> Option<Vimsopaka> {
        let p = self.placement(body)?;
        let mut sums = [0u16; 4];
        let divisions = WEIGHTS.map(|(factor, weights)| {
            let term = self.division_score(p, factor);
            for (total, weight) in sums.iter_mut().zip(weights) {
                *total += u16::from(weight * term.points);
            }
            term
        });
        let [shadvarga, saptavarga, dashavarga, shodashavarga] = sums.map(|s| f64::from(s) / 40.);
        Some(Vimsopaka {
            shadvarga,
            saptavarga,
            dashavarga,
            shodashavarga,
            divisions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Body::*;

    #[test]
    fn four_twenty_point_groups() {
        for (i, n) in [6, 7, 10, 16].into_iter().enumerate() {
            assert_eq!(WEIGHTS.iter().filter(|(_, w)| w[i] != 0).count(), n);
            assert_eq!(WEIGHTS.iter().map(|(_, w)| w[i]).sum::<u8>(), 40);
        }
        for (d, _) in WEIGHTS {
            assert!(Division::new(d).is_some());
        }
    }

    #[test]
    fn all_classical_relationships() {
        // Rao, Tables 7 and 8. F = friend, N = neutral, E = enemy.
        let bodies = [Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn];
        let rows = [
            "-FFNFEE", "F-NFNNN", "FF-EFNN", "FEN-NFN", "FFFE-EN", "EENFN-F", "EEEFNF-",
        ];
        for (body, row) in bodies.into_iter().zip(rows) {
            for (lord, kind) in bodies.into_iter().zip(row.chars()) {
                for house in 1..=12 {
                    let (good, bad) = match kind {
                        '-' => (20, 20),
                        'F' => (18, 10),
                        'N' => (15, 7),
                        'E' => (10, 5),
                        _ => unreachable!(),
                    };
                    let close = [2, 3, 4, 10, 11, 12].contains(&house);
                    assert_eq!(
                        points(body, lord, house),
                        if close { good } else { bad },
                        "{body:?} to {lord:?} in {house}"
                    );
                }
            }
        }
    }
}
