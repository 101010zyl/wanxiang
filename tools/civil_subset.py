"""Copy whole JPL DE440s records for 1900–2052 with five days of padding.

See docs/luminaries.md for attribution, format and coverage.
"""

import argparse
from hashlib import sha256
from pathlib import Path
from struct import Struct

ORIGINAL = "c1c7feeab882263fc493a9d5a5b2ddd71b54826cdf65d8d17a76126b260a49f2"
SUBSET = "6d0306da690a606a2d961400fcab7ba613280ac331be0075413e9cff7ba9057d"
SUMMARY = Struct("<dd6i")
DIRECTORY = Struct("<4d")
# TDB seconds from J2000 for [1900-01-01, 2053-01-01) plus five days each side.
START, STOP = -3_156_148_800, 1_673_006_400


def civil_subset(data):
    if len(data) != 32_726_016 or sha256(data).hexdigest() != ORIGINAL:
        raise ValueError("Expected the original JPL de440s.bsp")
    result = bytearray(b"WX440S01") + bytearray(14 * SUMMARY.size)
    for i in range(14):
        # DAF record 62, after three control words. Addresses count words from 1.
        offset = 61 * 1024 + 24 + i * SUMMARY.size
        _, _, body, center, frame, kind, begin, end = SUMMARY.unpack_from(data, offset)
        start, step, width, count = map(int, DIRECTORY.unpack_from(data, end * 8 - DIRECTORY.size))
        first = (START - start) // step
        stop = (STOP - start + step - 1) // step
        assert (frame, kind) == (1, 2) and 0 <= first < stop <= count
        assert (end - begin + 1 - count * width) * 8 == DIRECTORY.size
        left, right = start + first * step, start + stop * step
        address = len(result) // 8 + 1
        result.extend(data[(begin - 1 + first * width) * 8:(begin - 1 + stop * width) * 8])
        result.extend(DIRECTORY.pack(left, step, width, stop - first))
        SUMMARY.pack_into(result, 8 + i * SUMMARY.size, left, right, body, center,
                          frame, kind, address, len(result) // 8)
    if len(result) != 16_660_376 or sha256(result).hexdigest() != SUBSET:
        raise ValueError("Unexpected civil subset")
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    subset = civil_subset(args.original.read_bytes())
    with args.output.open("xb") as output:
        output.write(subset)
