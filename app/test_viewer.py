"""Browser checks against the generated offline file. See README.md."""
from pathlib import Path
from hashlib import sha256
import json
import os
import unittest

from playwright.sync_api import sync_playwright

FILE = Path(__file__).resolve().parents[1] / "bindings/target/Wanxiang.html"


class Viewer(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        pw = sync_playwright().start()
        cls.addClassCleanup(pw.stop)
        cls.browser = pw.chromium.launch(executable_path=os.environ.get("CHROMIUM"))
        cls.addClassCleanup(cls.browser.close)

    def setUp(self):
        self.page = self.browser.new_page(offline=True, timezone_id="America/Los_Angeles")
        self.addCleanup(self.page.close)
        self.page.set_default_timeout(3500)
        self.failures = []
        self.page.on("pageerror", lambda err: self.failures.append(str(err)))
        self.page.on("request", lambda req: self.failures.append(req.url)
                     if req.url.startswith(("http:", "https:")) else None)
        self.page.goto(FILE.as_uri(), timeout=15000)
        self.page.locator("#report").wait_for()

    def tearDown(self):
        self.assertEqual(self.failures, [])

    def text(self, selector):
        return self.page.locator(selector).inner_text()

    def submit(self):
        self.page.locator("form:visible .submit").click()

    def test_astronomy_notice(self):
        notice = (FILE.parents[1] / "NOTICE-SOFARS.txt").read_text(encoding="utf-8")
        self.assertIn(notice, self.page.locator("footer pre").text_content())

    def test_chart(self):
        self.assertEqual(self.page.locator(".large strong").all_text_contents(), list("丙庚戊丙申子辰辰"))
        self.assertEqual(self.page.locator(".hits li").count(), 3)
        self.assertEqual(self.page.locator(".luck").count(), 0)
        self.page.click("[name=luck][value=manual]")
        self.submit()
        self.assertEqual(self.text(".luck b >> nth=0"), "辛丑")
        self.assertIn("2024-12-31", self.text(".luck"))
        self.page.locator("#chart summary").click()
        self.page.select_option("[name=earth_growth]", "water")
        self.assertFalse(self.page.is_visible("#report"))
        self.submit()
        self.assertEqual(self.text("tr:has-text('星运') td >> nth=2"), "墓")
        self.page.click('[name=luck][value=""]')
        self.submit()
        self.assertEqual(self.page.locator(".luck").count(), 0)
        self.page.click("#example")
        self.assertFalse(self.page.is_visible("#manual"))
        self.assertEqual(self.page.locator(".luck").count(), 0)

    def test_direction_controls(self):
        p = self.page
        for year, expected in [(2016, ("顺排", "逆排")), (2017, ("逆排", "顺排"))]:
            p.fill("#chart [name=date]", f"{year}-12-12")
            grids = []
            for sex, direction in zip(("male", "female"), expected):
                p.click(f"[name=luck][value={sex}]")
                self.assertFalse(p.is_visible("#manual"))
                self.submit()
                grids.append(self.text("table"))
                self.assertIn(direction, self.text(".luck h3"))
                if year == 2016:
                    first = self.text(".luck li >> nth=0")
                    self.assertIn("2024-12-31" if sex == "male" else "2018-09-18", first)
            self.assertEqual(*grids)
        p.click("[name=luck][value=manual]")
        self.assertTrue(p.is_visible("#manual"))
        p.select_option("[name=direction]", "reverse")
        self.submit()
        self.assertIn("逆排", self.text(".luck h3"))
        self.assertEqual(p.locator(".luck li").count(), 8)
        self.assertIn("手动", self.text(".luck h3"))

    def star_positions(self):
        return self.page.evaluate("""() => Object.fromEntries(Array.from(
          document.querySelectorAll('[data-star]'),
          s => [s.dataset.star, s.closest('.palace').dataset.branch]))""")

    def test_limits_leave_natal_stars_fixed(self):
        p = self.page
        p.click("nav [value=ziwei]")
        p.fill("#ziwei [name=date]", "1984-02-02")
        self.submit()
        natal = self.text(".board")
        placements = self.star_positions()
        self.assertEqual(p.locator(".ages").count(), 0)
        for sex, second, minor in (("male", ".parents", 5), ("female", ".siblings", 9)):
            p.click(f"[name=limits][value={sex}]")
            self.submit()
            self.assertEqual(p.locator(".ages").count(), 12)
            self.assertIn("大限 6–15", self.text(".life .ages"))
            self.assertIn(f"小限 {minor} 起", self.text(".life .ages"))
            self.assertIn("大限 16–25", self.text(second + " .ages"))
            self.assertEqual(self.star_positions(), placements)
        p.click('[name=limits][value=""]')
        self.submit()
        self.assertEqual(self.text(".board"), natal)

    def test_clock_and_recovery(self):
        p = self.page
        p.fill("[name=zone]", "America/Chicago")
        p.fill("#chart [name=date]", "2024-11-03")
        p.fill("[name=time]", "01:30")
        self.submit()
        self.assertIn("两次", self.text("#status"))
        self.assertFalse(p.is_visible("#report"))
        self.assertEqual(p.locator("#result table").count(), 0)
        p.fill("[name=zone]", "-05:00")
        self.submit()
        self.assertIn("UTC−05:00", self.text("#subtitle"))
        p.fill("[name=zone]", "America/Chicago")
        p.fill("#chart [name=date]", "2024-03-10")
        p.fill("[name=time]", "02:30")
        self.submit()
        self.assertIn("跳过", self.text("#status"))
        p.fill("[name=zone]", "+24:00")
        self.submit()
        self.assertIn("偏移", self.text("#status"))
        p.click("#example")
        p.fill("#chart [name=date]", "2024-02-04")
        p.fill("[name=time]", "16:30")
        p.select_option("[name=clock]", "apparent")
        self.assertTrue(p.is_visible("[name=lon]"))
        self.submit()
        self.assertIn("真太阳时", self.text("#subtitle"))
        self.assertEqual(p.locator(".large strong").all_text_contents(), list("甲丙戊庚辰寅戌申"))
        p.click("#example")
        self.assertFalse(p.is_visible("[name=lon]"))

    def test_unknown_offset_is_distinct_from_utc(self):
        for tab in ("chart", "axes"):
            self.page.click(f"nav [value={tab}]")
            field = f"#{tab} [name=zone]"
            for unknown in ("-00:00", "−00:00", "-00:00:00"):
                self.page.fill(field, unknown)
                self.submit()
                self.assertIn("偏移未知", self.text("#status"))
                self.assertFalse(self.page.is_visible("#report"))
            for known in ("+00:00", "−00:00:01"):
                self.page.fill(field, known)
                self.submit()
                self.assertIn("UTC" + known, self.text("#subtitle"))

    def test_lichun_warning_and_year_change(self):
        # The public 2024 table gives Unix second 1707035228.
        p = self.page
        p.fill("#chart [name=date]", "2024-02-04")
        for label, year in (("16:27:07", "癸"), ("16:27:08", "甲")):
            p.fill("[name=time]", label)
            self.submit()
            self.assertIn("年柱和月柱", self.text(".notice"))
            self.assertEqual(self.text(".large strong >> nth=0"), year)
        p.fill("[name=time]", "16:28:09")
        self.submit()
        self.assertEqual(p.locator(".notice").count(), 0)

    def test_axes(self):
        p = self.page
        p.click("nav [value=axes]")
        self.assertIn("2000-01-01 20:00:00", self.text("#subtitle"))
        self.assertIn("UTC+08:00", self.text("#subtitle"))
        # docs/astronomy.md intersections at θ ≈ 280.45856° + 121.5°, φ = 31.2°.
        # Subtract 23.85322° for Lahiri, then divide each circle into 30° signs.
        self.assertEqual(p.locator(".axes strong").all_text_contents(),
                         ["狮子座", "巨蟹座", "水瓶座", "摩羯座", "金牛座", "白羊座", "天蝎座", "天秤座"])
        self.assertIn("18.962°", self.text(".axes tr:first-child td:first-of-type"))
        self.assertIn("黄经 115.109°", self.text(".axes tr:first-child td:last-child"))
        self.assertIn("23.853°", self.text(".origins"))
        self.assertIn("UT1 − UTC", self.text("#rules"))
        self.assertIn("ΔT", self.text("#rules"))
        # The tropical MC crosses 0° where θ = 360°, near longitude 79.54144°.
        for lon, sign, degrees in (("79.5413", "双鱼座", "29.999°"), ("79.5415", "白羊座", "0.000°")):
            p.fill("#axes [name=longitude]", lon)
            self.submit()
            mc = self.text("tbody tr:has-text('MC') td:first-of-type")
            self.assertIn(sign, mc)
            self.assertIn(degrees, mc)

    def test_luminaries(self):
        p = self.page
        p.click("nav [value=axes]")
        # EPV00 / Moon98 at J2000 noon UTC. By docs/nakshatra.md the last
        # quarter of Swati runs from 196°40′ up to 200° sidereal.
        self.assertEqual(p.locator(".luminaries td small").all_text_contents(),
                         ["黄经 280.368°", "黄经 256.515°", "黄经 223.323°", "黄经 199.470°"])
        self.assertEqual(p.locator(".luminaries strong").all_text_contents(),
                         ["摩羯座", "射手座", "天蝎座", "天秤座"])
        self.assertIn("第 15 宿 Swati · 第 4 足", self.text(".nakshatra"))
        self.assertIn("EPV00 / Moon98", self.text(".ephemeris"))
        bodies = p.locator(".luminaries td").all_text_contents()
        p.fill("#axes [name=longitude]", "")
        self.submit()
        self.assertIn("同时填写", self.text("#status"))
        p.fill("#axes [name=latitude]", "")
        p.fill("#axes [name=zone]", "+00:00")
        p.fill("#axes [name=time]", "12:00")
        self.submit()
        self.assertEqual(p.locator(".luminaries td").all_text_contents(), bodies)
        self.assertEqual(p.locator(".axes").count(), 0)
        self.assertNotIn("上升", self.text("#report"))
        self.assertNotIn("东经", self.text("#subtitle"))
        p.fill("#axes [name=time]", "14:00")
        self.submit()
        self.assertIn("第 16 宿 Vishakha · 第 1 足", self.text(".nakshatra"))
        p.fill("#axes [name=date]", "1900-01-01")
        p.fill("#axes [name=time]", "00:00")
        p.fill("#axes [name=zone]", "+14:00")
        self.submit()
        self.assertIn("覆盖范围", self.text("#status"))

    def test_moon_near_nakshatra_boundary(self):
        p = self.page
        p.click("nav [value=axes]")
        self.assertEqual(p.locator(".notice").count(), 0)
        p.fill("#axes [name=date]", "2024-01-12")
        p.fill("#axes [name=time]", "09:48:26")
        p.fill("#axes [name=zone]", "+00:00")
        self.submit()
        # Shravana starts at 21 × 13°20′. Moon98 puts the Moon at
        # 279.9995467°, about 1.63″ before it. DE440s puts it just after.
        self.assertIn("Uttara Ashadha · 第 4 足", self.text(".nakshatra"))
        self.assertIn("1.63″", self.text(".notice"))
        self.assertIn("20″", self.text(".notice"))

    def test_ephemeris_selection(self):
        p = self.page
        p.click("nav [value=axes]")
        model = "#axes [name=ephemeris]"
        file = "#axes input[type=file]"
        p.select_option(model, "de440s")
        self.submit()
        self.assertIn("请先选择", self.text("#status"))
        p.set_input_files(file, {"name": "de440s.bsp", "mimeType": "application/octet-stream", "buffer": b"bad"})
        self.submit()
        self.assertIn("校验失败", self.text("#status"))
        self.assertFalse(p.is_visible("#report"))
        p.select_option(model, "builtin")
        self.submit()
        self.assertIn("Moon98", self.text(".ephemeris"))
        p.select_option(model, "de440s")
        self.assertEqual(p.input_value(file), "")
        # A delayed read cannot replace a newer report, even with an error.
        p.locator(file).evaluate("""field => {
            const files = new DataTransfer();
            files.items.add(new File([new ArrayBuffer(32726016)], 'sample.bsp'));
            field.files = files.files;
            File.prototype.arrayBuffer = () => new Promise(resolve => window.finish = resolve);
        }""")
        self.submit()
        self.assertIn("读取", self.text("#status"))
        p.click("#example")
        p.evaluate("window.finish(null)")
        self.assertEqual(p.input_value(file), "")
        self.assertIn("Moon98", self.text(".ephemeris"))
        self.assertTrue(p.is_visible("#report"))

    @unittest.skipUnless(os.environ.get("DE440S"), "set DE440S to the local JPL kernel")
    def test_de440s_bodies_and_motion(self):
        p = self.page
        p.click("nav [value=axes]")
        axes = self.text(".axes")
        p.select_option("#axes [name=ephemeris]", "de440s")
        p.set_input_files("#axes [name=kernel]", os.environ["DE440S"])
        self.submit()
        p.locator(".planets").wait_for(timeout=15000)
        self.assertIn("DE440s", self.text(".ephemeris"))
        self.assertEqual(self.text(".axes"), axes)
        self.assertIn("Swati · 第 4 足", self.text(".nakshatra"))
        rows = p.locator("tr[data-naif]")
        self.assertEqual(rows.evaluate_all("rs => rs.map(r => +r.dataset.naif)"),
                         [10, 301, 199, 299, 4, 5, 6, 7, 8, 9])
        self.assertEqual(rows.locator("th span").all_text_contents(), ["天体中心"] * 4 + ["系统质心"] * 6)
        self.assertEqual(rows.locator(".motion").count(), 20)
        # Skyfield DE440s, docs/luminaries.md, target 6 at noon UTC.
        # Central difference at ±60 s gives −0.019945°/day tropical.
        saturn = p.locator('[data-naif="6"]')
        self.assertIn("土星", saturn.inner_text())
        self.assertIn("−2.4449°", saturn.inner_text())
        self.assertIn("黄经 40.395°", saturn.inner_text())
        self.assertEqual(saturn.locator(".motion").all_text_contents(),
                         ["逆行 −0.019945°/日", "逆行 −0.019985°/日"])
        for width in (320, 390, 768, 1280):
            p.set_viewport_size({"width": width, "height": 820})
            self.assertLessEqual(p.evaluate("document.body.scrollWidth"), width)
            self.assertTrue(rows.locator("td, th").evaluate_all(
                "cells => cells.every(c => c.scrollWidth <= c.clientWidth)"))
        p.emulate_media(media="print")
        self.assertEqual(p.locator(".motion:visible").count(), 20)
        self.assertFalse(p.is_visible("aside"))
        p.emulate_media(media="screen")

        before = rows.all_text_contents()
        for field, value in (("longitude", ""), ("latitude", ""), ("zone", "+00:00"), ("time", "12:00")):
            p.fill(f"#axes [name={field}]", value)
        self.submit()
        self.assertEqual(p.locator(".axes").count(), 0)
        self.assertEqual(rows.all_text_contents(), before)
        # The same difference crosses zero on Jan 12. Subtracting the
        # changing Lahiri offset shifts the sidereal station later.
        p.fill("#axes [name=date]", "2000-01-12")
        for time, directions in [("04:59:09", ["待定", "逆行"]), ("05:14:28", ["顺行", "待定"])]:
            p.fill("#axes [name=time]", time)
            self.submit()
            rates = saturn.locator(".motion").all_text_contents()
            self.assertEqual([r.split()[0] for r in rates], directions)
            self.assertIn("土星", self.text(".notice"))
        # Only the second unrounded rate exceeds the threshold.
        for time, label in [("05:06:48", "待定 +0.000010"), ("05:06:49", "顺行 >+0.000010")]:
            p.fill("#axes [name=time]", time)
            self.submit()
            self.assertEqual(saturn.locator(".motion").first.inner_text(), label + "°/日")
        # Same Skyfield calculation for 199 and 10 during Mercury's transit
        # gives an angular separation of about 0.021°.
        p.fill("#axes [name=date]", "2019-11-11")
        p.fill("#axes [name=time]", "15:20")
        self.submit()
        self.assertIn("水星", self.text(".notice"))
        self.assertIn("日面", self.text(".notice"))
        # Mercury moves east more slowly than the Lahiri origin (about
        # +0.000066°/day from docs/astronomy.md at ±60 s).
        p.fill("#axes [name=date]", "2024-04-01")
        p.fill("#axes [name=time]", "22:14")
        self.submit()
        self.assertEqual(p.locator('[data-naif="199"] .motion').all_text_contents(),
                         ["顺行 +0.000041°/日", "逆行 −0.000025°/日"])
        self.assertEqual(p.locator(".notice").count(), 0)
        p.select_option("#axes [name=ephemeris]", "builtin")
        self.submit()
        self.assertEqual(p.locator(".motion, .planets, .notice").count(), 0)
        self.assertIn("Moon98", self.text(".ephemeris"))

    def test_visiting_natal_without_a_file_keeps_builtin_comparison(self):
        p = self.page
        p.click("nav [value=axes]")
        for mode in ("western", "indian", "compare"):
            p.select_option("#axes [name=mode]", mode)
        self.assertEqual(p.input_value("#axes [name=ephemeris]"), "builtin")
        self.submit()
        self.assertIn("Moon98", self.text(".ephemeris"))

    def test_search_fields_and_limits(self):
        p = self.page
        p.click("nav [value=axes]")
        mode = "#axes [name=mode]"
        p.fill("#axes [name=time]", "00:10")
        p.select_option(mode, "sensitivity")
        self.assertEqual(p.input_value("[name=start]"), "1999-12-31T23:40")
        for day, time, key in [("1900-01-01","00:00","start"), ("2052-12-31","23:59:59","end")]:
            p.select_option(mode, "compare")
            p.fill("#axes [name=date]", day)
            p.fill("#axes [name=time]", time)
            p.select_option(mode, "sensitivity")
            self.assertEqual(p.input_value(f"[name={key}]"), day + "T" + time)
            self.assertTrue(p.locator("#axes").evaluate("f => f.checkValidity()"))
        p.click("#example")
        p.select_option(mode, "sensitivity")
        self.assertTrue(p.is_disabled("#axes [name=time]"))
        self.assertTrue(p.is_disabled("[name=aspect_orb_deg]"))
        p.select_option(mode, "timeline")
        self.assertTrue(p.is_disabled("#axes [name=latitude]"))
        self.assertTrue(p.is_disabled("[name=house_system]"))
        self.assertEqual(p.input_value("[name=moving]"), "199")
        self.submit()
        self.assertIn("请先选择", self.text("#status"))
        # Validate the clock and interval before handing any work to WASM.
        p.locator("#axes [name=kernel]").evaluate("""field => {
            const files = new DataTransfer();
            files.items.add(new File([new ArrayBuffer(32726016)], 'test.bsp'));
            field.files = files.files;
        }""")
        p.fill("#axes [name=zone]", "America/New_York")
        for start, error in [("2024-03-10T02:30", "跳过"), ("2024-11-03T01:30", "两次"),
                             ("2024-06-01T00:00", "晚于"), ("2022-01-01T00:00", "366 天")]:
            p.fill("[name=start]", start)
            self.submit()
            self.assertIn(error, self.text("#status"))
            if error == "两次":
                self.assertIn("出生时间和两个端点", self.text("#status"))
        p.select_option(mode, "sensitivity")
        p.fill("#axes [name=latitude]", "66.001")
        self.submit()
        self.assertIn("66°", self.text("#status"))
        p.fill("[name=end]", "2000-01-02T19:31")
        self.submit()
        self.assertIn("24 小时", self.text("#status"))
        p.select_option(mode, "timeline")
        self.assertEqual(p.input_value("[name=start]"), "2022-01-01T00:00")
        p.click("#example")
        p.select_option(mode, "timeline")
        self.assertEqual(p.input_value("[name=start]"), "2024-03-01T00:00")

    def search(self, mode, **fields):
        p = self.page
        if not p.is_visible("#axes"):
            p.click("nav [value=axes]")
        p.select_option("#axes [name=mode]", mode)
        for name, value in fields.items():
            field = p.locator(f"#axes [name={name}]")
            if name in ("moving", "year", "house_system"):
                field.select_option(value)
            else:
                field.fill(value)
        if not p.input_value("#axes [name=kernel]"):
            p.set_input_files("#axes [name=kernel]", os.environ["DE440S"])
        self.submit()
        p.locator("#events").wait_for(timeout=30000)
        times = p.locator("#events tbody tr").evaluate_all("rows => rows.map(r => +r.dataset.tt)")
        self.assertEqual(times, sorted(times))
        return times

    def download_search(self, mode):
        with self.page.expect_download() as event:
            self.page.click("#save")
        saved = json.loads(event.value.path().read_bytes())
        self.assertEqual(set(saved), {"schema", "wasm_sha256", "calculations"})
        self.assertEqual(saved["schema"], f"wanxiang.{mode}.v1")
        wasm = FILE.parent / "web/wanxiang_bindings_bg.wasm"
        self.assertEqual(saved["wasm_sha256"], sha256(wasm.read_bytes()).hexdigest())
        return {next(iter(c["request"])):c["result"] for c in saved["calculations"]}

    @unittest.skipUnless(os.environ.get("DE440S"), "set DE440S to the local JPL kernel")
    def test_period_start_owns_exact_second(self):
        # Synthetic DE440s case. The Sun subperiod starts exactly 167135405 s
        # after birth. The 1992 and 1997 UTC offsets from TT differ by 4 s.
        fields = dict(date="1992-01-04", time="01:53:36", zone="+00:00", year="gregorian")
        edge = "1997-04-21T12:23:37"
        self.search("timeline", **fields, start="1997-04-21T12:23:36", end=edge)
        rows = self.page.locator('#events [data-group=dasha]')
        self.assertEqual(rows.count(), 0)
        self.search("timeline", **fields, start=edge, end="1997-04-21T12:23:38")
        self.assertEqual(rows.count(), 1)
        self.assertIn("12:23:37.000", rows.inner_text())
        self.assertIn("太阳分运", rows.inner_text())
        self.assertIn("12:23:37.000", self.text(".periods"))

    @unittest.skipUnless(os.environ.get("DE440S"), "set DE440S to the local JPL kernel")
    def test_mercury_passes_and_periods(self):
        p = self.page
        self.search("timeline")
        p.click('[data-filter="indian"]')
        rows = p.locator("#events tbody tr:visible").all_inner_texts()
        # A passage at 0° enters Aries in increasing longitude and Pisces on the return.
        passes = [r for r in rows if "进入" in r]
        self.assertEqual([r.split("进入")[1][:2] for r in passes], ["双鱼","白羊","双鱼","白羊","金牛"])
        self.assertIn("逆行", passes[2])
        self.assertEqual(len([r for r in rows if "驻点" in r]), 2)
        p.click('[data-filter="return"]')
        self.assertTrue(p.is_visible("#empty-events"))
        result = self.download_search("timeline")
        self.assertGreater(len(result["western_transits"]["events"]), 0)
        self.assertEqual(len(result["indian_events"]["stations"]), 2)
        self.assertNotIn("lahiri_events", result)
        self.assertEqual(p.locator(".periods details").count(), 9)
        self.assertEqual(p.locator(".periods tr:has(td)").count(), 81)
        self.assertIn("超出日期范围", p.locator(".periods").text_content())
        # The first change is the end of the remaining Rahu period, determined
        # by the fraction of Swati left at birth. Compare with the raw offsets.
        for year in ("gregorian", "days_360"):
            self.search("timeline", start="2000-09-01T00:00", end="2000-10-01T00:00", year=year)
            result = self.download_search("timeline")
            change = p.locator('#events [data-group=dasha]')
            self.assertEqual(change.count(), 1)
            self.assertIn("木星大运 · 木星分运", change.inner_text())
            first = result["vimshottari"]["mahadashas"][0]
            self.assertEqual(float(change.get_attribute("data-tt")), 64.184 + first["end_us"]/1e6)
            self.assertIn("09-18" if year == "gregorian" else "09-15", change.inner_text())
        for width in (320, 390, 768, 1280):
            p.set_viewport_size({"width":width, "height":820})
            self.assertLessEqual(p.evaluate("document.body.scrollWidth"), width)
        p.emulate_media(media="print")
        self.assertEqual(p.locator(".event-scroll").evaluate("e => getComputedStyle(e).maxHeight"), "none")

    @unittest.skipUnless(os.environ.get("DE440S"), "set DE440S to the local JPL kernel")
    def test_returns_fold_and_cancel(self):
        p = self.page
        times = self.search("timeline", zone="+00:00", time="12:00", moving="10",
                            start="2024-01-01T00:00", end="2025-01-01T00:00")
        result = self.download_search("timeline")
        # Return times coincide with moving Sun conjunct natal Sun.
        returns = [r["tt_seconds"] for r in result["solar_returns"]["events"]]
        self.assertEqual(len(returns), 2)
        self.assertEqual([times.count(t) for t in returns], [1,1])
        self.assertEqual(p.locator('#events [data-group="return"]').count(), 2)
        p.select_option("[name=moving]", "all")
        self.submit()
        p.click("#stop")
        self.assertIn("取消", self.text("#status"))
        self.assertFalse(p.is_visible("#save"))
        # The second 01:00 is later in TT even with a smaller seconds field.
        self.search("timeline", date="2000-08-07", time="06:22", zone="America/New_York", moving="301",
                    start="2024-11-03T00:00", end="2024-11-03T02:00")
        rows = p.locator('#events [data-group="western"]').all_inner_texts()
        self.assertEqual(len(rows), 3)
        self.assertIn("01:00:48", rows[0])
        self.assertIn("UTC−04:00", rows[0])
        self.assertIn("月亮进入射手座", rows[1])
        self.assertIn("01:00:19", rows[2])
        self.assertIn("UTC−05:00", rows[2])

    @unittest.skipUnless(os.environ.get("DE440S"), "set DE440S to the local JPL kernel")
    def test_short_house_reversal_and_clipping(self):
        p = self.page
        # At the equinox the Sun enters Aries just before the ascendant.
        # Moving only the Sun advances its whole-sign house, then the horizon catches up.
        times = self.search("sensitivity", zone="+00:00", longitude="45.23744609", latitude="66",
                            start="2024-03-20T03:06", end="2024-03-20T03:07")
        changes = self.download_search("sensitivity")["birth_changes"]["changes"]
        self.assertEqual(times, [c["tt_seconds"] for c in changes])
        houses = [c for c in changes if c["naif"] == 10 and c["kind"] == "house"]
        self.assertEqual([(c["before"],c["after"]) for c in houses], [(1,2),(2,1)])
        self.assertAlmostEqual(houses[1]["tt_seconds"] - houses[0]["tt_seconds"], 4, delta=0.01)
        self.assertEqual(times.count(houses[1]["tt_seconds"]), 11)
        self.search("sensitivity", zone="+14:00", start="1900-01-01T13:58", end="1900-01-01T14:02")
        self.assertIn("超出部分", self.text("#result"))
        p.fill("#axes [name=end]", "1900-01-01T13:59")
        self.submit()
        self.assertIn("整个区间", self.text("#status"))
        self.assertFalse(p.is_visible("#save"))

    def test_natal_inputs_and_reset(self):
        p = self.page
        p.click("nav [value=axes]")
        p.select_option("#axes [name=mode]", "western")
        self.assertTrue(p.is_visible("#western-options"))
        self.assertFalse(p.is_visible("#indian-options"))
        self.submit()
        self.assertIn("请先选择", self.text("#status"))
        p.fill("#axes [name=longitude]", "")
        p.fill("#axes [name=aspect_orb_deg]", "10.1")
        self.assertEqual(p.locator("#axes :invalid").evaluate_all(
            "xs => xs.filter(x => x.name).map(x => x.name)"), ["longitude", "aspect_orb_deg"])
        p.select_option("#axes [name=mode]", "indian")
        self.assertTrue(p.is_visible("#indian-options"))
        self.assertTrue(p.is_disabled("#axes [name=aspect_orb_deg]"))
        self.assertFalse(p.is_visible("#save"))
        p.click("#example")
        self.assertIn("Moon98", self.text(".ephemeris"))
        self.assertFalse(p.is_visible("#kernel"))

    def download_chart(self):
        with self.page.expect_download() as event:
            self.page.click("#save")
        record = json.loads(event.value.path().read_bytes())
        self.assertEqual(set(record), {"schema", "wasm_sha256", "request", "result"})
        self.assertEqual(record["schema"], "wanxiang.natal.v1")
        wasm = FILE.parent / "web/wanxiang_bindings_bg.wasm"
        self.assertEqual(record["wasm_sha256"], sha256(wasm.read_bytes()).hexdigest())
        return record

    def check_natal_layout(self):
        p = self.page
        for width in (320, 390, 768, 1280):
            p.set_viewport_size({"width":width, "height":820})
            self.assertLessEqual(p.evaluate("document.body.scrollWidth"), width)
            self.assertTrue(p.locator(".natal td,.natal th").evaluate_all(
                "cells => cells.every(c => c.scrollWidth <= c.clientWidth + 1)"))
        p.emulate_media(media="print")
        self.assertFalse(p.is_visible("#save"))
        self.assertTrue(p.is_visible(".placements"))
        p.emulate_media(media="screen")

    @unittest.skipUnless(os.environ.get("DE440S"), "set DE440S to the local JPL kernel")
    def test_western_wheel_houses_and_aspects(self):
        p = self.page
        p.click("nav [value=axes]")
        p.select_option("#axes [name=mode]", "western")
        p.set_input_files("#axes [name=kernel]", os.environ["DE440S"])
        for system, expected in [("whole_sign", [6,4]), ("equal", [5,3]), ("placidus", [5,3])]:
            p.select_option("#axes [name=house_system]", system)
            self.submit()
            p.locator(".wheel").wait_for(timeout=15000)
            record = self.download_chart()
            result = record["result"]
            self.assertEqual(record["request"]["western_natal"]["house_system"], system)
            # The example's rising degree is 138.962°. Sun and Moon are at
            # 280.369° and 223.324°. See docs/houses.md and docs/aspects.md.
            self.assertEqual([b["house"] for b in result["bodies"][:2]], expected)
            self.assertEqual(p.locator(".wheel [data-axis]").count(), 4)
            self.assertEqual(p.locator(".wheel [data-house]").evaluate_all(
                "xs => xs.map(x => +x.dataset.deg)"), result["cusps_deg"])
            self.assertEqual(p.locator(".wheel [data-body]").evaluate_all(
                "xs => xs.map(x => +x.dataset.deg)"), sorted(b["tropical_deg"] for b in result["bodies"]))
            self.assertEqual(len(result["aspects"]), 10)
            self.assertEqual(p.locator(".aspect-matrix [data-angle]").count(), 10)
            self.assertEqual(p.locator(".wheel [data-aspect]").count(), 10)
            self.assertIn("2.955° · 出相", self.text(".pairs li:first-child"))
        p.click('.wheel [data-body="6"] text')
        self.assertIn("土星", self.text("#insight"))
        self.assertEqual(p.input_value("#point"), "6")
        p.fill("#axes [name=aspect_orb_deg]", "0")
        self.assertFalse(p.is_visible("#save"))
        self.submit()
        self.assertEqual(p.locator(".wheel [data-aspect]").count(), 0)
        self.assertIn("没有主要相位", self.text(".pairs"))
        self.check_natal_layout()
        p.fill("#axes [name=latitude]", "75")
        self.submit()
        self.assertIn("Placidus", self.text("#status"))
        self.assertFalse(p.is_visible("#save"))
        p.select_option("#axes [name=house_system]", "equal")
        self.submit()
        self.assertTrue(p.is_visible(".wheel"))
        p.click("nav [value=chart]")
        self.assertFalse(p.is_visible("#save"))

    @unittest.skipUnless(os.environ.get("DE440S"), "set DE440S to the local JPL kernel")
    def test_indian_layout_and_nodes(self):
        p = self.page
        p.click("nav [value=axes]")
        p.select_option("#axes [name=mode]", "indian")
        p.set_input_files("#axes [name=kernel]", os.environ["DE440S"])
        self.submit()
        p.locator(".varga").first.wait_for(timeout=15000)
        chart = self.download_chart()["result"]
        # Lahiri Asc 115.109° and Moon 199.470°, docs/nakshatra.md.
        for layout in ("south", "north"):
            p.select_option("#axes [name=layout]", layout)
            self.submit()
            self.assertEqual(self.download_chart()["result"], chart)
            for d, asc, moon in [("d1",4,4), ("d9",11,2)]:
                board = p.locator(f'.varga[data-division={d}][data-layout={layout}]')
                self.assertEqual(board.locator("g[data-house]").count(), 12)
                self.assertEqual(board.locator("[data-point]").count(), 10)
                self.assertEqual(board.locator(f'[data-house="1"][data-sign="{asc}"] [data-point=ascendant]').count(), 1)
                self.assertEqual(board.locator(f'[data-house="{moon}"] [data-point="301"]').count(), 1)
            self.assertEqual(p.locator(".drishti li").count(), 13)
            self.check_natal_layout()
        p.click('#indian-positions [data-body=rahu] button')
        self.assertIn("罗睺", self.text("#insight"))
        self.assertEqual(p.locator(".varga [data-point=rahu].selected").count(), 2)
        p.select_option("#axes [name=node_model]", "true")
        self.submit()
        other = self.download_chart()["result"]
        self.assertEqual(other["bodies"], chart["bodies"])
        self.assertNotEqual(other["rahu"]["lahiri_deg"], chart["rahu"]["lahiri_deg"])
        self.assertEqual(other["node_model"], "osculating_de440s")
        p.select_option("#axes [name=mode]", "western")
        self.submit()
        self.assertEqual(self.download_chart()["result"]["bodies"][1]["tropical_deg"],
                         chart["bodies"][1]["tropical_deg"])

    @unittest.skipUnless(os.environ.get("DE440S"), "set DE440S to the local JPL kernel")
    def test_crowded_north_chart_reuses_kernel_for_both_zodiacs(self):
        p = self.page
        p.set_viewport_size({"width":320, "height":820})
        p.click("nav [value=axes]")
        p.select_option("#axes [name=mode]", "indian")
        p.select_option("#axes [name=layout]", "north")
        p.fill("#axes [name=date]", "1962-02-05")
        p.fill("#axes [name=time]", "08:00")
        p.set_input_files("#axes [name=kernel]", os.environ["DE440S"])
        self.submit()
        # Seven classical bodies and mean Ketu in Lahiri Capricorn.
        cell = p.locator('.varga[data-division="d1"] [data-house="12"][data-sign="10"]')
        cell.wait_for(timeout=15000)
        self.assertEqual(cell.locator("text[data-point]").count(), 8)
        cell.locator("text[data-point=ketu]").click()
        self.assertEqual(p.input_value("#point"), "ketu")
        p.select_option("#axes [name=mode]", "compare")
        self.assertEqual(p.input_value("#axes [name=ephemeris]"), "de440s")
        self.submit()
        self.assertEqual(p.locator(".planets tr").count(), 8)
        self.assertFalse(p.is_visible("#save"))

    def test_axes_warnings_and_recovery(self):
        p = self.page
        p.click("nav [value=axes]")
        p.fill("#axes [name=date]", "1900-01-01")
        p.fill("#axes [name=latitude]", "-66")
        self.submit()
        self.assertIn("高纬度", self.text(".notice"))
        self.assertIn("历史", self.text("#rules"))
        p.fill("#axes [name=latitude]", "90")
        self.submit()
        self.assertIn("两极", self.text("#status"))
        self.assertEqual(p.locator("#result table").count(), 0)
        p.fill("#axes [name=latitude]", "31")
        p.fill("#axes [name=date]", "2052-12-31")
        self.submit()
        self.assertIn("闰秒", self.text(".notice"))
        p.fill("#axes [name=zone]", "America/Chicago")
        for day, hour, warning in (("03-10", "02:30", "跳过"), ("11-03", "01:30", "两次")):
            p.fill("#axes [name=date]", "2024-" + day)
            p.fill("#axes [name=time]", hour)
            self.submit()
            self.assertIn(warning, self.text("#status"))
        p.fill("#axes [name=zone]", "-05:00")
        self.submit()
        self.assertIn("UTC−05:00", self.text("#subtitle"))
        p.click("#example")
        self.assertIn("东经121.5°", self.text("#subtitle"))
        self.assertEqual(p.locator(".notice").count(), 0)

    def test_ziwei(self):
        p = self.page
        p.click("nav [value=ziwei]")
        self.assertEqual(p.locator(".palace").count(), 12)
        self.assertEqual(p.locator("[data-star]").count(), 28)
        self.assertEqual(p.locator(".aux").count(), 10)
        self.assertEqual(self.text('[data-branch="2"] [data-star=tian_ma]'), "天马")
        self.assertEqual(p.locator(".palace em").count(), 4)
        self.assertEqual(self.text('[data-branch="7"] [data-star=tian_fu] em'), "科")
        p.select_option("[name=transformations]", "yun_zhong_qing")
        self.submit()
        self.assertEqual(self.text('[data-branch="7"] [data-star=zuo_fu] em'), "科")
        p.select_option("[name=leap_month]", "following")
        self.submit()
        self.assertEqual(self.text('[data-branch="8"] [data-star=zuo_fu] em'), "科")
        p.fill("#ziwei [name=date]", "1984-02-02")
        self.submit()
        self.assertIn("甲子年", self.text(".center"))
        self.assertEqual(self.text("[data-star=lian_zhen] em"), "禄")

    def test_horse_policies_and_basic_view(self):
        p = self.page
        p.click("nav [value=ziwei]")
        for leap, expected in (("repeat", 11), ("following", 8)):
            p.select_option("[name=leap_month]", leap)
            p.select_option("[name=horse]", "birth_year")
            self.submit()
            self.assertEqual(self.text('[data-branch="2"] [data-star=tian_ma]'), "天马")
            old = self.star_positions()
            p.select_option("[name=horse]", "counted_month")
            self.submit()
            new = self.star_positions()
            self.assertNotEqual(old.pop("tian_ma"), new.pop("tian_ma"))
            self.assertEqual(new, old)
            self.assertEqual(self.text(f'[data-branch="{expected}"] [data-star=tian_ma]'), "天马")
            self.assertIn("月马", self.text("#rules"))
        p.select_option("[name=horse]", "")
        self.submit()
        self.assertEqual(p.locator("[data-star]").count(), 18)
        self.assertEqual(p.locator(".aux").count(), 0)
        self.assertEqual(p.locator(".palace em").count(), 4)
        p.click("#example")
        self.assertEqual(p.locator("[data-star]").count(), 28)

    def test_widths_and_print(self):
        for mode in ("chart", "ziwei", "axes"):
            self.page.click(f"nav [value={mode}]")
            if mode != "axes":
                self.page.click("form:visible [value=female]")
                self.submit()
            for width in (320, 390, 768, 1280):
                self.page.set_viewport_size({"width": width, "height": 820})
                self.assertLessEqual(self.page.evaluate("document.body.scrollWidth"), width)
            self.page.emulate_media(media="print")
            self.assertFalse(self.page.is_visible("aside"))
            self.assertTrue(self.page.is_visible("#report"))
            # Text stays dark on a light background even when printing colors.
            panel = {"chart": "thead th:nth-child(4)", "ziwei": ".center", "axes": "thead"}[mode]
            background = self.page.locator(panel).evaluate("e => getComputedStyle(e).backgroundColor")
            self.assertEqual(background, "rgb(255, 255, 255)")
            self.page.emulate_media(media="screen")


if __name__ == "__main__":
    unittest.main()
