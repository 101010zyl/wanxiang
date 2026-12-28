"""Run after building and installing the extension in a virtual environment."""
import json
import os
from pathlib import Path

from wanxiang_bindings import calculate, load_civil_subset, load_de440s

from check_docs import check_examples, check_links


def ask(**request):
    return json.loads(calculate(json.dumps(request)))


zone = dict(iana="America/Chicago")
event = ask(from_tt=dict(tt_seconds=765281739.184, zone=zone))["ok"]
assert (event["local"], event["offset_seconds"]) == ("2024-04-01T17:14:30", -18000)
assert ask(to_tt=dict(local=event["local"], zone=zone))["ok"] == event
assert ask(from_tt=dict(tt_seconds=536500868.5, zone=zone)) == {"error": "leap_second"}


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

chart = dict(local="2016-12-12T08:00:00", zone={"offset_seconds": 28800},
             clock="civil", boundary="midnight",
             details=dict(earth_growth="fire", punishment="open_chains"))
details = ask(chart=chart)["ok"]["details"]
assert details["pillars"][2]["growth"]["seated"] == "guan_dai"
assert details["interactions"][-1] == dict(kind="self_punishment", positions=["day", "hour"])

ren = ask(ziwei=dict(date=dict(year=2012, month=4, leap=True, day=1),
                     hour=0, leap_month="following", transformations="quan_shu"))["ok"]
assert ren["transformations"]["ke"] == "tian_fu"
assert ren["stars"][ren["transformations"]["ke"]] == 3

annual = ask(ziwei=dict(date=dict(year=1993, month=1, leap=False, day=1),
                        hour=1, leap_month="repeat", auxiliary=dict(horse="birth_year")))["ok"]
assert len(annual["stars"]) == 18
assert annual["auxiliary"]["stars"] == dict(
    lu_cun=0, qing_yang=1, tuo_luo=11, tian_kui=3, tian_yue=5, di_kong=10,
    di_jie=0, huo_xing=4, ling_xing=11, tian_ma=11,
)

for sex, minor in (("male", 5), ("female", 9)):
    result = ask(ziwei=dict(date=dict(year=1984, month=1, leap=False, day=1),
                            hour=0, leap_month="repeat", limits=sex))["ok"]
    assert result["limits"]["ages"]["life"] == dict(decade_start=6, decade_end=15, minor_start=minor)

site = dict(local="2000-01-01T12:00:00", zone={"offset_seconds": 0}, longitude=0,
            latitude=51.5, ut1_minus_clock_seconds=0.355, delta_t_seconds=63.829)
angles = ask(axes=site)["ok"]
assert abs(angles["tropical"]["ascendant"] - 24.29054815) < 1e-8
assert abs(angles["lahiri"]["ascendant"] - 0.43732579) < 1e-8
assert ask(axes=dict(site, latitude=90)) == {"error": "undefined_axes"}
del site["ut1_minus_clock_seconds"], site["delta_t_seconds"]
auto = ask(estimated_axes=site)["ok"]
assert auto["time_model"] == "estimated"
assert abs(auto["delta_t_seconds"] + auto["ut1_minus_clock_seconds"] - 64.184) < 1e-10
lights = ask(luminaries=dict(local=site["local"], zone=site["zone"]))["ok"]
assert lights["ephemeris"] == "builtin"
assert lights["nakshatra"] == dict(name="Swati", number=15, pada=4)
assert load_de440s(b"") is None
assert load_civil_subset(b"") is None

planets = dict(local="2024-04-01T22:14:00", zone={"offset_seconds": 0})
assert ask(planets=planets) == {"error": "ephemeris_required"}
epoch = dict(local="2000-01-01T12:00:00", zone={"offset_seconds": 0},
             corrections=dict(ut1_minus_clock_seconds=0, delta_t_seconds=0))
assert ask(varga=dict(division=30, longitude_deg=10, ascendant_deg=35)) == {
    "ok": dict(division=30, part=3, sign=9, house=4)}
mean = ask(mean_nodes=epoch)["ok"]
assert mean["node_model"] == "mean_iers_2003"
assert abs(mean["ascending"]["tropical_deg"] - 125.0406850092) < 1e-8
assert ask(true_nodes=epoch) == {"error": "ephemeris_required"}
span = dict(start_tt_seconds=0, end_tt_seconds=800, longitude=0, latitude=51.5, house_system="whole_sign")
assert ask(birth_changes=span) == {"error": "ephemeris_required"}
assert ask(birth_changes=dict(span, node_model="mean")) == {"error": "invalid_request"}
# Shanghai lunar example in docs/observer.md.
observe = dict(local="2024-01-01T22:00:00", zone={"iana": "Asia/Shanghai"}, naif=301,
               longitude=121.5, latitude=31.2, height_m=0, orientation={"explicit": dict(
                   ut1_minus_clock_seconds=.008615642, delta_t_seconds=69.175384358,
                   xp_arcsec=0, yp_arcsec=0)})
