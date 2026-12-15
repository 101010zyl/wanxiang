"""Generate date indices and an optional event audit. See docs/lunisolar.md."""

import argparse
import json
from bisect import bisect_right
from contextlib import closing
from datetime import date, timedelta
from hashlib import file_digest
from importlib.resources import files
from itertools import pairwise
from pathlib import Path

import numpy as np
from skyfield.api import load, load_file
from skyfield.framelib import ecliptic_frame

from generate_terms import DE421_SHA256, FIRST_YEAR, LAST_YEAR, OUTPUT, crossings

DAY = 86400
EPOCH = date(1970, 1, 1)
FIRST = date(FIRST_YEAR, 1, 1)
LAST = date(LAST_YEAR, 12, 31)
# Meeus, Astronomical Algorithms, ch. 49. Only a search seed.
MEAN_NEW_MOON = 2451550.09765
PERIOD = 29.530588853


def require(condition, reason):
    if not np.all(condition):
        raise ValueError(reason)


def new_moons(eph, ts, k):
    """Solve near conjunction. Keep the opposition discontinuity outside the bracket."""
    def elongation(t):
        earth = eph["earth"].at(t)

        def longitude(body):
            apparent = earth.observe(eph[body]).apparent()
            return apparent.frame_latlon(ecliptic_frame)[1].degrees

        return (longitude("moon") - longitude("sun") + 180) % 360 - 180

    guess = ts.tt_jd(MEAN_NEW_MOON, PERIOD * k)
    lo, hi = elongation(guess - 2), elongation(guess + 2)
    require((-90 < lo) & (lo < 0) & (0 < hi) & (hi < 90), "unbracketed conjunction")
    t = guess
    for _ in range(24):
        angle = elongation(t)
        if np.max(abs(angle)) < 1e-8:
            break
        t = t - angle * (PERIOD / 360)
        require(abs(t - guess) < 2, "iteration outside conjunction bracket")
    else:
        raise RuntimeError("conjunction solver did not converge")
    for sign in (-1, 1):
        require(sign * elongation(t + sign * 0.001 / DAY) > 0, "bad crossing direction")
    return t


