"""Extract an observe orientation from a pinned local finals2000A.all file."""
import argparse
from datetime import date
from hashlib import sha256
from importlib.resources import files
import json
from pathlib import Path
import re

DEFAULT_SHA256 = "d0d9c214fb11f4d1f9418f4075ec4310005f906674a0c4fa3a28232d4d9dd38d"
MJD_ZERO = date(1858, 11, 17)
# Last midnight with known leap history in astro::earth_orientation.
LAST = 61406


def sample(line, mjd):
    # Bulletin A fields only. See USNO ser7/readme.finals2000A.
    if len(line) < 68 or line[7:15] != f"{mjd:5d}.00":
        raise ValueError(f"missing or misaligned record for MJD {mjd}")
    if line[16] not in "IP" or line[57] not in "IP":
        raise ValueError(f"missing data or invalid flags at MJD {mjd}")
    # Require the sign column inside each field. A shifted minus must not disappear.
    x, y, dut1 = line[18:27], line[37:46], line[58:68]
    if (not all(re.fullmatch(r"[ +-][0-9]\.[0-9]{6}", v) for v in (x, y))
            or not re.fullmatch(r"[ +-][0-9]\.[0-9]{7}", dut1)
            or line[17] != " " or line[36] != " "):
        raise ValueError(f"malformed Bulletin A fields at MJD {mjd}")
    x, y, dut1 = float(x), float(y), float(dut1)
    if not (abs(x) <= 10 and abs(y) <= 10 and abs(dut1) <= .9):
        raise ValueError(f"invalid values at MJD {mjd}")
    return dict(mjd=mjd, dut1_seconds=dut1, xp_arcsec=x, yp_arcsec=y,
                dut1_predicted=line[57] == "P", polar_motion_predicted=line[16] == "P")


def orientation(data, digest, day, midnight=False):
    if sha256(data).hexdigest() != digest:
        raise ValueError("unexpected finals2000A.all SHA-256")
    mjd = (day - MJD_ZERO).days
    last = mjd if midnight else mjd + 1
    if mjd < 41317 or last > LAST:
        raise ValueError("outside leap coverage")
    lines = data.decode("ascii").splitlines()
    # finals2000A.all starts at 1973-01-02 and has one row per UTC day.
    i = mjd - 41684
    if i < 0 or last - 41684 >= len(lines):
        raise ValueError("outside file coverage")
    records = dict(source_sha256=digest, today=sample(lines[i], mjd))
    if not midnight:
        records["tomorrow"] = sample(lines[i+1], mjd+1)
    return {"iers": records}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("utc_date", type=date.fromisoformat)
    parser.add_argument("--midnight", action="store_true", help="only the sample at 00:00:00 UTC")
    parser.add_argument("--file", type=Path, help="local finals2000A.all with a known SHA-256")
    parser.add_argument("--sha256")
    args = parser.parse_args()
    if (args.file is None) != (args.sha256 is None):
        parser.error("supply --file and --sha256 together")
    path = args.file or files("skyfield_data") / "data" / "finals2000A.all"
    try:
        result = orientation(path.read_bytes(), args.sha256 if args.file else DEFAULT_SHA256,
                             args.utc_date, args.midnight)
    except (OSError, ValueError) as exc:
        parser.error(str(exc))
    print(json.dumps(result, allow_nan=False))
