use serde_json::{Value, json};
use wanxiang_bindings::calculate;

fn get(q: Value) -> Value {
    serde_json::from_str(&calculate(&q.to_string())).unwrap()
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
