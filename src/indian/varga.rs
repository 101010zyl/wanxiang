/// One of the sixteen Parashari divisions (Shodashavarga).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Division(u8);

/// A sidereal point and its whole-sign house in one division.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Varga {
    /// Part within the original sign, counting from 1 in longitude order.
    /// D30 has five unequal parts.
    pub part: u8,
    /// Divisional sign, Aries = 1 through Pisces = 12.
    pub sign: u8,
    /// Count forward from this division's rising sign as house 1.
    pub house: u8,
}

impl Division {
    /// Select D1, D2, D3, D4, D7, D9, D10, D12, D16, D20, D24, D27, D30,
    /// D40, D45 or D60. Unsupported numbers return `None`.
    pub const fn new(factor: u8) -> Option<Self> {
        match factor {
            1 | 2 | 3 | 4 | 7 | 9 | 10 | 12 | 16 | 20 | 24 | 27 | 30 | 40 | 45 | 60 => {
                Some(Self(factor))
            }
            _ => None,
        }
    }

    /// D number, e.g. 9 for navamsha.
    pub const fn factor(self) -> u8 {
        self.0
    }

    /// Use the same sidereal origin for both longitudes in degrees.
    /// Each part includes its start, rounded once to the nearest `f64`.
    /// Returns `None` if either input is non-finite or outside `[0, 360)`.
    ///
    /// ```
    /// use wanxiang::indian::Division;
    /// // Rao, Example 26, paired with a synthetic 71° ascendant (D60 Aries).
    /// let d60 = Division::new(60).unwrap();
    /// let point = d60.placement(222. + 58. / 60., 71.).unwrap();
    /// assert_eq!((point.part, point.sign, point.house), (26, 9, 9));
    /// ```
    pub fn placement(self, longitude_deg: f64, ascendant_deg: f64) -> Option<Varga> {
        let (part, sign) = self.part_and_sign(longitude_deg)?;
        let (_, rising) = self.part_and_sign(ascendant_deg)?;
        Some(Varga {
            part,
            sign,
            house: (sign + 12 - rising) % 12 + 1,
        })
    }

    pub(super) fn part_and_sign(self, degrees: f64) -> Option<(u8, u8)> {
        let k = super::equal_part(degrees, self.0)?;
        let sign = (k / u16::from(self.0)) as u8;
        let part = (k % u16::from(self.0)) as u8;
        // BPHS ch. 6 and Rao §6.2. With Aries = 0, odd signs have parity 0.
        let parity = sign % 2;
        let target = match self.0 {
            1 | 12 | 60 => sign + part,
            2 => 4 - (parity + part) % 2, // Leo then Cancer in odd signs, reversed in even.
            3 => sign + 4 * part,
            4 => sign + 3 * part,
            7 => sign + 6 * parity + part,
            9 => 9 * sign + part,
            10 => sign + 8 * parity + part,
            16 | 45 => 4 * sign + part,
            20 => 8 * sign + part,
            24 => 4 - parity + part,
            27 => 3 * sign + part,
            30 => {
                // Here `part` is the whole degree within the sign.
                let (cuts, signs) = if parity == 0 {
                    ([5, 10, 18, 25], [1, 11, 9, 3, 7])
                } else {
                    ([5, 12, 20, 25], [2, 6, 12, 10, 8])
                };
                let band = cuts.partition_point(|&cut| cut <= part);
                return Some((band as u8 + 1, signs[band]));
            }
            40 => 6 * parity + part,
            _ => unreachable!(),
        };
        Some((part + 1, target % 12 + 1))
    }
}
