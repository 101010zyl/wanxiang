import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

const source = await readFile(new URL("periods.js", import.meta.url), "utf8");
const periodPanel = runInNewContext(source + "\nperiodPanel", {
  natalNames: {ketu:"计都", 299:"金星", 10:"太阳", 301:"月亮", 4:"火星", rahu:"罗睺", 5:"木星", 6:"土星", 199:"水星"},
});

// docs/vimshottari.md uses 360-day years here, with about one day of Ketu left at birth.
const lords = ["ketu", "venus", "sun", "moon", "mars", "rahu", "jupiter", "saturn", "mercury"];
const years = [7, 20, 6, 10, 7, 18, 16, 19, 17];
const day = 86400e6;
function cycle(balance) {
  let end_us = balance - 7 * 360 * day;
  const mahadashas = lords.map((lord, i) => {
    const start_us = end_us;
    const antardashas = lords.map((_, j) => {
      const k = (i + j) % 9;
      const start_us = end_us;
      end_us += years[i] * years[k] * 3 * day; // 360 / 120 days per year pair.
      return {lord:lords[k], start_us, end_us};
    });
    return {lord, start_us, end_us, antardashas};
  });
  return {mahadashas, year_seconds:360 * 86400, nakshatra:{number:1, name:"Ashwini", pada:4}};
}

const birth = -86335.816;
const find = (start, end, balance = day) => periodPanel(cycle(balance), birth, start, end, String);
// Adding 86400 to the birth TT lands just below 64.184 in binary64.
assert.deepEqual([find(63.184, 64.184).rows.length, find(64.184, 65.184).rows.length], [0, 1]);
for (const delta of [-1, 0, 1]) {
  const {rows, html} = find(64.184, 65.184, day + delta);
  assert.equal(rows.length, delta < 0 ? 0 : 1);
  if (rows.length) assert.equal(rows[0].tt, delta === 0 ? 64.184 : birth + (day + delta) / 1e6);
  const active = delta > 0 ? "计都大运 · 水星分运" : "金星大运 · 金星分运";
  assert.ok(html.includes("查询起点为" + active));
  const exact = find(64.184 + delta / 1e6, 65.184, day + delta);
  assert.equal(exact.rows[0].tt, 64.184 + delta / 1e6);
  assert.ok(exact.html.includes("查询起点为金星大运 · 金星分运"));
  // Both ends of a shared edge must display the original endpoint.
  for (const panel of [exact, find(63, 64.184 + delta / 1e6, day + delta)]) {
    assert.ok(panel.html.includes(`<td>${64.184 + delta / 1e6}</td>`));
  }
  assert.equal(find(63.184, 64.184, day + delta).rows.length, delta < 0 ? 1 : 0);
}

// The cycle begins seven 360-day years before Venus, well before birth.
const first = 64.184 - 7 * 360 * 86400;
const before = find(first - 1e-6, first), at = find(first, first + 1e-6);
assert.ok(before.html.includes("查询区间超出本轮"));
assert.equal(before.rows.length, 0);
assert.ok(!at.html.includes("查询区间超出本轮"));
assert.equal(at.rows.length, 1);

// The cycle ends 113 years after Venus begins. A single subtraction
// of these two TT values rounds the elapsed microseconds up by one.
const late = end => periodPanel(cycle(day + 14), -2199999935.816, 1314838463, end, String);
assert.ok(!late(1314838464.184014).html.includes("查询区间超出本轮"));
assert.ok(late(1314838464.184015).html.includes("查询区间超出本轮"));
