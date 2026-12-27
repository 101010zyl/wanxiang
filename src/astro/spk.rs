//! Pinned little-endian [DAF] and civil subset with J2000 [SPK] type 2 segments.
//!
//! [DAF]: https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/daf.html
//! [SPK]: https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/spk.html

use super::{Body, luminaries::EARTH};
use crate::Error;
use sha2::{Digest, Sha256};
use sofars::vm::{pm, pvmpv};
use std::borrow::Cow;

const SIZE: usize = 32_726_016;
const SHA256: [u8; 32] = [
    0xc1, 0xc7, 0xfe, 0xea, 0xb8, 0x82, 0x26, 0x3f, 0xc4, 0x93, 0xa9, 0xd5, 0xa5, 0xb2, 0xdd, 0xd7,
    0x1b, 0x54, 0x82, 0x6c, 0xdf, 0x65, 0xd8, 0xd1, 0x7a, 0x76, 0x12, 0x6b, 0x26, 0x0a, 0x49, 0xf2,
];

// tools/civil_subset.py pins the complete WX440S01 file, including its directory.
const CIVIL_SIZE: usize = 16_660_376;
const CIVIL_SHA256: [u8; 32] = [
    0x6d, 0x03, 0x06, 0xda, 0x69, 0x0a, 0x60, 0x6a, 0x2d, 0x96, 0x14, 0x00, 0xfc, 0xab, 0x7b, 0xa6,
    0x13, 0x28, 0x0a, 0xc3, 0x31, 0xbe, 0x00, 0x75, 0x41, 0x3e, 0x9c, 0xff, 0x7b, 0xa9, 0x05, 0x7d,
];

/// A DE440s target, including Earth independently of the ten chart bodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateTarget {
    /// The center or system barycenter specified by [Body].
    Body(Body),
    /// Earth center (NAIF 399).
    Earth,
}

/// Origin of the geometric state, with the same J2000 axes in all cases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateCenter {
    /// Solar system barycenter (NAIF 0).
    SolarSystemBarycenter,
    /// Sun center (NAIF 10).
    Sun,
    /// Earth center (NAIF 399).
    Earth,
}

/// Simultaneous target minus center in the kernel's inertial J2000 frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeometricState {
    /// Cartesian (x, y, z) displacement in kilometers.
    pub position_km: [f64; 3],
    /// Derivative of displacement in kilometers per TDB second.
    pub velocity_km_s: [f64; 3],
}

impl GeometricState {
    /// Euclidean distance from the selected center in kilometers.
    pub fn distance_km(self) -> f64 {
        pm(self.position_km)
    }
}

/// Verified bytes of JPL's [DE440s](https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp).
pub struct De440s<'a>(Cow<'a, [u8]>);

impl<'a> De440s<'a> {
    /// Verify the complete file once. Any size or SHA-256 mismatch
    /// returns [Error::InvalidEphemeris].
    pub fn new(bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.len() != SIZE || Sha256::digest(bytes)[..] != SHA256 {
            return Err(Error::InvalidEphemeris);
        }
        Ok(Self(Cow::Borrowed(bytes)))
    }

