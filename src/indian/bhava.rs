use super::{Body, Shadbala, shadbala::aspect, sign_lord};
use crate::astro::{Axes, wrap, zodiac_sign};
use Body::{Jupiter, Mercury};

/// Raman's three strengths of a single house, in virupas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BhavaBala {
    /// House number, 1 to 12.
    pub house: u8,
    /// Lahiri longitude of the house center in degrees.
    pub madhya_deg: f64,
    /// Sign at the center, Aries = 1.
    pub sign: u8,
    /// Classical ruler of this sign.
    pub lord: Body,
    /// Total Shadbala of the ruler.
    pub adhipati: f64,
    /// Directional strength from the type of sign and house number.
    pub dig: f64,
    /// Signed aspects at the center.
    pub drik: f64,
}

impl BhavaBala {
    /// Sum including the signed aspect term.
    pub fn total_virupas(self) -> f64 {
        self.adhipati + self.dig + self.drik
    }

    /// Total in rupas.
    pub fn rupas(self) -> f64 {
        self.total_virupas() / 60.
    }
}

// (2 × near + far) / 3. Carry the addition errors through division so
// rounding a numerator on a sign boundary cannot change the house lord.
fn third(near: f64, far: f64) -> f64 {
    let (mut x, mut y) = (2. * near, far);
    if x.abs() < y.abs() {
        std::mem::swap(&mut x, &mut y);
    }
    // FastTwoSum, with the larger magnitude first in both additions.
    let mut sum = x + y;
    let mut residual = y - (sum - x);
    if sum < 0. {
        let shifted = 1080. + sum;
        residual += sum - (shifted - 1080.);
        sum = shifted;
    }
    let q = sum / 3.;
    wrap(q + (q.mul_add(-3., sum) + residual) / 3.)
}

fn centers(axes: Axes) -> Option<[f64; 12]> {
    let angles = [
        axes.ascendant,
        axes.imum_coeli,
        axes.descendant,
        axes.midheaven,
    ];
    let mut centers = [0.; 12];
    for (q, &start) in angles.iter().enumerate() {
        let end = angles[(q + 1) % 4];
        let arc = wrap(end - start);
        if !(0.0..360.0).contains(&start) || !(0. < arc && arc < 180.) {
            return None;
        }
        centers[3 * q] = start;
        let start = if start > end { start - 360. } else { start };
        centers[3 * q + 1] = third(start, end);
        centers[3 * q + 2] = third(end, start);
    }
    Some(centers)
}

// Raman §131. Sagittarius and Capricorn change class at 15 degrees.
fn directional(house: u8, deg: f64) -> f64 {
    let weak = match deg {
        210.0..240.0 => 1,
        0.0..60.0 | 120.0..150.0 | 255.0..285.0 => 4,
        90.0..120.0 | 285.0..300.0 | 330.0..360.0 => 10,
        _ => 7,
    };
    let steps = house.abs_diff(weak);
    10. * f64::from(steps.min(12 - steps))
}

impl Shadbala {
    /// Trisect the four arcs between the Lahiri angles to score houses 1–12.
    /// Returns `None` for missing classical rulers or invalid quadrants.
    pub fn bhava_bala(&self) -> Option<[BhavaBala; 12]> {
        let madhyas = centers(self.axes)?;
        let mut rows = Vec::with_capacity(12);
        for (i, madhya_deg) in madhyas.into_iter().enumerate() {
            let house = i as u8 + 1;
            let sign = zodiac_sign(madhya_deg)?;
            let lord = sign_lord(sign);
            let adhipati = self.bodies.iter().find(|p| p.body == lord)?.total_virupas();
            let mut drik = 0.;
            for p in &self.bodies {
                let value = aspect(p.body, wrap(madhya_deg - p.lahiri_deg));
                // Raman Example 59 treats Mercury as benefic even in malefic company.
                drik += match p.body {
                    Jupiter | Mercury => value,
                    _ if p.benefic => value / 4.,
                    _ => -value / 4.,
                };
            }
            rows.push(BhavaBala {
                house,
                madhya_deg,
                sign,
                lord,
                adhipati,
                dig: directional(house, madhya_deg),
                drik,
            });
        }
        rows.try_into().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirds_at_sign_boundaries() {
        // Exact rational interpolation of the binary64 endpoints, then
        // round once to binary64 and map a rounded full turn to zero.
        for (start, end, i, expected) in [
            (329.99090689806417, 60.00454655096789, 2, 29.999999999999982),
            (296.3732151629239, 37.253569674152146, 1, 330.),
            (292.2251777482958, 33.88741112585208, 2, 0.),
            (
                39.156620983055035,
                115.42168950847247,
                2,
                90_f64.next_down(),
            ),
        ] {
            let mut axes = Axes::from_angles(start, wrap(end + 180.));
            axes.imum_coeli = end;
            assert_eq!(centers(axes).unwrap()[i], expected);
        }
    }

    #[test]
    fn raman_example_59_centers_and_directions() {
        // Arcminutes, starting at Capricorn 28°27′. The first quadrant
        // crosses Aries, the second spans only 81°51′.
        let axes = Axes::from_angles(298. + 27. / 60., 216. + 36. / 60.);
        let m = centers(axes).unwrap();
        let expected = [
            (298, 27),
            (331, 10),
            (3, 53),
            (36, 36),
            (63, 53),
            (91, 10),
            (118, 27),
            (151, 10),
            (183, 53),
            (216, 36),
            (243, 53),
            (271, 10),
        ];
        for (deg, (d, minutes)) in m.into_iter().zip(expected) {
            assert!((deg * 60. - f64::from(d * 60 + minutes)).abs() < 1e-9);
        }
        let dig: [f64; 12] = std::array::from_fn(|i| directional(i as u8 + 1, m[i]));
        assert_eq!(
            dig,
            [30., 40., 10., 0., 20., 40., 30., 10., 20., 30., 40., 40.]
        );
        assert!(centers(Axes::from_angles(0., 0.)).is_none());
        assert!(centers(Axes::from_angles(0., 90.)).is_none());
    }

    #[test]
    fn all_half_signs_on_both_sides_of_boundaries() {
        // Raman, summary table p.109, strongest house for each half sign.
        let strongest = [
            10u8, 10, 10, 10, 1, 1, 4, 4, 10, 10, 1, 1, 1, 1, 7, 7, 1, 10, 10, 4, 1, 1, 4, 4,
        ];
        for (i, peak) in strongest.into_iter().enumerate() {
            let start = i as f64 * 15.;
            for house in 1..=12 {
                let expected = [60., 50., 40., 30., 20., 10., 0., 10., 20., 30., 40., 50.]
                    [usize::from((house + 12 - peak) % 12)];
                for deg in [start, (start + 15.).next_down()] {
                    assert_eq!(directional(house, deg), expected);
                }
            }
        }
    }
}
