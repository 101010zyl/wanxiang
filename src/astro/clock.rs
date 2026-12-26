use super::{DateTime, Error, FixedOffset, delta_t_seconds, tt_minus_utc};

pub(super) const TT_RANGE: std::ops::Range<f64> = -3_155_716_800.0..1_672_574_400.0;
const J2000: i64 = 946_728_000;
const UTC_START: i64 = 63_072_000; // 1972-01-01

pub(super) fn to_tt(instant: DateTime<FixedOffset>, correction: f64) -> f64 {
    let whole = (instant.timestamp() - J2000) as f64;
    let fraction = f64::from(instant.timestamp_subsec_nanos()) * 1e-9;
    // Rounding the final nanoseconds up can change the civil second or
    // put an ordinary instant inside a leap-second gap.
    (whole + (correction + fraction)).min((whole + 1. + correction).next_down())
}

fn correction(second: i64) -> Result<f64, Error> {
    if second < UTC_START {
        return Ok(delta_t_seconds(second, 0));
    }
    let utc = DateTime::from_timestamp_secs(second).ok_or(Error::OutOfRange)?;
    tt_minus_utc(utc.date_naive())
}

/// Convert event TT seconds from J2000 to a Greenwich clock at zero offset.
/// Inverts [super::estimate_time] over 1900–2052 TT. Before 1972 the
/// clock approximates UT1. Returns [Error::ClockGap] at the model switch
/// and [Error::LeapSecond] inside a positive leap. Project the returned
/// instant into the desired zone, preserving its offset during a fold.
pub fn clock_from_tt(tt_seconds: f64) -> Result<DateTime<FixedOffset>, Error> {
    if !TT_RANGE.contains(&tt_seconds) {
        return Err(Error::OutOfRange);
    }
    // The correction is negative at the lower bound and positive at the
    // upper one. Search the increasing TT values of whole clock seconds.
    let mut lo = J2000 + TT_RANGE.start as i64;
    let mut hi = J2000 + TT_RANGE.end as i64;
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if (mid - J2000) as f64 + correction(mid)? <= tt_seconds {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let whole = (lo - J2000) as f64;
    let start = correction(lo)?;
    // Historical ΔT is linear within a second. In UTC the old atomic
    // offset applies until the end of that second, even at a leap.
    let end = if lo < UTC_START {
        delta_t_seconds(hi, 0)
    } else {
        start
    };
    if tt_seconds >= whole + 1. + end {
        return Err(if hi == UTC_START {
            Error::ClockGap
        } else {
            Error::LeapSecond
        });
    }
    let nanos = if tt_seconds == whole + start {
        0
    } else {
        let f = ((tt_seconds - whole) - start) / (1. + (end - start));
        (f * 1e9).round().clamp(0., 999_999_999.) as u32
    };
    DateTime::from_timestamp(lo, nanos)
        .map(|utc| utc.fixed_offset())
        .ok_or(Error::OutOfRange)
}
