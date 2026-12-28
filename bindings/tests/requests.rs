use serde_json::{Value, json};
use wanxiang_bindings::calculate;

fn get(q: Value) -> Value {
    serde_json::from_str(&calculate(&q.to_string())).unwrap()
}

#[test]
fn event_time_keeps_the_offset_at_each_occurrence() {
    let chicago = json!({"iana":"America/Chicago"});
    let label = "2024-11-03T01:30:00";
    assert_eq!(
        get(json!({"to_tt":{"local":label,"zone":chicago}}))["error"],
        "ambiguous_time"
    );
    let mut moments = Vec::new();
    for offset in [-18000, -21600] {
        let instant = get(json!({"to_tt":{"local":label,"zone":{"offset_seconds":offset}}}));
        let tt = &instant["ok"]["tt_seconds"];
        let inverse = get(json!({"from_tt":{"zone":chicago,"tt_seconds":tt}}));
        assert_eq!(inverse, instant);
        moments.push(tt.as_f64().unwrap());
    }
    assert_eq!(moments[1] - moments[0], 3600.0);
    for (tt, err) in [
        (63_072_000. - 946_728_000. + 42.16, "clock_gap"),
        (1_483_228_800. - 946_728_000. + 68.5, "leap_second"),
        (-3_155_716_800., "out_of_range"),
    ] {
        assert_eq!(
            get(json!({"from_tt":{"zone":chicago,"tt_seconds":tt}}))["error"],
            err
        );
    }
    for request in [
        json!({"from_tt":{"zone":chicago,"tt_seconds":0,"corrections":{}}}),
        json!({"from_tt":[0,chicago]}),
        json!({"to_tt":{"local":label,"zone":chicago,"corrections":null}}),
    ] {
        assert_eq!(get(request), json!({"error":"invalid_request"}));
    }
}

fn chart(time: &str) -> Value {
    json!({"chart":{"local":time, "zone":{"offset_seconds":28800},
                    "clock":"civil","boundary":"split"}})
}

#[test]
fn split_at_zi_and_lichun() {
    // See the worked examples in the root README and docs/luck.md.
    let late = get(chart("2019-01-27T23:30:00"));
    assert_eq!(
        late["ok"]["pillars"],
        json!(["戊戌", "乙丑", "甲子", "丙子"])
    );
    let mut q = chart("2024-02-04T16:27:07.999999999");
    q["chart"]["luck"] = json!("forward");
    let before = get(q.clone());
    assert_eq!(before["ok"]["pillars"][0], "癸卯");
    assert_eq!(before["ok"]["luck"]["age"]["subday_ns"], 120);
    q["chart"]["local"] = json!("2024-02-04T16:27:08");
    q["chart"]["luck"] = json!("reverse");
    let at = get(q);
    assert_eq!(at["ok"]["pillars"][0], "甲辰");
    assert_eq!(
        at["ok"]["luck"]["periods"][0],
        json!({"local":"2024-02-04T16:27:08","pillar":"乙丑"})
    );
}

#[test]
fn zone_and_apparent_time() {
    let mut q = chart("2024-02-04T16:30:00");
    q["chart"]["zone"] = json!({"iana":"Asia/Shanghai"});
    q["chart"]["clock"] = json!({"apparent":116.4});
    let result = get(q.clone());
    assert_eq!(result["ok"]["offset_seconds"], 28800);
    assert_eq!(result["ok"]["clock"], "2024-02-04T16:01:47.143634975");
    assert_eq!(
        result["ok"]["pillars"],
        json!(["甲辰", "丙寅", "戊戌", "庚申"])
    );
    q["chart"]["zone"] = json!({"iana":"America/Chicago"});
    for (time, code) in [
        ("2024-03-10T02:30:00", "nonexistent_time"),
        ("2024-11-03T01:30:00", "ambiguous_time"),
    ] {
        q["chart"]["local"] = json!(time);
        assert_eq!(get(q.clone()), json!({"error":code}));
    }
}

#[test]
fn calendar_is_separate() {
    let leap = json!({"year":2033,"month":11,"leap":true,"day":1});
    assert_eq!(get(json!({"to_lunar":"2033-12-22"}))["ok"], leap);
    assert_eq!(get(json!({"to_gregorian":leap}))["ok"], "2033-12-22");
    let t = get(json!({"terms":2024}));
    assert_eq!(t["ok"].as_array().unwrap().len(), 24);
    assert_eq!(
        t["ok"][2],
        json!({"longitude":315,"unix_seconds":1707035228})
    );
}

