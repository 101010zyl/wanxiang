import { initSync, calculate } from "@wanxiang";

const el = id => document.getElementById(id);
const branches = "子丑寅卯辰巳午未申酉戌亥";
const stems = "甲乙丙丁戊己庚辛壬癸";
const elements = { wood:"木", fire:"火", earth:"土", metal:"金", water:"水" };
const gods = { bi_jian:"比肩", jie_cai:"劫财", shi_shen:"食神", shang_guan:"伤官", pian_cai:"偏财",
  zheng_cai:"正财", qi_sha:"七杀", zheng_guan:"正官", pian_yin:"偏印", zheng_yin:"正印" };
const growth = { chang_sheng:"长生", mu_yu:"沐浴", guan_dai:"冠带", lin_guan:"临官", di_wang:"帝旺",
  shuai:"衰", bing:"病", si:"死", mu:"墓", jue:"绝", tai:"胎", yang:"养" };
const pillars = { year:"年", month:"月", day:"日", hour:"时" };
const matches = { stem_combination:"天干五合", branch_combination:"六合", clash:"六冲", harm:"六害",
  break:"六破", punishment:"刑", self_punishment:"自刑", three_harmony:"三合", seasonal_meeting:"三会" };
const errors = {
  invalid_time:"请检查出生日期与时分秒。", invalid_date:"请检查公历日期。",
  out_of_range:"请选择 1900 至 2052 年内的日期。", invalid_offset:"请检查 UTC 偏移。",
  unknown_zone:"未找到时区。可输入 Asia/Shanghai 或 +08:00。", invalid_longitude:"经度须在 −180° 到 180° 之间。",
  nonexistent_time:"该时区因调钟跳过了这个时间，请核对当地出生时间。",
  ambiguous_time:"该时区在这一天有两次这个时间。请将时区换成当时的 UTC 偏移，例如 −05:00 或 −06:00。"
};
const stars = { zi_wei:"紫微", tian_ji:"天机", tai_yang:"太阳", wu_qu:"武曲", tian_tong:"天同",
  lian_zhen:"廉贞", tian_fu:"天府", tai_yin:"太阴", tan_lang:"贪狼", ju_men:"巨门", tian_xiang:"天相",
  tian_liang:"天梁", qi_sha:"七杀", po_jun:"破军", wen_chang:"文昌", wen_qu:"文曲", zuo_fu:"左辅", you_bi:"右弼" };
const extraStars = { lu_cun:"禄存", qing_yang:"擎羊", tuo_luo:"陀罗", tian_kui:"天魁", tian_yue:"天钺",
  di_kong:"地空", di_jie:"地劫", huo_xing:"火星", ling_xing:"铃星", tian_ma:"天马" };
const palaces = { life:"命宫", siblings:"兄弟", spouse:"夫妻", children:"子女", wealth:"财帛",
  health:"疾厄", travel:"迁移", friends:"交友", career:"官禄", property:"田宅", fortune:"福德", parents:"父母" };
const roles = { lu:"禄", quan:"权", ke:"科", ji:"忌" };
const pretty = label => label.replace("T", " ");
const option = id => document.forms[active].elements[id].selectedOptions[0].text;
const hour = el("ziwei").elements.hour;
[...branches].forEach((b, index) => hour.add(new Option(b + "时", index)));
let active = "chart";

function ask(request) {
  const result = JSON.parse(calculate(JSON.stringify(request)));
  if (result.error) throw new Error(errors[result.error] || "计算失败，请检查输入。");
  return result.ok;
}

function zone(text) {
  const s = text.trim().replace("−", "-");
  if (!s) throw new Error(errors.unknown_zone);
  if (!/^[+-]/.test(s)) return { iana:s };
  const parts = /^([+-])([01]\d|2[0-3]):([0-5]\d)(?::([0-5]\d))?$/.exec(s);
  if (!parts) throw new Error("请按 +08:00 或 −05:00 的格式填写偏移。");
  const seconds = Number(parts[2])*3600 + Number(parts[3])*60 + Number(parts[4] || 0);
  return { offset_seconds: parts[1] === "-" ? -seconds : seconds };
}

function offset(seconds) {
  const n = Math.abs(seconds);
  const parts = [Math.floor(n/3600), Math.floor(n/60)%60];
  if (n%60) parts.push(n%60);
  return "UTC" + (seconds < 0 ? "−" : "+") + parts.map(x => String(x).padStart(2,"0")).join(":");
}