assert ask(observe=observe) == {"error": "ephemeris_required"}
if "DE440S" in os.environ:
    kernel = load_de440s(Path(os.environ["DE440S"]).read_bytes())
    def observation(**change):
        return json.loads(kernel.calculate(json.dumps({"observe": observe | change})))

    local = dict(date="2024-06-21", naif=10, longitude=0, latitude=90, height_m=0,
                 altitude_deg=-6, radius_km=0, refraction_deg=0,
                 orientation=dict(estimate=dict(xp_arcsec=0, yp_arcsec=0)))
    def day(**edits):
        return json.loads(kernel.calculate(json.dumps(dict(local_events=local | edits))))

    assert day()["ok"]["status"] == "always_above"
    assert day(latitude=-90)["ok"]["status"] == "always_below"
    assert day(latitude=-90)["ok"]["events"] == []
    assert day(date="2024-6-1") == {"error": "invalid_date"}
    assert day(orientation=observe["orientation"]) == {"error": "invalid_request"}
    seen = observation()["ok"]
    assert seen["time_model"] == "explicit" and seen["offset_seconds"] == 28800
    assert abs(seen["right_ascension_deg"] - 166.22049106) < 1e-8
    assert abs(seen["altitude_deg"] - 1.33883238) < 1e-8
    assert abs(seen["range_km"] - 404674.990) < .0005
    assert observation(latitude=90)["ok"]["azimuth_deg"] is None
    assert observation(naif=499) == {"error": "invalid_request"}
    assert observation(height_m=100001) == {"error": "invalid_height"}
    assert observation(orientation={"estimate": dict(xp_arcsec=11, yp_arcsec=0)}) == {
        "error": "invalid_polar_motion"}
    # Same geocentric Moon control as the Rust state vectors at J2000 TDB.
    state = dict(naif=301, center_naif=399, tdb_seconds=0)
    moon = json.loads(kernel.calculate(json.dumps(dict(geometric_state=state))))["ok"]
    assert abs(moon["position_km"][0] + 291608.38463343546) < 1e-8
    assert abs(moon["distance_km"] - 402448.63988732727) < 1e-8
    state.update(naif=399)
    earth = json.loads(kernel.calculate(json.dumps(dict(geometric_state=state))))["ok"]
    assert earth["position_km"] == earth["velocity_km_s"] == [0, 0, 0]
    sky = json.loads(kernel.calculate(json.dumps({"planets": planets})))["ok"]
    if "DE440S_CIVIL" in os.environ:
        data = Path(os.environ["DE440S_CIVIL"]).read_bytes()
        assert load_de440s(data) is None
        subset = load_civil_subset(data)
        assert json.loads(subset.calculate(json.dumps({"planets": planets})))["ok"] == sky
        assert json.loads(subset.calculate(json.dumps({"observe": observe})))["ok"] == seen
        edge = dict(geometric_state=dict(state, tdb_seconds=1673006400))
        assert json.loads(subset.calculate(json.dumps(edge))) == {"error": "outside_ephemeris"}
    assert [p["naif"] for p in sky["bodies"]] == [10, 301, 199, 299, 4, 5, 6, 7, 8, 9]
    assert sky["bodies"][2]["tropical_motion"] == "direct"
    assert sky["bodies"][2]["lahiri_motion"] == "retrograde"
    assert json.loads(kernel.calculate(json.dumps({"mean_nodes": epoch})))["ok"] == mean
    pair = json.loads(kernel.calculate(json.dumps({"true_nodes": epoch})))["ok"]
    assert pair["node_model"] == "osculating_de440s"
    assert abs(pair["ascending"]["tropical_deg"] - 123.9540633243) < 1e-8
    assert pair["tropical_motion"] == "retrograde"
    site = dict(birth=epoch, longitude=0, latitude=51.5)
    west = json.loads(kernel.calculate(json.dumps(dict(western_natal=dict(
        site, house_system="whole_sign")))))["ok"]
    assert west["cusps_deg"][0] == 30 * int(west["tropical"]["ascendant"] / 30)
    assert len(west["bodies"]) == 10
    india = json.loads(kernel.calculate(json.dumps(dict(indian_natal=dict(
        site, node_model="mean")))))["ok"]
    assert india["rahu"]["lahiri_deg"] == mean["ascending"]["lahiri_deg"]
    assert india["ketu"]["lahiri_deg"] == mean["descending"]["lahiri_deg"]
    assert len(india["bodies"]) == 7
    assert india["ascendant"]["d1_house"] == india["ascendant"]["d9_house"] == 1
    assert "aspects" not in west
    assert "graha_drishti" not in india["bodies"][0]

    def natal(**query):
        return json.loads(kernel.calculate(json.dumps(query)))

    strength = natal(shadbala=dict(site, latitude=0))["ok"]
    assert abs(strength["bodies"][0]["total_virupas"] - 529.62272092) < 1e-6
    assert natal(shadbala=dict(site, latitude=80)) == {"error": "undefined_solar_day"}
    charts = dict(a=site, b=site, house_system="whole_sign", aspect_orb_deg=0)
    syn = natal(western_synastry=charts)["ok"]
    assert len(syn["aspects"]) == len(syn["overlays"]) == 10
    assert all(p["a_in_b"] == p["b_in_a"] for p in syn["overlays"])
    composite = natal(western_composite=charts)["ok"]
    assert composite["bodies"] == syn["a"]["bodies"]
    assert composite["cusps_deg"] == west["cusps_deg"]
    assert natal(western_synastry=dict(charts, aspect_orb_deg=11)) == {"error": "invalid_aspect"}
    assert natal(western_composite=dict(charts, house_system="placidus")) == {"error": "invalid_request"}

    av = natal(ashtakavarga=dict(site, latitude=0))["ok"]
    assert sum(av["sarva"]) == 337
    assert [sum(p["bindus"]) for p in av["bodies"]] == [48, 49, 54, 52, 39, 56, 39]
    assert "ok" in natal(ashtakavarga=dict(site, latitude=80))
    assert natal(bhava_bala=dict(site, latitude=80)) == {"error": "undefined_solar_day"}
    h = natal(bhava_bala=dict(site, latitude=0))["ok"]["houses"]
    assert len(h) == 12 and h[0]["lord_naif"] == 5
    assert abs(h[0]["total_virupas"] - 588.39001328) < 1e-6
    rel = dict(a=dict(site, longitude=121.5, latitude=31.2), house_system="equal",
               b=dict(site, longitude=-74, latitude=40.7, birth=dict(epoch, local="2000-03-18T00:00:00")))
    dav = natal(western_davison=dict(rel, method="uncorrected", aspect_orb_deg=2))["ok"]
    assert (dav["tt_seconds"], dav["longitude"], dav["latitude"]) == (3304800, 23.75, 35.95)
    moving = natal(composite_transit_chart=dict(rel, target_tt_seconds=760650954.022, aspect_orb_deg=1))["ok"]
    assert moving["aspects"][0]["composite_naif"] == 10
    trans = natal(composite_transits=dict(rel, naif=10, start_tt_seconds=760650950, end_tt_seconds=760650960))["ok"]
    assert len(trans["events"]) == 1 and trans["events"][0]["composite_naif"] == 10
    ps = natal(progressed_synastry=dict(rel, method="secondary", angle_method="naibod_ra",
                                       target_tt_seconds=322178852.16, aspect_orb_deg=3))["ok"]
    assert ps["b"]["progressed_tt_seconds"] == 7473600
    assert [len(ps[k]["aspects"]) for k in ("a_to_b", "b_to_a", "both")] == [11, 15, 17]

    base = dict(site, node_model="mean")
    assert natal(indian_natal=dict(base, divisions=[]))["ok"] == india
    for bad in [[9, 9], [6]]:
        assert natal(indian_natal=dict(base, divisions=bad)) == {"error": "invalid_division"}
    assert natal(indian_natal=dict(base, yogas=False, vimsopaka=False))["ok"] == india
    detail = natal(indian_natal=dict(base, yogas=True, vimsopaka=True))["ok"]
    assert detail.pop("yogas") == [dict(yoga="sunapha", naifs=[301, 299]),
                                   dict(yoga="vosi", naifs=[10, 299])]
    scores = [p.pop("vimsopaka") for p in detail["bodies"]]
    assert detail == india and all(len(s["divisions"]) == 16 for s in scores)
    assert scores[0]["shodashavarga"] == 12.475
    divided = natal(indian_natal=dict(base, divisions=[60, 9, 30]))["ok"]
    for item in [*divided["bodies"], divided["ascendant"], divided["rahu"], divided["ketu"]]:
        rows = item["divisions"]
        assert [v["division"] for v in rows] == [60, 9, 30]
        assert (rows[1]["sign"], rows[1]["house"]) == (item["d9_sign"], item["d9_house"])

    # Synthetic TT examples derived in docs/progressions.md.
    birth = dict(epoch, local="2000-03-18T00:00:00")
    progress = dict(birth=birth, method="solar_arc", target_tt_seconds=322178852.16)
    arc = natal(western_progressions=progress)["ok"]
    assert abs(arc["solar_arc_deg"] - 9.916566423) < 1e-7 and "aspects" not in arc
    assert arc["birth_tt_seconds"] == 6609600 and arc["progressed_tt_seconds"] == 7473600
    secondary = natal(western_progressions=dict(progress, method="secondary", aspect_orb_deg=1))["ok"]
    assert arc["bodies"][0] == secondary["bodies"][0] and "solar_arc_deg" not in secondary
    assert abs(secondary["bodies"][1]["tropical_deg"] - 277.451085688) < 1e-7
    assert secondary["aspects"] and secondary["year_days"] == 365.24219
    frame = dict(longitude=180, latitude=51.5, house_system="placidus", angle_method="solar_arc_mc")
    placed = natal(western_progressions=dict(progress, houses=frame))["ok"]
    assert abs(placed.pop("houses")["tropical"]["midheaven"] - 5.404606302) < 1e-7
    for p in placed["bodies"]:
        assert 1 <= p.pop("house") <= 12
    assert placed == arc
    for lat, code in [(75, "undefined_houses"), (90, "undefined_axes"), (91, "invalid_latitude")]:
        q = dict(progress, houses=dict(frame, latitude=lat))
        assert natal(western_progressions=q) == {"error": code}
    window = dict(birth=epoch, method="solar_arc", naif=301, start_tt_seconds=0, end_tt_seconds=1)
    own, = natal(progression_events=window)["ok"]["events"]
    assert own["tt_seconds"] == own["progressed_tt_seconds"] == own["angle_deg"] == 0
    assert own["natal_naif"] == 301 and own["kind"] == "direct"

    placidus = dict(site, house_system="placidus", aspect_orb_deg=6)
    chart_p = natal(western_natal=placidus)["ok"]
    assert chart_p["cusps_deg"][9] == chart_p["tropical"]["midheaven"]
    assert chart_p["aspects"]
    assert chart_p["aspects"] == natal(western_natal=dict(placidus, house_system="whole_sign"))["ok"]["aspects"]
    assert natal(western_natal=dict(placidus, latitude=-75)) == {"error": "undefined_houses"}
    assert natal(western_natal=dict(placidus, aspect_orb_deg=-1)) == {"error": "invalid_aspect"}
    rays = natal(indian_natal=dict(site, node_model="mean", graha_drishti=True))["ok"]
    assert [d["count"] for d in rays["bodies"][6]["graha_drishti"]] == [3, 7, 10]
    assert "graha_drishti" not in rays["ketu"]
    dasha = natal(vimshottari=dict(birth=epoch, year="gregorian"))["ok"]
    assert dasha["year_seconds"] == 31556952
    cycle = dasha["mahadashas"]
    assert len(cycle) == 9 and cycle[0]["start_us"] <= 0 < cycle[0]["end_us"]
    assert cycle[-1]["end_us"] - cycle[0]["start_us"] == 120 * 31556952 * 10**6
    query = dict(naif=199, start_tt_seconds=765281139, end_tt_seconds=765282339, targets_deg=[27.2186187])
    hits = natal(tropical_events=query)["ok"]["events"]
    assert [e["kind"] for e in hits] == ["direct", "station_retrograde", "retrograde"]
    assert natal(tropical_events=dict(query, targets_deg=[360])) == {"error": "invalid_event_search"}
    turn = natal(lahiri_events=dict(query, targets_deg=[]))["ok"]["events"]
    assert len(turn) == 1 and turn[0]["kind"] == "station_retrograde"
    assert 47 < hits[1]["tt_seconds"] - turn[0]["tt_seconds"] < 48
    window = dict(birth=epoch, start_tt_seconds=757367170, end_tt_seconds=757367190)
    returns = natal(solar_returns=window)["ok"]["events"]
    assert len(returns) == 1
    assert natal(western_transits=dict(window, naif=10))["ok"]["events"] == [
        dict(returns[0], natal_naif=10, angle_deg=0)]
    crossing = dict(birth=epoch, naif=199, start_tt_seconds=765951140, end_tt_seconds=765951150)
    entry, = natal(indian_transits=crossing)["ok"]["events"]
    assert (entry["kind"], entry["sign"], entry["from_moon"]) == ("retrograde", 12, 6)

    combined = natal(indian_events=dict(crossing, start_tt_seconds=query["start_tt_seconds"]))["ok"]
    assert combined["events"] == [entry] and combined["stations"] == turn
    changes = natal(birth_changes=span)["ok"]["changes"]
    assert [c["naif"] for c in changes if c["kind"] == "tropical_sign"] == [None]
    assert [(c["before"], c["after"]) for c in changes if c["kind"] == "lahiri_pada"][0] == (108, 1)
    assert sum(c["kind"] == "house" for c in changes) == 10
    assert natal(birth_changes=dict(span, latitude=67)) == {"error": "unsupported_latitude"}
else:
    kernel = None
    print("DE440S unset, skipping successful kernel calls")

check_links()
check_examples(kernel)