#[test]
fn natal_palaces_and_star_keys() {
    // Same hand count as the Jia year example in tests/ziwei.rs in the core.
    // Start with Bing-Yin, then count backward around the twelve palaces.
    let date = json!({"year":1984, "month":1, "leap":false, "day":1});
    let q = json!({"ziwei":{"date":date,"hour":0,"leap_month":"following"}});
    assert_eq!(
        get(q),
        json!({"ok":{
            "palaces":{"life":"丙寅", "siblings":"丁丑", "spouse":"丙子", "children":"乙亥",
                       "wealth":"甲戌", "health":"癸酉", "travel":"壬申", "friends":"辛未",
                       "career":"庚午", "property":"己巳", "fortune":"戊辰", "parents":"丁卯"},
            "body":"丙寅", "bureau":{"element":"fire","number":6},
            "stars":{"zi_wei":9,"tian_ji":8,"tai_yang":6,"wu_qu":5,"tian_tong":4,"lian_zhen":1,
                     "tian_fu":7,"tai_yin":8,"tan_lang":9,"ju_men":10,"tian_xiang":11,
                     "tian_liang":0,"qi_sha":1,"po_jun":5,"wen_chang":10,"wen_qu":4,
                     "zuo_fu":4,"you_bi":10}
        }})
    );
    let other = get(json!({"ziwei":{"date":date,"hour":1,"leap_month":"repeat"}}));
    assert_eq!(other["ok"]["palaces"]["life"], "丁丑");
    assert_eq!(other["ok"]["body"], "丁卯");
}

#[test]
fn natal_inputs_are_explicit() {
    let date = json!({"year":2033,"month":11,"leap":true,"day":1});
    let mut q = json!({"ziwei":{"date":date,"hour":0,"leap_month":"repeat"}});
    // The 11th and 12th steps from Yin give Zi and Chou for this Zi hour.
    assert_eq!(get(q.clone())["ok"]["palaces"]["life"], "甲子");
    q["ziwei"]["leap_month"] = json!("following");
    assert_eq!(get(q.clone())["ok"]["palaces"]["life"], "乙丑");
    for hour in [-1, 12] {
        q["ziwei"]["hour"] = json!(hour);
        assert_eq!(get(q.clone())["error"], "invalid_hour");
    }
    q["ziwei"]["hour"] = json!(0);
    q["ziwei"]["date"]["month"] = json!(10);
    assert_eq!(get(q)["error"], "no_leap_month");
    for input in [
        json!({"date":date,"hour":0}),
        json!({"date":date,"hour":0,"leap_month":"other"}),
        json!({"date":[2033,11,true,1],"hour":0,"leap_month":"repeat"}),
        json!([date, 0, "repeat"]),
    ] {
        assert_eq!(get(json!({"ziwei":input}))["error"], "invalid_request");
    }
}

