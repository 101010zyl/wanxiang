# Earth orientation from daily IERS samples

Enable `astro` and pass `earth_orientation` the resolved instant and the
samples at the start of that **UTC** date and the next. At exactly 00:00
UTC the second record can be `None`. Use both corrections at the original
instant and pass the same result's `polar_motion` to [`Epoch::observe`](observer.md).

```rust
use wanxiang::{DateTime, astro::{EopSample, Epoch, PolarMotion, earth_orientation}};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let instant = DateTime::parse_from_rfc3339("2016-12-31T12:00:00.5Z")?;
    let today = EopSample {
        mjd: 57753,
        dut1_seconds: -0.4077601,
        polar_motion: PolarMotion { xp_arcsec: 0.081400, yp_arcsec: 0.263094 },
        dut1_predicted: false,
        polar_motion_predicted: false,
    };
    let tomorrow = EopSample {
        mjd: 57754,
        dut1_seconds: 0.5912821,
        polar_motion: PolarMotion { xp_arcsec: 0.080504, yp_arcsec: 0.263145 },
        ..today
    };
    let eop = earth_orientation(instant, today, Some(tomorrow))?;
    let epoch = Epoch::new(instant, eop.dut1_seconds, eop.delta_t_seconds)?;
    assert_eq!(eop.fraction, 0.5);
    assert_eq!(epoch.tt_seconds(), 536457668.684);
    Ok(())
}
```

## Reproduce the inputs

With [the pinned Python dependencies](../tools/requirements.txt) installed,
run `python tools/eop.py 2016-12-31` from the repository root to obtain
the [binding](../bindings/README.md#observations-from-earth) orientation input. For an exact midnight,
use `--midnight` to request one record. This also works at the final
complete sample. The Rust calculation reads no files. Keep the source
digest alongside the samples for replay.
Numeric validation alone cannot authenticate the supplied records.

For a newer [USNO file](https://maia.usno.navy.mil/products/bulletin-a)
retain the bytes locally and record the SHA-256. Pass `--file PATH
--sha256 HEX` together to the same tool. It checks the file digest and
extracts only the requested rows. A series with missing or shifted days,
blank placeholders or missing flags at the requested indices fails.
Use the intersection of the series coverage and the leap schedule below.
Neither the tool nor the bindings fetch updates.

The example and [tests](../tests/eop.rs) use the Bulletin A fields in
`skyfield-data==7.0.0`, file `finals2000A.all`, SHA-256
`d0d9c214fb11f4d1f9418f4075ec4310005f906674a0c4fa3a28232d4d9dd38d`.
The [IERS format](https://maia.usno.navy.mil/ser7/readme.finals2000A)
gives the following one-based columns.

| Field | Columns | Unit or meaning |
| --- | --- | --- |
| `mjd` | 8–15 | Modified Julian Date at 00:00 UTC |
| `xp_arcsec`, `yp_arcsec` | 19–27, 38–46 | Arcseconds along 0° and 90° W |
| `dut1_seconds` | 59–68 | UT1−UTC in seconds |
| `polar_motion_predicted`, `dut1_predicted` | 17, 58 | I for IERS observations, P for predictions |

Complete samples span MJD 41684–61281 (1973-01-02 through 2026-08-29
at 00:00 UTC inclusive). Both fields first carry P at MJD 60909
(2025-08-22). Each output flag is true if either contributing endpoint
is predicted for that field. On August 21 at midnight both flags are
false. One nanosecond later they are true. A prediction remains marked
as such even when the predicted date has passed.

## Leap seconds and coverage

For midnight offsets `A₀` and `A₁` in TAI−UTC seconds, the elapsed
fraction is seconds since UTC midnight divided by `86400 + A₁ − A₀`.
Interpolate both pole coordinates and UT1−TAI linearly in that fraction.
To recover DUT1 before the next midnight, add back `A₀`. Equivalently,
interpolate between today's DUT1 and tomorrow's DUT1 minus `A₁ − A₀`.
Then [TT−UT1](https://www.iers.org/iers/en/service/faqs/thenewiauresolutions/timeargumentforusingiersproducts-104-157)
is `A₀ + 32.184 − DUT1` seconds.

[IERS Bulletin C 52](https://datacenter.iers.org/data/html/bulletinc-052.html)
gives the jump from 36 to 37 seconds in the example. Halfway through
that 86,401-second day, the mean of −0.4077601 and −0.4087179 is
−0.408239 s. Thus ΔT is 68.592239 s and the pole is (0.080952″, 0.2631195″).
The one-second step takes effect at the new midnight. Leap-second labels
return `Error::LeapSecond`. Daily interpolation omits subdaily variations
and cannot remove measurement or prediction errors.

The leap schedule uses `sofars::ts::dat`, conservatively limited here to
1972-01-01 through 2027-01-01 00:00 UTC inclusive per
[Bulletin C 72](https://datacenter.iers.org/data/html/bulletinc-072.html).
Check the schedule and a new bulletin before extending this limit.
For valid civil inputs, missing or mismatched samples and dates outside leap coverage return
`Error::OutsideEop`. All supplied records must match their UTC dates
and have finite pole coordinates within ±10″ and
[DUT1 within ±0.9 s](https://datacenter.iers.org/productMetadata.php?id=16).
For interpolation this DUT1 check also applies just before the next
midnight's step. To use the historical convention before 1972 or the
[offline estimate](astronomy.md#estimate-both-offline), call `estimate_time`
explicitly. It supplies time corrections only.
