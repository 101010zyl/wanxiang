"""Browser checks against the generated offline file. See README.md."""
from pathlib import Path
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
        self.page.goto(FILE.as_uri())
        self.page.locator("#report").wait_for()

    def tearDown(self):
        self.assertEqual(self.failures, [])

    def text(self, selector):
        return self.page.locator(selector).inner_text()

    def submit(self):
        self.page.locator("form:visible .submit").click()

    def test_chart(self):
        self.assertEqual(self.page.locator(".large strong").all_text_contents(), list("丙庚戊丙申子辰辰"))
        self.assertEqual(self.page.locator(".hits li").count(), 3)
        self.assertEqual(self.text(".luck b >> nth=0"), "辛丑")
        self.assertIn("2024-12-31", self.text(".luck"))
        self.page.locator("#chart summary").click()
        self.page.select_option("[name=earth_growth]", "water")
        self.assertFalse(self.page.is_visible("#report"))
        self.submit()
        self.assertEqual(self.text("tr:has-text('星运') td >> nth=2"), "墓")
        self.page.select_option("[name=luck]", "")
        self.submit()
        self.assertEqual(self.page.locator(".luck").count(), 0)
        self.page.click("#example")
        self.assertEqual(self.page.locator(".luck li").count(), 8)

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
            positions = """() => Object.fromEntries(Array.from(
              document.querySelectorAll('[data-star]:not([data-star=tian_ma])'),
              s => [s.dataset.star, s.closest('.palace').dataset.branch]))"""
            old = p.evaluate(positions)
            p.select_option("[name=horse]", "counted_month")
            self.submit()
            self.assertEqual(p.evaluate(positions), old)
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
        for mode in ("chart", "ziwei"):
            self.page.click(f"nav [value={mode}]")
            for width in (320, 390, 768, 1280):
                self.page.set_viewport_size({"width": width, "height": 820})
                self.assertLessEqual(self.page.evaluate("document.body.scrollWidth"), width)
            self.page.emulate_media(media="print")
            self.assertFalse(self.page.is_visible("aside"))
            self.assertTrue(self.page.is_visible("#report"))
            # Text stays dark on a light background even when printing colors.
            panel = "thead th:nth-child(4)" if mode == "chart" else ".center"
            background = self.page.locator(panel).evaluate("e => getComputedStyle(e).backgroundColor")
            self.assertEqual(background, "rgb(255, 255, 255)")
            self.page.emulate_media(media="screen")


if __name__ == "__main__":
    unittest.main()
