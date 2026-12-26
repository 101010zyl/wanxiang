import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import init, { calculate } from "../target/web/wanxiang_bindings.js";

const path = new URL("../target/web/wanxiang_bindings_bg.wasm", import.meta.url);
await init({ module_or_path: await readFile(path) });
const ask = request => JSON.parse(calculate(JSON.stringify(request)));

const chart = {
  local: "2024-02-04T16:30:00",
  zone: { iana: "Asia/Shanghai" },
  clock: { apparent: 116.4 },
  boundary: "split",
  luck: "reverse",
};
const { ok } = ask({ chart });
assert.deepEqual(ok.pillars, ["甲辰", "丙寅", "戊戌", "庚申"]);
assert.equal(ok.luck.periods.length, 8);
assert.equal(ok.luck.jie.unix_seconds, ask({ terms: 2024 }).ok[2].unix_seconds);
const lunar = { year: 2033, month: 11, leap: true, day: 1 };
assert.deepEqual(ask({ to_lunar: "2033-12-22" }), { ok: lunar });
assert.deepEqual(ask({ to_gregorian: lunar }), { ok: "2033-12-22" });
const same = ask({ ziwei: { date: lunar, hour: 0, leap_month: "repeat" } }).ok;
const next = ask({ ziwei: { date: lunar, hour: 0, leap_month: "following" } }).ok;
assert.equal(same.palaces.life, "甲子");
assert.equal(next.palaces.life, "乙丑");
assert.equal(next.stars.zuo_fu, 3);
assert.equal(Object.keys(same.stars).length, 18);
chart.local = "2024-11-03T01:30:00";
chart.zone = { iana: "America/Chicago" };
assert.deepEqual(ask({ chart }), { error: "ambiguous_time" });
