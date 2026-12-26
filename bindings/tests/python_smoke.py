"""Run after building and installing the extension in a virtual environment."""
import json

from wanxiang_bindings import calculate


def ask(**request):
    return json.loads(calculate(json.dumps(request)))


chart = dict(local="2024-02-04T16:30:00", zone={"iana": "Asia/Shanghai"},
             clock={"apparent": 116.4}, boundary="split", luck="reverse")
result = ask(chart=chart)["ok"]
assert result["pillars"] == ["甲辰", "丙寅", "戊戌", "庚申"]
assert len(result["luck"]["periods"]) == 8
assert result["luck"]["jie"] == ask(terms=2024)["ok"][2]
lunar = dict(year=2033, month=11, leap=True, day=1)
assert ask(to_lunar="2033-12-22") == {"ok": lunar}
assert ask(to_gregorian=lunar) == {"ok": "2033-12-22"}
same = ask(ziwei=dict(date=lunar, hour=0, leap_month="repeat"))["ok"]
next_month = ask(ziwei=dict(date=lunar, hour=0, leap_month="following"))["ok"]
assert same["palaces"]["life"] == "甲子"
assert next_month["palaces"]["life"] == "乙丑"
assert next_month["stars"]["zuo_fu"] == 3
assert len(same["stars"]) == 18
chart.update(local="2024-11-03T01:30:00", zone={"iana": "America/Chicago"})
assert ask(chart=chart) == {"error": "ambiguous_time"}