// Only the module's finite labels and numeric fields enter table markup.
// Display user-entered labels through textContent.
function pillarGrid({details}) {
  const cell = (s, character) => `<strong class="${s.element}">${character}</strong><small>${s.polarity === "yang" ? "阳" : "阴"}${elements[s.element]}</small>`;
  const row = (label, render, cls="") => `<tr class="${cls}"><th scope="row">${label}</th>${details.pillars.map((p,i) => `<td>${render(p,i)}</td>`).join("")}</tr>`;
  const rows = [
    row("十神", (p,i) => i === 2 ? "日主" : gods[p.stem.ten_god]),
    row("天干", p => cell(p.stem, stems[p.stem.index]), "large"),
    row("地支", p => cell(p.branch, branches[p.branch.index]), "large"),
    row("藏干", p => p.hidden_stems.map(s => `<span><b class="${s.element}">${stems[s.index]}</b> ${gods[s.ten_god]}</span>`).join(""), "hidden-stems"),
    row("星运", p => growth[p.growth.day]),
    row("自坐", p => growth[p.growth.seated]),
    row("空亡", p => p.xun.void_branches.map(i => branches[i]).join("")),
    row("纳音", p => p.na_yin.name),
  ];
  const heading = details.pillars.map(p => `<th scope="col">${pillars[p.position]}柱</th>`).join("");
  const hits = details.interactions.map(hit => {
    const pair = hit.positions.map(pos => pillars[pos]).join(hit.kind === "punishment" ? "→" : "、");
    return `<li>${pair} <b>${matches[hit.kind]}${elements[hit.element] || ""}</b></li>`;
  });
  return `<section class="paper"><table aria-label="四柱排盘"><thead><tr><td></td>${heading}</tr></thead><tbody>${rows.join("")}</tbody></table>
    <div class="hits"><h3>干支关系</h3>${hits.length ? `<ul>${hits.join("")}</ul>` : "未见匹配"}</div></section>`;
}

const category = { male:"男命", female:"女命", manual:"手动" };
const order = { forward:"顺排", reverse:"逆排" };

function periods(luck, utc, mode) {
  if (!luck) return "";
  const { years, months, days, subday_ns } = luck.age;
  const hours = Math.floor(subday_ns / 3.6e12);
  const minutes = Math.floor(subday_ns / 6e10)%60;
  const age = `${years}年${months}个月${days}天${hours}小时${minutes}分`;
  const rows = luck.periods.map(p => `<li><b>${p.pillar}</b><time>${p.local.slice(0,10)}</time><small>${p.local.slice(11)}</small></li>`);
  return `<section class="luck paper"><h3>大运 · ${category[mode]} · ${order[luck.direction]}</h3>
    <p>起运约 ${age}，各运起点沿用出生偏移 ${utc}</p><ol>${rows.join("")}</ol></section>`;
}

function four(data) {
  const time = data.time.length === 5 ? data.time + ":00" : data.time;
  const clock = data.clock === "civil" ? "civil" : { [data.clock]:Number(data.lon) };
  const chart = { local:data.date + "T" + time, zone:zone(data.zone), clock, boundary:data.boundary,
    details:{ earth_growth:data.earth_growth, punishment:data.punishment } };
  if (data.luck) chart.luck = data.luck === "manual" ? data.direction : data.luck;
  const result = ask({chart});
  const utc = offset(result.offset_seconds);
  el("title").textContent = "四柱命盘";
  el("subtitle").textContent = pretty(chart.local) + "  ·  " + utc + "  ·  " + option("clock")
    + (data.clock === "civil" ? "" : " " + data.lon + "°  " + pretty(result.clock));
  el("rules").textContent = [option("boundary"), option("earth_growth"), "三刑" + option("punishment"),
    "星运以日干为准，自坐以本柱天干为准"].join("  ·  ");
  const terms = ask({terms:Number(data.date.slice(0,4))});
  const close = terms.find((t,i) => i%2 === 0 && Math.abs(result.unix_seconds - t.unix_seconds) <= 60);
  const note = close ? '<p class="notice">出生时刻距交节不超过一分钟。记录误差或节气模型变化可能改变' +
    (close.longitude === 315 ? '年柱和月柱' : '月柱') + '，请核对出生时间。</p>' : "";
  el("result").innerHTML = note + pillarGrid(result) + periods(result.luck,utc,data.luck);
}

