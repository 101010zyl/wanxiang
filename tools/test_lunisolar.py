"""Regeneration checks. Run with python -m unittest discover -s tools."""

import unittest
from contextlib import closing
from importlib.resources import files

from skyfield.api import load, load_file

from generate_lunisolar import arrange, compute


class CalendarEvents(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with closing(load_file(str(files("skyfield_data") / "data/de421.bsp"))) as eph:
            cls.moons, cls.major = compute(eph, load.timescale(builtin=True))
        cls.months = arrange(cls.moons, cls.major)

    def test_double_conjunction_and_leap_insertion(self):
        # NASA phases1901.html lists June 1 and 30. IERS Leap_Second.dat
        # increases TAI-UTC from 26 to 27 on 1992-07-01.
        events = {m["k"]: m for m in self.moons}
        self.assertEqual([events[k]["date"] for k in (-94, -93)], ["1992-06-01", "1992-06-30"])
        for k, offset in [(-94, 26), (-93, 26), (-92, 27)]:
            m = events[k]
            self.assertAlmostEqual(m["tt"] - m["clock"], 32.184 + offset, places=5)

    def test_date_ownership_and_order_independence(self):
        # Moving a principal term across a conjunction within the same
        # calendar date must preserve its owner and all month labels.
        original = {m["date"]: m["clock"] for m in self.moons}
        moved = []
        directions = set()
        for term in self.major:
            if term["date"] in original:
                clock = original[term["date"]]
                earlier = term["clock"] < clock
                directions.add(earlier)
                term = dict(term, clock=clock + (1 if earlier else -1))
            moved.append(term)
        self.assertEqual(directions, {False, True})
        def labels(months):
            return [(m["year"], m["month"], m["leap"], [t["longitude"] for t in m["terms"]])
                    for m in months]
        self.assertEqual(labels(self.months), labels(arrange(self.moons, moved)))
        jan = next(m for m in self.months if m["start"] == "2034-01-20")
        self.assertLess(jan["terms"][0]["clock"], original[jan["start"]])
        self.assertEqual([t["longitude"] for t in jan["terms"]], [300, 330])

    def test_partition_including_the_last_padded_term(self):
        self.assertEqual(len(self.moons), 1895)
        self.assertEqual([t for m in self.months for t in m["terms"]], self.major)
        self.assertEqual([t["date"] for t in self.months[-1]["terms"]],
                         ["2052-12-21", "2053-01-19"])
        for a, b in zip(self.moons, self.moons[1:]):
            self.assertLess(a["tt"], b["tt"])
            self.assertEqual(b["k"], a["k"] + 1)