#[test]
fn reject_lost_precision_and_invalid_inputs() {
    for time in [
        "2024-02-04T16:27:07.9999999999",
        "2024-02-04T16:27:08Z",
        "2024-02-04T16:27:08.",
        "2024-02-04 16:27:08",
    ] {
        assert_eq!(get(chart(time))["error"], "invalid_time");
    }
    assert_eq!(get(chart("2016-12-31T23:59:60"))["error"], "leap_second");
    let mut q = chart("2024-11-03T01:30:00");
    q["chart"]["zone"] = json!({"offset_seconds":86400});
    assert_eq!(get(q.clone())["error"], "invalid_offset");
    q["chart"]["zone"] = json!({"offset_seconds":1,"iana":"UTC"});
    assert_eq!(get(q)["error"], "invalid_request");
    for input in [
        "{",
        "null",
        "{}",
        r#"{"terms":2024,"terms":2025}"#,
        r#"{"to_gregorian":[2033,11,true,1]}"#,
    ] {
        assert_eq!(calculate(input), r#"{"error":"invalid_request"}"#);
    }
}

#[test]
fn annotations_keep_positions_and_do_not_move_the_clock() {
    let mut q = chart("2016-12-12T08:00:00");
    let plain = get(q.clone());
    assert!(plain["ok"].get("details").is_none());
    q["chart"]["details"] = json!({"earth_growth":"fire","punishment":"closed_cycles"});
    let fire = get(q.clone());
    let data = &fire["ok"]["details"];
    assert_eq!(
        data["interactions"],
        json!([
            {"kind":"three_harmony","positions":["year","month","day"],"element":"water"},
            {"kind":"three_harmony","positions":["year","month","hour"],"element":"water"},
            {"kind":"self_punishment","positions":["day","hour"]}
        ])
    );
    let p = &data["pillars"];
    // Wu is a Yang Earth day. Bing generates it, Gui is controlled by it.
    assert_eq!(p[0]["stem"]["ten_god"], "pian_yin");
    assert_eq!(p[1]["hidden_stems"][0]["ten_god"], "zheng_cai");
    assert_eq!(p[2]["stem"]["ten_god"], "bi_jian");
    assert_eq!(p[2]["xun"], json!({"first":0,"void_branches":[10,11]}));
    assert_eq!(p[2]["growth"]["day"], "guan_dai");
    assert_eq!(p[3]["na_yin"], json!({"name":"沙中土","element":"earth"}));
    q["chart"]["details"]["earth_growth"] = json!("water");
    let mut water = get(q);
    let details = water["ok"]
        .as_object_mut()
        .unwrap()
        .remove("details")
        .unwrap();
    assert_eq!(details["pillars"][2]["growth"]["day"], "mu");
    assert_eq!(details["interactions"], data["interactions"]);
    assert_eq!(water, plain);
}

#[test]
fn detailed_chart_needs_both_rules() {
    let mut q = chart("2016-12-12T08:00:00");
    for invalid in [
        json!(null),
        json!(["fire", "closed_cycles"]),
        json!({"earth_growth":"fire"}),
        json!({"earth_growth":"wood","punishment":"open_chains"}),
        json!({"earth_growth":"fire","punishment":"open"}),
    ] {
        q["chart"]["details"] = invalid;
        assert_eq!(get(q.clone()), json!({"error":"invalid_request"}));
    }
}

#[test]
fn optional_transformations_keep_star_identity() {
    let mut q = json!({"ziwei":{"date":{"year":2012,"month":4,"leap":true,"day":1},"hour":0,"leap_month":"repeat"}});
    let plain = get(q.clone());
    assert!(plain["ok"].get("transformations").is_none());
    for (source, ke) in [
        ("quan_shu", "tian_fu"),
        ("dou_shu_juan", "tian_fu"),
        ("yun_zhong_qing", "zuo_fu"),
    ] {
        q["ziwei"]["transformations"] = json!(source);
        let mut a = get(q.clone());
        assert_eq!(a["ok"]["stars"][ke], 7);
        let annotation = a["ok"]
            .as_object_mut()
            .unwrap()
            .remove("transformations")
            .unwrap();
        assert_eq!(
            annotation,
            json!({"table":source,"lunar_year":"壬辰","lu":"tian_liang","quan":"zi_wei","ke":ke,"ji":"wu_qu"})
        );
        assert_eq!(a, plain);
    }
    for invalid in [
        json!(null),
        json!(""),
        json!("default"),
        json!({"quan_shu":null}),
        json!(["quan_shu"]),
    ] {
        q["ziwei"]["transformations"] = invalid;
        assert_eq!(get(q.clone()), json!({"error":"invalid_request"}));
    }
}

#[test]
fn ten_extra_placements_are_independent_of_transformations() {
    let mut q = json!({"ziwei":{"date":{"year":2012,"month":4,"leap":true,"day":1},"hour":3,"leap_month":"repeat"}});
    let plain = get(q.clone());
    assert!(plain["ok"].get("auxiliary").is_none());
    q["ziwei"]["auxiliary"] = json!({"horse":"birth_year"});
    let mut a = get(q.clone());
    assert_eq!(
        a["ok"]
            .as_object_mut()
            .unwrap()
            .remove("auxiliary")
            .unwrap(),
        json!({"horse":"birth_year","stars":{"lu_cun":11,"qing_yang":0,"tuo_luo":10,
            "tian_kui":3,"tian_yue":5,"di_kong":8,"di_jie":2,"huo_xing":5,"ling_xing":1,"tian_ma":2}})
    );
    assert_eq!(a, plain);
    q["ziwei"]["transformations"] = json!("quan_shu");
    q["ziwei"]["auxiliary"]["horse"] = json!("counted_month");
    for (leap, expected) in [("repeat", 11), ("following", 8)] {
        q["ziwei"]["leap_month"] = json!(leap);
        let answer = get(q.clone());
        assert_eq!(answer["ok"]["auxiliary"]["stars"]["tian_ma"], expected);
        assert_eq!(answer["ok"]["stars"].as_object().unwrap().len(), 18);
        assert_eq!(answer["ok"]["transformations"]["ke"], "tian_fu");
    }
    for bad in [
        json!(null),
        json!([]),
        json!(["birth_year"]),
        json!({}),
        json!("birth_year"),
        json!({"horse":"year"}),
        json!({"horse":null}),
        json!({"horse":"birth_year","unknown":true}),
    ] {
        q["ziwei"]["auxiliary"] = bad;
        assert_eq!(get(q.clone()), json!({"error":"invalid_request"}));
    }
}

#[test]
fn ziwei_limits_are_optional_and_preserve_natal_values() {
    let mut q = json!({"ziwei":{"date":{"year":1984,"month":1,"leap":false,"day":1},
        "hour":0,"leap_month":"repeat","auxiliary":{"horse":"birth_year"},"transformations":"quan_shu"}});
    let plain = get(q.clone());
    assert!(plain["ok"].get("limits").is_none());
    for (sex, dir, annual, next) in [
        ("male", "forward", 5, "parents"),
        ("female", "reverse", 9, "siblings"),
    ] {
        q["ziwei"]["limits"] = json!(sex);
        let mut result = get(q.clone());
        let schedule = result["ok"]
            .as_object_mut()
            .unwrap()
            .remove("limits")
            .unwrap();
        assert_eq!(schedule["sex"], sex);
        assert_eq!(schedule["decade_direction"], dir);
        assert_eq!(schedule["minor_direction"], dir);
        assert_eq!(schedule["ages"].as_object().unwrap().len(), 12);
        assert_eq!(
            schedule["ages"]["life"],
            json!({"decade_start":6,"decade_end":15,"minor_start":annual})
        );
        assert_eq!(schedule["ages"][next]["decade_start"], 16);
        assert_eq!(result, plain);
    }
    for bad in [
        json!(null),
        json!("forward"),
        json!(""),
        json!(false),
        json!({"male":null}),
    ] {
        q["ziwei"]["limits"] = bad;
        assert_eq!(get(q.clone()), json!({"error":"invalid_request"}));
    }
}

#[test]
fn categories_select_opposite_bazi_periods_on_yang_and_yin_years() {
    for (time, male, female) in [
        ("2016-12-12T08:00:00", "forward", "reverse"),
        ("2017-12-12T08:00:00", "reverse", "forward"),
    ] {
        let mut q = chart(time);
        let mut calc = |rule: &str| {
            q["chart"]["luck"] = json!(rule);
            get(q.clone())
        };
        assert_eq!(calc("male"), calc(male));
        assert_eq!(calc("female"), calc(female));
        assert_ne!(calc("male")["ok"]["luck"], calc("female")["ok"]["luck"]);
    }
}

#[test]
fn axes_use_one_resolved_instant_and_explicit_corrections() {
    let mut q = json!({"axes":{"local":"2000-01-01T20:00:00","zone":{"iana":"Asia/Shanghai"},
        "latitude":51.5,"longitude":0,"ut1_minus_clock_seconds":0.355,"delta_t_seconds":63.829}});
    let result = get(q.clone());
    let a = &result["ok"];
    assert_eq!(a["offset_seconds"], 28800);
    assert_eq!(a["unix_seconds"], 946728000);
    // Independent angular example in docs/astronomy.md.
    assert!((a["tropical"]["ascendant"].as_f64().unwrap() - 24.29054815).abs() < 1e-8);
    assert!((a["lahiri"]["ascendant"].as_f64().unwrap() - 0.43732579).abs() < 1e-8);

    for (field, value, code) in [
        ("latitude", json!(-91), "invalid_latitude"),
        ("latitude", json!(90), "undefined_axes"),
        ("longitude", json!(-181), "invalid_longitude"),
        ("delta_t_seconds", json!(86400), "invalid_time_correction"),
        ("ut1_minus_clock_seconds", json!(null), "invalid_request"),
        ("clock", json!("apparent"), "invalid_request"),
    ] {
        let mut invalid = q.clone();
        invalid["axes"][field] = value;
        assert_eq!(get(invalid), json!({"error":code}));
    }
    q["axes"]["local"] = json!("2024-11-03T01:30:00");
    q["axes"]["zone"] = json!({"iana":"America/Chicago"});
    assert_eq!(get(q.clone()), json!({"error":"ambiguous_time"}));
    q["axes"]["local"] = json!("2024-03-10T02:30:00");
    assert_eq!(get(q), json!({"error":"nonexistent_time"}));
}

#[test]
fn preserve_longitude_across_a_grazing_horizon() {
    // At 70° N, solve sin(local) = −cot(latitude) cot(tilt).
    // The change of branch lies between the first two longitudes.
    let at = |lon: f64| {
        get(
            json!({"axes":{"local":"2000-01-01T00:00:00","zone":{"offset_seconds":0},
            "longitude":lon, "latitude":70,"ut1_minus_clock_seconds":0.355499,
            "delta_t_seconds":63.828501}}),
        )
    };
    let asc = |lon| at(lon)["ok"]["tropical"]["ascendant"].as_f64().unwrap();
    assert!((asc(137.1290407) - 239.30359452).abs() < 1e-7);
    assert!((asc(137.129041) - 59.30359452).abs() < 1e-7);
    assert_eq!(at(137.12904075980651), json!({"error":"undefined_axes"}));
}

#[test]
fn an_estimated_chart_replays_with_its_returned_corrections() {
    let mut site = json!({"local":"2000-01-01T20:00:00","zone":{"iana":"Asia/Shanghai"},
                         "longitude":121.5,"latitude":31.2});
    let mut result = get(json!({"estimated_axes":site}));
    let fields = result["ok"].as_object_mut().unwrap();
    assert_eq!(fields.remove("time_model").unwrap(), "estimated");
    assert_eq!(
        get(json!({"axes":site})),
        json!({"error":"invalid_request"})
    );
    for key in ["delta_t_seconds", "ut1_minus_clock_seconds"] {
        site[key] = fields.remove(key).unwrap();
        assert_eq!(
            get(json!({"estimated_axes":site})),
            json!({"error":"invalid_request"})
        );
    }
    assert_eq!(get(json!({"axes":site})), result);
}

#[test]
fn luminaries_are_geocentric_and_replayable() {
    let mut input = json!({"local":"2000-01-01T20:00:00","zone":{"iana":"Asia/Shanghai"}});
    let ask = |q: &Value| get(json!({"luminaries":q}));
    let result = ask(&input);
    let ok = &result["ok"];
    assert_eq!(ok["ephemeris"], "builtin");
    assert_eq!(ok["time_model"], "estimated");
    assert_eq!(
        ok["nakshatra"],
        json!({"number":15,"name":"Swati","pada":4})
    );
    input["corrections"] = json!({"ut1_minus_clock_seconds":ok["ut1_minus_clock_seconds"],
                                "delta_t_seconds":ok["delta_t_seconds"]});
    let replay = ask(&input);
    assert_eq!(replay["ok"]["time_model"], "explicit");
    assert_eq!(ok["sun"], replay["ok"]["sun"]);
    assert_eq!(ok["moon"], replay["ok"]["moon"]);
    for bad in [Value::Null, json!([0, 0]), json!({"delta_t_seconds":1})] {
        input["corrections"] = bad;
        assert_eq!(ask(&input), json!({"error":"invalid_request"}));
    }
    input.as_object_mut().unwrap().remove("corrections");
    input["local"] = json!("2024-11-03T01:30:00");
    input["zone"] = json!({"iana":"America/Chicago"});
    assert_eq!(ask(&input), json!({"error":"ambiguous_time"}));
    input["zone"] = json!({"offset_seconds":50400});
    input["local"] = json!("1900-01-01T00:00:00");
    assert_eq!(ask(&input), json!({"error":"outside_ephemeris"}));
    input["latitude"] = json!(0);
    assert_eq!(ask(&input), json!({"error":"invalid_request"}));
}

#[test]
fn geometric_states_require_a_kernel_and_explicit_tdb() {
    let input = json!({"naif":301,"center_naif":399,"tdb_seconds":0});
    assert_eq!(
        get(json!({"geometric_state":input}))["error"],
        "ephemeris_required"
    );
    for bad in [
        json!({"naif":301,"center_naif":399,"tt_seconds":0}),
        json!({"naif":301,"center_naif":399,"tdb_seconds":0,"tt_seconds":0}),
        json!([301, 399, 0]),
    ] {
        assert_eq!(
            get(json!({"geometric_state":bad}))["error"],
            "invalid_request"
        );
    }
}

#[test]
fn ten_bodies_require_a_verified_kernel() {
    let input = json!({"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}});
    assert_eq!(
        get(json!({"planets":input})),
        json!({"error":"ephemeris_required"})
    );
    assert_eq!(
        get(json!({"planets":[input]})),
        json!({"error":"invalid_request"})
    );
}

#[test]
fn lunar_node_model_is_explicit() {
    // The clock label represents J2000 TT. See docs/nodes.md.
    let mut q = json!({"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},
        "corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}});
    let r = get(json!({"mean_nodes":q}));
    let pair = &r["ok"];
    assert_eq!(pair["node_model"], "mean_iers_2003");
    assert_eq!(pair["tropical_motion"], "retrograde");
    assert_eq!(pair["lahiri_motion"], "retrograde");
    assert_eq!(pair["ascending"]["latitude_deg"], 0.);
    assert!((pair["ascending"]["tropical_deg"].as_f64().unwrap() - 125.0406850092).abs() < 1e-8);
    assert!((pair["descending"]["lahiri_deg"].as_f64().unwrap() - 281.1874626803).abs() < 1e-8);
    assert_eq!(
        get(json!({"true_nodes":q})),
        json!({"error":"ephemeris_required"})
    );
    q["mode"] = json!("true");
    assert_eq!(
        get(json!({"mean_nodes":q})),
        json!({"error":"invalid_request"})
    );
}

#[test]
fn natal_placements_require_named_site_birth_and_method() {
    let birth = json!({"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}});
    let invalid = json!({"error":"invalid_request"});
    for (op, key, choices) in [
        ("western_natal", "house_system", ["whole_sign", "equal"]),
        ("indian_natal", "node_model", ["mean", "true"]),
    ] {
        let mut site = json!({"birth":birth,"longitude":0,"latitude":51.5});
        assert_eq!(get(json!({op:site})), invalid);
        for choice in choices {
            site[key] = json!(choice);
            assert_eq!(get(json!({op:site})), json!({"error":"ephemeris_required"}));
        }
        for bad in [
            Value::Null,
            json!(1),
            json!("unknown"),
            json!({(choices[0]):null}),
        ] {
            site[key] = bad;
            assert_eq!(get(json!({op:site})), invalid);
        }
        site[key] = json!(choices[0]);
        site["birth"] = json!(["2000-01-01T12:00:00",{"offset_seconds":0}]);
        assert_eq!(get(json!({op:site})), invalid);
        site["birth"] = birth.clone();
        site["birth"]["corrections"] = Value::Null;
        assert_eq!(get(json!({op:site})), invalid);
        site["birth"] = birth.clone();
        site["unexpected"] = json!(true);
        assert_eq!(get(json!({op:site})), invalid);
        assert_eq!(get(json!({op:[birth,0,51.5,choices[0]]})), invalid);
    }
}

#[test]
fn aspects_are_typed_opt_ins() {
    let site = json!({"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}},
                      "latitude":0,"longitude":0});
    let mut west = site.clone();
    west["house_system"] = json!("placidus");
    let mut india = site;
    india["node_model"] = json!("true");
    for (op, mut q, key, valid, wrong) in [
        (
            "western_natal",
            west,
            "aspect_orb_deg",
            json!(0),
            json!(true),
        ),
        (
            "indian_natal",
            india,
            "graha_drishti",
            json!(true),
            json!(0),
        ),
    ] {
        q[key] = valid;
        assert_eq!(get(json!({op:q})), json!({"error":"ephemeris_required"}));
        for bad in [wrong, Value::Null, json!("6"), json!([])] {
            q[key] = bad;
            assert_eq!(get(json!({op:q})), json!({"error":"invalid_request"}));
        }
    }
}

#[test]
fn timeline_options_are_explicit() {
    let birth = json!({"local":"2024-04-01T12:00:00","zone":{"offset_seconds":0}});
    let missing = json!({"error":"ephemeris_required"});
    let invalid = json!({"error":"invalid_request"});
    for year in ["gregorian", "days_360"] {
        assert_eq!(
            get(json!({"vimshottari":{"birth":birth,"year":year}})),
            missing
        );
    }
    for year in [Value::Null, json!(360), json!("auto")] {
        assert_eq!(
            get(json!({"vimshottari":{"birth":birth,"year":year}})),
            invalid
        );
    }
    assert_eq!(get(json!({"vimshottari":{"birth":birth}})), invalid);
    for op in ["tropical_events", "lahiri_events"] {
        let mut events =
            json!({"naif":199,"start_tt_seconds":0,"end_tt_seconds":30,"targets_deg":[]});
        assert_eq!(get(json!({op:events})), missing);
        events["include_signs"] = json!(true);
        assert_eq!(get(json!({op:events})), missing);
        events["include_signs"] = Value::Null;
        assert_eq!(get(json!({op:events})), invalid);
        events["include_signs"] = json!(false);
        events["targets_deg"] = json!([null]);
        assert_eq!(get(json!({op:events})), invalid);
    }
    let solar = json!({"birth":birth,"start_tt_seconds":0,"end_tt_seconds":30});
    let mut moving = solar.clone();
    moving["naif"] = json!(199);
    assert_eq!(get(json!({"solar_returns":solar})), missing);
    assert_eq!(get(json!({"solar_returns":moving})), invalid);
    for op in ["western_transits", "indian_transits", "indian_events"] {
        assert_eq!(get(json!({op:moving})), missing);
        assert_eq!(get(json!({op:solar})), invalid);
        let mut malformed = moving.clone();
        malformed["birth"] = json!(["2024-04-01T12:00:00", {"offset_seconds":0}]);
        assert_eq!(get(json!({op:malformed})), invalid);
    }
}

#[test]
fn sidereal_varga_needs_no_ephemeris() {
    // At 10° Aries the third D30 band starts in Sagittarius. At 35°
    // the second Taurus band rises in Virgo. See docs/nakshatra.md.
    let mut q = json!({"division":30,"longitude_deg":10,"ascendant_deg":35});
    assert_eq!(
        get(json!({"varga":q})),
        json!({"ok":{"division":30,"part":3,"sign":9,"house":4}})
    );
    for (key, bad, code) in [
        ("division", json!(5), "invalid_division"),
        ("division", json!(256), "invalid_request"),
        ("longitude_deg", json!(-1), "invalid_longitude"),
        ("ascendant_deg", json!(360), "invalid_longitude"),
        ("unknown", Value::Null, "invalid_request"),
    ] {
        let mut wrong = q.clone();
        wrong[key] = bad;
        assert_eq!(get(json!({"varga":wrong})), json!({"error":code}));
    }
    q["division"] = Value::Null;
    assert_eq!(get(json!({"varga":q})), json!({"error":"invalid_request"}));
}

#[test]
fn progressions_require_a_method_and_a_kernel() {
    let birth = json!({"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}});
    let invalid = json!({"error":"invalid_request"});
    for (op, mut q) in [
        (
            "western_progressions",
            json!({"birth":birth,"target_tt_seconds":30}),
        ),
        (
            "progression_events",
            json!({"birth":birth,"start_tt_seconds":0,"end_tt_seconds":30,"naif":199}),
        ),
    ] {
        assert_eq!(get(json!({op:q})), invalid);
        for method in [Value::Null, json!("other"), json!({"secondary":null})] {
            q["method"] = method;
            assert_eq!(get(json!({op:q})), invalid);
        }
        for method in ["secondary", "solar_arc"] {
            q["method"] = json!(method);
            assert_eq!(get(json!({op:q})), json!({"error":"ephemeris_required"}));
        }
        q["aspect_orb_deg"] = Value::Null;
        assert_eq!(get(json!({op:q})), invalid);
    }
}

#[test]
fn strength_yogas_and_progressed_houses_are_explicit() {
    let birth = json!({"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}});
    let invalid = json!({"error":"invalid_request"});
    let missing = json!({"error":"ephemeris_required"});
    let mut india = json!({"birth":birth,"longitude":0,"latitude":0,"node_model":"mean"});
    for option in ["vimsopaka", "yogas"] {
        for bad in [Value::Null, json!("true"), json!(1), json!({})] {
            india[option] = bad;
            assert_eq!(get(json!({"indian_natal":india})), invalid);
        }
        india[option] = json!(true);
        assert_eq!(get(json!({"indian_natal":india})), missing);
    }
    let mut q = json!({"birth":birth,"method":"secondary","target_tt_seconds":0});
    for bad in [Value::Null, json!({}), json!([0, 0, "equal", "naibod_ra"])] {
        q["houses"] = bad;
        assert_eq!(get(json!({"western_progressions":q})), invalid);
    }
    q["houses"] =
        json!({"longitude":0,"latitude":0,"house_system":"equal","angle_method":"naibod_ra"});
    assert_eq!(get(json!({"western_progressions":q})), missing);
    for (key, value) in [
        ("angle_method", "solar_arc"),
        ("house_system", "unknown"),
        ("extra", ""),
    ] {
        let mut wrong = q.clone();
        wrong["houses"][key] = json!(value);
        assert_eq!(get(json!({"western_progressions":wrong})), invalid);
    }
}

#[test]
fn relationship_and_shadbala_requests_are_strict() {
    let birth = json!({"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}});
    let site = json!({"birth":birth,"longitude":0,"latitude":51.5});
    let required = json!({"error":"ephemeris_required"});
    let invalid = json!({"error":"invalid_request"});
    assert_eq!(get(json!({"shadbala":site})), required);
    assert_eq!(get(json!({"shadbala":[birth,0,51.5]})), invalid);
    let mut bad = site.clone();
    bad["node_model"] = json!("true");
    assert_eq!(get(json!({"shadbala":bad})), invalid);
    for op in ["western_synastry", "western_composite"] {
        let mut pair = json!({"a":site,"b":site,"house_system":"equal","aspect_orb_deg":0});
        assert_eq!(get(json!({op:pair})), required);
        for key in ["a", "b", "aspect_orb_deg", "house_system"] {
            let mut missing = pair.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert_eq!(get(json!({op:missing})), invalid);
        }
        for (key, value) in [
            ("a", json!([birth, 0, 51.5])),
            ("b", bad.clone()),
            ("aspect_orb_deg", Value::Null),
            ("house_system", json!({"equal":null})),
            ("extra", json!(true)),
        ] {
            let mut q = pair.clone();
            q[key] = value;
            assert_eq!(get(json!({op:q})), invalid);
        }
        pair["house_system"] = json!("placidus");
        let expected = if op == "western_synastry" {
            &required
        } else {
            &invalid
        };
        assert_eq!(get(json!({op:pair})), *expected);
    }
}

#[test]
fn ashtakavarga_and_bhava_only_accept_a_named_site() {
    let birth = json!({"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}});
    for op in ["ashtakavarga", "bhava_bala"] {
        let mut site = json!({"birth":birth,"latitude":30,"longitude":60});
        assert_eq!(get(json!({op:site})), json!({"error":"ephemeris_required"}));
        site["node_model"] = json!("true");
        assert_eq!(get(json!({op:site})), json!({"error":"invalid_request"}));
        assert_eq!(
            get(json!({op:[birth,30,60]})),
            json!({"error":"invalid_request"})
        );
    }
}

#[test]
fn relationship_time_needs_explicit_methods_and_two_independent_sites() {
    let site = json!({"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}},"latitude":0,"longitude":0});
    let invalid = json!({"error":"invalid_request"});
    let required = json!({"error":"ephemeris_required"});
    for (op, mut query) in [
        (
            "western_davison",
            json!({"method":"spherical","aspect_orb_deg":2}),
        ),
        (
            "composite_transits",
            json!({"naif":10,"start_tt_seconds":0,"end_tt_seconds":1}),
        ),
        (
            "composite_transit_chart",
            json!({"target_tt_seconds":0,"aspect_orb_deg":4}),
        ),
        (
            "progressed_synastry",
            json!({"target_tt_seconds":0,"method":"secondary","angle_method":"naibod_ra","aspect_orb_deg":3}),
        ),
    ] {
        query["a"] = site.clone();
        query["b"] = site.clone();
        query["house_system"] = json!("whole_sign");
        assert_eq!(get(json!({op:query})), required);
        for key in query.as_object().unwrap().keys() {
            let mut q = query.clone();
            q.as_object_mut().unwrap().remove(key);
            assert_eq!(get(json!({op:q})), invalid);
            q[key] = Value::Null;
            assert_eq!(get(json!({op:q})), invalid);
        }
        query["house_system"] = json!("placidus");
        let expected = if op.starts_with("composite_") {
            &invalid
        } else {
            &required
        };
        assert_eq!(get(json!({op:query})), *expected);
        query["house_system"] = json!("equal");
        query["a"]["birth"] = json!(["2000-01-01T12:00:00",{"offset_seconds":0}]);
        assert_eq!(get(json!({op:query})), invalid);
        query["a"] = site.clone();
        query["method"] = json!({"spherical":null});
        assert_eq!(get(json!({op:query})), invalid);
    }
}

#[test]
fn observe_requires_a_named_orientation_and_dated_records() {
    let site = json!({"local":"2024-01-01T14:00:00","zone":{"offset_seconds":0},
        "longitude":121.5,"latitude":31.2,"height_m":0,"naif":301});
    let mut input = site.clone();
    let digest = "a".repeat(64);
    let sample = json!({"mjd":60310,"dut1_seconds":0.1,"xp_arcsec":0.2,"yp_arcsec":0.3,
        "dut1_predicted":false,"polar_motion_predicted":false});
    assert_eq!(get(json!({"observe":site}))["error"], "invalid_request");
    for orientation in [
        json!({"estimate":{"xp_arcsec":0,"yp_arcsec":0}}),
        json!({"iers":{"source_sha256":digest,"today":sample}}),
    ] {
        input["orientation"] = orientation;
        assert_eq!(get(json!({"observe":input}))["error"], "ephemeris_required");
    }
    for orientation in [
        json!(null),
        json!({"estimate":null}),
        json!({"estimate":[0,0]}),
        json!({"estimate":{"xp_arcsec":0}}),
        json!({"explicit":{"xp_arcsec":0,"yp_arcsec":0}}),
        json!({"iers":{"source_sha256":digest,"today":[60310,0,0,0,false,false]}}),
        json!({"iers":{"source_sha256":digest,"today":sample,"tomorrow":null}}),
        json!({"iers":{"today":sample}}),
        json!({"estimate":{"xp_arcsec":0,"yp_arcsec":0},"iers":{"source_sha256":digest,"today":sample}}),
    ] {
        input["orientation"] = orientation;
        assert_eq!(get(json!({"observe":input}))["error"], "invalid_request");
    }
}

#[test]
fn local_events_require_a_complete_day_request() {
    let mut q = json!({"local_events":{
        "date":"2024-06-21","naif":10,"longitude":0,"latitude":51.5,"height_m":0,
        "altitude_deg":-6,"radius_km":0,"refraction_deg":0,
        "orientation":{"estimate":{"xp_arcsec":0,"yp_arcsec":0}}
    }});
    assert_eq!(get(q.clone())["error"], "ephemeris_required");
    for key in [
        "orientation",
        "altitude_deg",
        "radius_km",
        "refraction_deg",
        "date",
    ] {
        let mut bad = q.clone();
        bad["local_events"].as_object_mut().unwrap().remove(key);
        assert_eq!(get(bad)["error"], "invalid_request");
    }
    q["local_events"]["zone"] = json!({"offset_seconds":7200});
    assert_eq!(get(q)["error"], "invalid_request");
}