    /// Verify the complete original file and keep its allocation.
    pub fn from_owned(bytes: Vec<u8>) -> Result<De440s<'static>, Error> {
        De440s::new(&bytes)?;
        Ok(De440s(Cow::Owned(bytes)))
    }

    /// Verify the fixed WX440S01 subset produced by `tools/civil_subset.py`.
    /// It covers TDB seconds `[-3156408000, 1673006400)`. Any size or
    /// SHA-256 mismatch returns [Error::InvalidEphemeris].
    pub fn from_civil_subset(bytes: impl Into<Cow<'a, [u8]>>) -> Result<Self, Error> {
        let bytes = bytes.into();
        if bytes.len() != CIVIL_SIZE || Sha256::digest(&bytes)[..] != CIVIL_SHA256 {
            return Err(Error::InvalidEphemeris);
        }
        Ok(Self(bytes))
    }

    /// Keep the verified bytes beyond the input buffer's lifetime.
    pub fn into_owned(self) -> De440s<'static> {
        De440s(Cow::Owned(self.0.into_owned()))
    }

    fn check_time(&self, et: f64) -> Result<(), Error> {
        // The subset ends at a join owned by the first omitted lunar record.
        let covered = if self.0.len() == CIVIL_SIZE {
            (-3_156_408_000.0..1_673_006_400.0).contains(&et)
        } else {
            (-4_734_072_000.0..=4_735_368_000.0).contains(&et)
        };
        covered.then_some(()).ok_or(Error::OutsideEphemeris)
    }

    /// Geometric J2000 state at seconds since JD 2451545.0 TDB. Use
    /// [Epoch::tdb_seconds](super::Epoch::tdb_seconds) for a resolved instant.
    /// No light time, aberration, deflection or rotation to the axes of date.
    /// A target at its own center gives zero. Nonfinite times and times outside
    /// the loaded range give [Error::OutsideEphemeris]. The original covers
    /// `[-4734072000, 4735368000]`, [Self::from_civil_subset] a shorter interval.
    pub fn geometric_state(
        &self,
        target: StateTarget,
        center: StateCenter,
        tdb_seconds: f64,
    ) -> Result<GeometricState, Error> {
        let [[position_km, velocity_km_s]] =
            self.relative::<true, 1>([target], center, tdb_seconds)?;
        Ok(GeometricState {
            position_km,
            velocity_km_s,
        })
    }

    /// Cartesian J2000 positions in km at one TDB time, in input order.
    /// Same conventions as [Self::geometric_state], skipping velocity evaluation.
    /// An empty batch still checks the time.
    pub fn geometric_positions<const N: usize>(
        &self,
        targets: [StateTarget; N],
        center: StateCenter,
        tdb_seconds: f64,
    ) -> Result<[[f64; 3]; N], Error> {
        Ok(self
            .relative::<false, N>(targets, center, tdb_seconds)?
            .map(|[r, _]| r))
    }

    fn relative<const VELOCITY: bool, const N: usize>(
        &self,
        targets: [StateTarget; N],
        center: StateCenter,
        et: f64,
    ) -> Result<[[[f64; 3]; 2]; N], Error> {
        self.check_time(et)?;
        let state = |target, origin| self.state_from::<VELOCITY>(target, origin, et);
        let mut origin = None;
        let mut states = [[[0.0; 3]; 2]; N];
        for (out, target) in states.iter_mut().zip(targets) {
            let id = match target {
                StateTarget::Body(body) => body as i32,
                StateTarget::Earth => EARTH,
            };
            if center == StateCenter::Earth && id == Body::Moon as i32 {
                // Cancel the common Earth–Moon barycenter before rounding the two states.
                *out = pvmpv(&state(id, 3)?, &state(EARTH, 3)?);
                continue;
            }
            let observer = origin.get_or_insert_with(|| match center {
                StateCenter::SolarSystemBarycenter => Ok([[0.0; 3]; 2]),
                StateCenter::Sun => state(Body::Sun as i32, 0),
                StateCenter::Earth => state(EARTH, 0),
            });
            *out = pvmpv(&state(id, 0)?, &(*observer)?);
        }
        Ok(states)
    }

    /// Barycentric J2000 position (km) and velocity (km/s) at TDB seconds past J2000.
    pub(super) fn state(&self, target: i32, et: f64) -> Result<[[f64; 3]; 2], Error> {
        self.check_time(et)?;
        self.state_from::<true>(target, 0, et)
    }

    /// Stop at an ancestor of the target in the DE440s segment chain.
    fn state_from<const VELOCITY: bool>(
        &self,
        mut target: i32,
        origin: i32,
        et: f64,
    ) -> Result<[[f64; 3]; 2], Error> {
        // Summaries follow the subset version word or three control words in DAF record 62.
        let first = if self.0.len() == CIVIL_SIZE {
            1
        } else {
            61 * 128 + 3
        };
        // Each center precedes its satellites, so a backward pass reaches the SSB.
        let mut state = [[0.0; 3]; 2];
        let words = self.0.as_chunks::<8>().0;
        let (summaries, _) = words[first..first + 14 * 5].as_chunks::<5>();
        for summary in summaries.iter().rev() {
            let [body, center] = pair(summary[2]);
            if body != target {
                continue;
            }
            let [begin, end] = pair(summary[4]);
            // DAF addresses are one-based and inclusive.
            let segment = &words[begin as usize - 1..end as usize];
            let (records, directory) = segment.split_last_chunk().unwrap();
            let [start, interval, size, count] = directory.map(f64::from_le_bytes);
            if !(start..=start + count * interval).contains(&et) {
                return Err(Error::OutsideEphemeris);
            }
            let index = record_index(et, start, interval, count as usize);
            let size = size as usize;
            let record = &records[index * size..(index + 1) * size];
            let radius = f64::from_le_bytes(record[1]);
            let x = (et - f64::from_le_bytes(record[0])) / radius;
            for (axis, coefficients) in record[2..].chunks_exact((size - 2) / 3).enumerate() {
                let (value, derivative) = chebyshev::<VELOCITY>(coefficients, x);
                state[0][axis] += value;
                if VELOCITY {
                    state[1][axis] += derivative / radius;
                }
            }
            if center == origin {
                return Ok(state);
            }
            target = center;
        }
        Err(Error::InvalidEphemeris)
    }
}