function natal(data) {
  const date = ask({to_lunar:data.date});
  const n = Number(data.hour);
  const ziwei = {date, hour:n, leap_month:data.leap_month, transformations:data.transformations};
  if (data.limits) ziwei.limits = data.limits;
  if (data.horse) ziwei.auxiliary = {horse:data.horse};
  const chart = ask({ziwei});
  const {bureau, transformations:t} = chart;
  const ring = [5,6,7,8,4,9,3,10,2,1,0,11];
  const labels = Object.entries(chart.palaces);
  const lunar = `农历 ${date.year} 年${date.leap ? "闰" : ""}${date.month} 月 ${date.day} 日 · ${branches[n]}时`;
  const board = ring.map(i => {
    const [key, gz] = labels.find(([,pair]) => pair[1] === branches[i]);
    const occupants = Object.keys(stars).filter(star => chart.stars[star] === i).map(star => {
      const role = Object.keys(roles).find(k => t[k] === star);
      return `<span data-star="${star}">${stars[star]}${role ? `<em>${roles[role]}</em>` : ""}</span>`;
    });
    if (chart.auxiliary) {
      for (const [star,name] of Object.entries(extraStars)) {
        if (chart.auxiliary.stars[star] === i) {
          occupants.push(`<span class="aux" data-star="${star}">${name}</span>`);
        }
      }
    }
    const ages = chart.limits?.ages[key];
    const schedule = ages
      ? `<p class="ages">大限 ${ages.decade_start}–${ages.decade_end}<br>小限 ${ages.minor_start} 起</p>` : "";
    return `<div class="palace ${key}" data-branch="${i}">
      <h3>${palaces[key]}${gz === chart.body ? "<i>身</i>" : ""} <b>${gz}</b></h3>
      <div>${occupants.join("")}</div>${schedule}</div>`;
  });
  const summary = Object.keys(roles).map(k => `<li><em>${roles[k]}</em> ${stars[t[k]]}</li>`).join("");
  const limits = chart.limits;
  const direction = limits
    ? `<p class="directions">${category[limits.sex]} · 大限${order[limits.decade_direction]} · 小限${order[limits.minor_direction]}</p>` : "";
  el("title").textContent = "紫微命盘";
  el("subtitle").textContent = data.date + "  ·  " + lunar;
  el("rules").textContent = "闰月" + option("leap_month") + "  ·  " + option("transformations") + "  ·  " + option("horse");
  if (limits) el("rules").textContent += "  ·  命宫起大限，按虚岁标注。小限自所列岁数起每十二年一次。";
  el("result").innerHTML = `<section class="paper board" aria-label="紫微十二宫">${board.join("")}
    <div class="center"><p>${t.lunar_year}年 · ${branches[n]}时</p><strong>${elements[bureau.element]}${"〇一二三四五六"[bureau.number]}局</strong>
    <p>命宫 ${chart.palaces.life}　身宫 ${chart.body}</p><ul>${summary}</ul>${direction}</div></section>`;
}

function message(text) {
  el("report").hidden = true;
  el("subtitle").textContent = "";
  el("rules").textContent = "";
  el("result").replaceChildren();
  el("status").textContent = text;
  el("status").hidden = false;
}
function draw() {
  const form = el(active);
  if (!form.checkValidity()) return message("请先填好排盘设置。");
  try {
    const data = Object.fromEntries(new FormData(form));
    if (active === "chart") four(data);
    else natal(data);
    el("status").hidden = true;
    el("report").hidden = false;
  } catch (error) {
    message(error.message);
  }
}
function adjust() {
  const fields = el("chart").elements;
  const manual = fields.luck.value === "manual";
  el("manual").hidden = fields.direction.disabled = !manual;
  el("luckHint").textContent = manual ? "手动排运不使用男女规则。"
    : fields.luck.value ? "按年干定顺逆。阳男阴女顺排，阴男阳女逆排。" : "选男命或女命可按年干排大运。";
  const civil = fields.clock.value === "civil";
  el("longitude").hidden = civil;
  el("chart").elements.lon.disabled = civil;
}

try {
  initSync({module:Uint8Array.from(atob("@module"), c => c.charCodeAt(0))});
  for (const form of document.forms) {
    form.addEventListener("submit", event => {
      event.preventDefault();
      draw();
      if (!el("report").hidden && matchMedia("(max-width:760px)").matches) el("view").scrollIntoView();
    });
    form.addEventListener("input", () => {
      adjust();
      message("设置已更改，请重新排盘。");
    });
    form.querySelector(".submit").disabled = false;
  }
  const tabs = document.querySelectorAll("nav button");
  for (const tab of tabs) tab.onclick = () => {
    active = tab.value;
    for (const button of tabs) button.setAttribute("aria-pressed", String(button === tab));
    for (const form of document.forms) form.hidden = form.id !== active;
    adjust();
    draw();
  };
  el("example").onclick = () => { el(active).reset(); adjust(); draw(); };
  el("print").onclick = () => window.print();
  adjust();
  draw();
} catch {
  message("本地模块加载失败，请使用支持 WebAssembly 的现代浏览器打开完整文件。");
}

