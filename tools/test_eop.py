"""Synthetic Bulletin A rows, fixed columns as specified by USNO."""
from datetime import date
from hashlib import sha256
import unittest

from eop import orientation


def row(mjd, pm="I", ut="I"):
    return (f"       {mjd}.00 {pm}  0.120733 0.009786  0.136966 0.015902  {ut}-0.4084178\n").encode()


def extract(data, midnight=False):
    return orientation(data, sha256(data).hexdigest(), date(1973, 1, 2), midnight)["iers"]


class Bulletin(unittest.TestCase):
    def test_independent_sources_and_signed_values(self):
        pair = extract(row(41684, ut="P") + row(41685, pm="P"))
        self.assertEqual(pair["today"], dict(mjd=41684, dut1_seconds=-0.4084178,
                         xp_arcsec=.120733, yp_arcsec=.136966, dut1_predicted=True,
                         polar_motion_predicted=False))
        self.assertTrue(pair["tomorrow"]["polar_motion_predicted"])
        self.assertFalse(pair["tomorrow"]["dut1_predicted"])
        self.assertNotIn("tomorrow", extract(row(41684), True))

    def test_missing_bad_or_unpinned_input(self):
        a = row(41684)
        for bad in [a, a+a, a+row(41686), a+row(41685, pm="?"),
                    a.replace(b"I  0.120733", b"I-0.120733 ") + row(41685),
                    a+row(41685)[:60], a+row(41685).replace(b"0.136966", b"     nan")]:
            with self.assertRaises(ValueError):
                extract(bad)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            orientation(a, "0"*64, date(1973, 1, 2), True)
