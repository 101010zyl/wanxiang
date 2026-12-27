use crate::{
    Error,
    astro::{Motion, motion},
};

pub(super) const MAJOR_OFFSETS: [u16; 8] = [0, 60, 90, 120, 180, 240, 270, 300];

/// Instantaneous change of the absolute distance from an exact aspect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AspectPhase {
    /// The two longitudes already form the aspect.
    Exact,
    /// The distance is decreasing.
    Applying,
    /// The distance is increasing.
    Separating,
    /// Relative speed is within 0.00001° per day of zero.
    Unresolved,
}

/// A major longitude aspect between two directions in the same zodiac.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aspect {
    /// 0, 60, 90, 120 or 180 degrees.
    pub angle_deg: u16,
    /// Absolute distance from exactness, in degrees.
    pub orb_deg: f64,
    /// Local trend, with no prediction that the aspect will perfect.
    pub phase: AspectPhase,
}

/// Return a major aspect within the inclusive orb, or `Ok(None)` outside it.
/// Longitudes must be in `[0, 360)`, the orb in `[0, 10]` degrees and
/// the difference of signed longitude rates in degrees per day finite.
pub fn major_aspect(
    a_deg: f64,
    a_rate: f64,
    b_deg: f64,
    b_rate: f64,
    orb_deg: f64,
) -> Result<Option<Aspect>, Error> {
    let (hi, lo, rate) = if a_deg >= b_deg {
        (a_deg, b_deg, a_rate - b_rate)
    } else {
        (b_deg, a_deg, b_rate - a_rate)
    };
    if !(0.0..360.0).contains(&hi)
        || !(0.0..360.0).contains(&lo)
        || !(0.0..=10.0).contains(&orb_deg)
        || !rate.is_finite()
    {
        return Err(Error::InvalidAspect);
    }
    // FastTwoSum for hi + (−lo). Keep a tiny offset that would otherwise
    // disappear when the raw difference rounds to the exact angle.
    let span = hi - lo;
    let tail = (hi - span) - lo;
    for target in MAJOR_OFFSETS.into_iter().chain([360]) {
        let delta = (span - f64::from(target)) + tail;
        if delta.abs() <= orb_deg {
            let phase = if delta == 0.0 {
                AspectPhase::Exact
            } else if motion(rate) == Motion::Unresolved {
                AspectPhase::Unresolved
            } else if delta.is_sign_negative() != rate.is_sign_negative() {
                AspectPhase::Applying
            } else {
                AspectPhase::Separating
            };
            return Ok(Some(Aspect {
                angle_deg: target.min(360 - target),
                orb_deg: delta.abs(),
                phase,
            }));
        }
    }
    Ok(None)
}
