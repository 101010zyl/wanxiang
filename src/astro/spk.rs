//! Pinned little-endian [DAF] with J2000 [SPK] type 2 segments.
//!
//! [DAF]: https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/daf.html
//! [SPK]: https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/spk.html

use crate::Error;
use sha2::{Digest, Sha256};
use std::borrow::Cow;

const SIZE: usize = 32_726_016;
const SHA256: [u8; 32] = [
    0xc1, 0xc7, 0xfe, 0xea, 0xb8, 0x82, 0x26, 0x3f, 0xc4, 0x93, 0xa9, 0xd5, 0xa5, 0xb2, 0xdd, 0xd7,
    0x1b, 0x54, 0x82, 0x6c, 0xdf, 0x65, 0xd8, 0xd1, 0x7a, 0x76, 0x12, 0x6b, 0x26, 0x0a, 0x49, 0xf2,
];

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

    /// Keep the verified bytes beyond the input buffer's lifetime.
    pub fn into_owned(self) -> De440s<'static> {
        De440s(Cow::Owned(self.0.into_owned()))
    }

    /// Barycentric J2000 position (km) and velocity (km/s) at TDB seconds past J2000.
    pub(super) fn state(&self, target: i32, et: f64) -> Result<[[f64; 3]; 2], Error> {
        self.state_from(target, 0, et)
    }

    /// Stop at an ancestor of the target in the DE440s segment chain.
    pub(super) fn state_from(
        &self,
        mut target: i32,
        origin: i32,
        et: f64,
    ) -> Result<[[f64; 3]; 2], Error> {
        // Record 62 contains three control words and 14 five-word summaries.
        // Each center precedes its satellites, so a backward pass reaches the SSB.
        let first = 61 * 128 + 3;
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
                let (value, derivative) = chebyshev(coefficients, x);
                state[0][axis] += value;
                state[1][axis] += derivative / radius;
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
fn chebyshev(coefficients: &[[u8; 8]], x: f64) -> (f64, f64) {
    let (mut b, mut prev_b, mut d, mut prev_d) = (0.0, 0.0, 0.0, 0.0);
    for &word in coefficients[1..].iter().rev() {
        (d, prev_d) = (2.0 * (b + x * d) - prev_d, d);
        (b, prev_b) = (f64::from_le_bytes(word) + 2.0 * x * b - prev_b, b);
    }
    (
        f64::from_le_bytes(coefficients[0]) + x * b - prev_b,
        b + x * d - prev_d,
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
            assert_eq!(chebyshev(&coefficients, x), (value, slope));
        }
    }

    #[test]
    fn rejects_wrong_size_and_digest() {
        for bytes in [&[][..], &vec![0; SIZE][..]] {
            assert!(matches!(De440s::new(bytes), Err(Error::InvalidEphemeris)));
        }
    }
}