// DE440s joins are integral seconds. Subtracting the large start time
// first can round the preceding float up to the join. Only the final
// record includes its right endpoint. Evaluate x at full precision.
fn record_index(et: f64, start: f64, interval: f64, count: usize) -> usize {
    (((et.floor() - start) / interval) as usize).min(count - 1)
}

fn pair([a, b, c, d, e, f, g, h]: [u8; 8]) -> [i32; 2] {
    [
        i32::from_le_bytes([a, b, c, d]),
        i32::from_le_bytes([e, f, g, h]),
    ]
}

// Clenshaw recurrence and its derivative with respect to normalized time.
fn chebyshev<const VELOCITY: bool>(coefficients: &[[u8; 8]], x: f64) -> (f64, f64) {
    let (mut b, mut prev_b, mut d, mut prev_d) = (0.0, 0.0, 0.0, 0.0);
    for &word in coefficients[1..].iter().rev() {
        if VELOCITY {
            (d, prev_d) = (2.0 * (b + x * d) - prev_d, d);
        }
        (b, prev_b) = (f64::from_le_bytes(word) + 2.0 * x * b - prev_b, b);
    }
    (
        f64::from_le_bytes(coefficients[0]) + x * b - prev_b,
        if VELOCITY { b + x * d - prev_d } else { 0.0 },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lunar_join_keeps_the_preceding_float_on_the_left() {
        let record = |t| record_index(t, -4734072000.0, 345600.0, 27400);
        let join = -43200.0_f64;
        assert_eq!(record(join.next_down()), 13697);
        assert_eq!(record(join), 13698);
        assert_eq!(record(join.next_up()), 13698);
        assert_eq!(record(4735368000.0), 27399);
    }

    #[test]
    fn value_and_slope_include_endpoints() {
        // 1 + 2 T1 + 3 T2 + 4 T3 = 16x³ + 6x² − 10x − 2.
        let coefficients = [1.0, 2.0, 3.0, 4.0].map(f64::to_le_bytes);
        for x in [-1.0, -0.5, 0.0, 0.25, 1.0] {
            let value = ((16.0 * x + 6.0) * x - 10.0) * x - 2.0;
            let slope = (48.0 * x + 12.0) * x - 10.0;
            assert_eq!(chebyshev::<true>(&coefficients, x), (value, slope));
            assert_eq!(chebyshev::<false>(&coefficients, x), (value, 0.0));
        }
    }

    #[test]
    fn rejects_wrong_size_and_digest() {
        for bytes in [&[][..], &vec![0; SIZE][..]] {
            assert!(matches!(De440s::new(bytes), Err(Error::InvalidEphemeris)));
        }
        for bytes in [&[][..], &vec![0; CIVIL_SIZE][..]] {
            assert!(matches!(
                De440s::from_civil_subset(bytes),
                Err(Error::InvalidEphemeris)
            ));
        }
    }
}