def events(t):
    """Convert each TT event before rounding, including on leap insertion dates."""
    tt = ((t.whole - 2440587.5) + t.tt_fraction) * DAY
    ut1 = ((t.whole - 2440587.5) + t.ut1_fraction) * DAY
    for instant, historical, utc in zip(tt, ut1, t.utc.T, strict=True):
        y, m, d, h, minute, s = utc
        if y < 1972:
            clock = float(historical)
        else:
            # A leap day has 86,401 physical seconds. Read the actual clock
            # components instead of scaling a UTC quasi-JD by 86,400.
            require(s < 60, "event inside a leap second requires explicit review")
            days = (date(int(y), int(m), int(d)) - EPOCH).days
            clock = float(days * DAY + h * 3600 + minute * 60 + s)
        local = clock + 8 * 3600
        day = EPOCH + timedelta(days=int(local // DAY))
        require(min(local % DAY, DAY - local % DAY) > 0.001, "refine a near-midnight root")
        yield dict(tt=float(instant), clock=clock, date=day.isoformat())


def compute(eph, ts):
    # Include the lunation of the first anchoring solstice and the first
    # conjunction after the final supported day. Validate both anchors below.
    k = np.arange(-1238, 657)  # Dec 1899 through Jan 2053, k=0 in Jan 2000.
    moons = [dict(k=int(i), **event)
             for i, event in zip(k, events(new_moons(eph, ts, k)), strict=True)]
    years = np.repeat(np.arange(FIRST_YEAR, LAST_YEAR + 1), 24)
    ordinals = np.tile(np.arange(24), LAST_YEAR - FIRST_YEAR + 1)
    angles = (285 + 15 * ordinals) % 360
    times = crossings(eph, ts, years, ordinals, angles)
    terms = [dict(longitude=int(a), **event)
             for a, event in zip(angles, events(times), strict=True)]
    # Verify *actual* checked-in seconds, including the earlier UT1 portion.
    stored = [int(value) for line in OUTPUT.read_text().splitlines()
              if line.startswith("        ") for value in line.strip().rstrip(",").split(",")]
    for stamp, term in zip(stored, terms, strict=True):
        day = EPOCH + timedelta(days=(stamp + 28800) // DAY)
        require(day.isoformat() == term["date"], "stored term date changed")
    # The January 2053 major term falls before the next conjunction.
    # Include it when auditing the whole winter month, even beyond LAST.
    padding = crossings(eph, ts, np.array([FIRST_YEAR - 1, LAST_YEAR + 1]),
                        np.array([23, 1]), np.array([270, 300]))
    winter, cold = events(padding)
    major = [dict(longitude=270, **winter), *terms[1::2]]
    if cold["date"] < moons[-1]["date"]:
        major.append(dict(longitude=300, **cold))
    return moons, major


def arrange(moons, major):
    """Assign major terms by civil day, then label each solstice-to-solstice span."""
    days = [date.fromisoformat(m["date"]) for m in moons]
    require(all((b - a).days in (29, 30) for a, b in pairwise(days)), "bad lunation length")
    require(days[0] <= FIRST < LAST < days[-1], "incomplete date range")
    months = [dict(k=m["k"], start=m["date"], terms=[]) for m in moons[:-1]]
    anchors = []
    for term in major:
        i = bisect_right(days, date.fromisoformat(term["date"])) - 1
        require(0 <= i < len(months), "major term outside month data")
        months[i]["terms"].append(term)
        if term["longitude"] == 270:
            anchors.append(i)
    require(anchors[0] == 0 and anchors[-1] == len(months) - 1, "check solstice padding")
    year = FIRST_YEAR - 1
    for a, b in pairwise(anchors):
        require(b - a in (12, 13), "invalid solstice span")
        leap = None
        if b - a == 13:
            leap = next(i for i in range(a, b) if not months[i]["terms"])
        number = 11
        for i in range(a, b):
            if i != a and i != leap:
                number = number % 12 + 1
                if number == 1:
                    year += 1
            months[i].update(year=year, month=number, leap=(i == leap))
        require(number == 10, "invalid month before solstice")
    months[-1].update(year=year, month=11, leap=False)
    return months


def render(months, end):
    # Each supported month has one offset. A final exclusive sentinel gives
    # the true length of the last, partly supported month.
    offsets = [(date.fromisoformat(m["start"]) - FIRST).days for m in months]
    offsets.append((date.fromisoformat(end) - FIRST).days)
    require(offsets[0] == 0 and offsets[-1] < 65536, "check u16 date origin")
    years = []
    for y in range(FIRST_YEAR - 1, LAST_YEAR + 1):
        indices = [i for i, m in enumerate(months) if m["year"] == y]
        first = months[indices[0]]["month"]
        leaps = [months[i]["month"] for i in indices if months[i]["leap"]]
        require(len(leaps) <= 1, "multiple leap months in a year")
        if FIRST_YEAR <= y < LAST_YEAR:
            require(first == 1 and len(indices) == 12 + len(leaps), "incomplete year")
        years.append((indices[0], first, leaps[0] if leaps else 0))
    lines = ["// Generated by tools/generate_lunisolar.py. See docs/lunisolar.md.",
             "", "#[rustfmt::skip]", f"pub(super) static STARTS: [u16; {len(offsets)}] = ["]
    for i in range(0, len(offsets), 12):
        lines.append("    " + ", ".join(map(str, offsets[i:i + 12])) + ",")
    lines += ["];", "", "// Index of first stored month, its number, repeated month (0 if absent).",
              "#[rustfmt::skip]", f"pub(super) static YEARS: [(u16, u8, u8); {len(years)}] = ["]
    for i in range(0, len(years), 5):
        lines.append("    " + ", ".join(map(str, years[i:i + 5])) + ",")
    return "\n".join([*lines, "];", ""])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--audit", type=Path, help="optional directory for JSON Lines")
    args = parser.parse_args()
    path = files("skyfield_data") / "data/de421.bsp"
    with path.open("rb") as stream:
        require(file_digest(stream, "sha256").hexdigest() == DE421_SHA256, "wrong DE421")
    with closing(load_file(str(path))) as eph:
        moons, major = compute(eph, load.timescale(builtin=True))
    months = arrange(moons, major)
    # Drop the solstice month ending exactly at the lower public bound.
    require(months[1]["start"] == FIRST.isoformat(), "revisit the first partial year")
    table = render(months[1:], moons[-1]["date"])
    target = OUTPUT.parent / "lunisolar" / "data.rs"
    target.parent.mkdir(exist_ok=True)
    target.write_text(table, encoding="utf-8", newline="\n")
    if args.audit:
        args.audit.mkdir(parents=True, exist_ok=True)
        for name, rows in (("moons", moons), ("months", months)):
            with (args.audit / f"{name}.jsonl").open("w", encoding="utf-8", newline="\n") as f:
                for row in rows:
                    print(json.dumps(row, allow_nan=False, sort_keys=True), file=f)


if __name__ == "__main__":
    main()
