import { initSync, calculate, load_de440s } from "@wanxiang";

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
  invalid_time:"请检查日期与时分秒。", invalid_date:"请检查公历日期。",
  out_of_range:"请选择 1900 至 2052 年内的日期。", invalid_offset:"请检查 UTC 偏移。",
  unknown_zone:"未找到时区。可输入 Asia/Shanghai 或 +08:00。", invalid_longitude:"经度须在 −180° 到 180° 之间。",
  invalid_latitude:"纬度须在 −90° 到 90° 之间。",
  undefined_axes:"此时此地无法确定上升点。请核对时间与经纬度，地理两极无法排出四轴。",
  undefined_houses:"此时此地无法计算 Placidus 宫头。可手动改选整宫制或等宫制。",
  invalid_aspect:"请输入 0° 至 10° 的相位容许度。",
  invalid_event_search:"查询时段超出可计算范围，请核对起点和终点。",
  unsupported_latitude:"出生时间扫描只支持南纬 66° 到北纬 66° 之间的地点。",
  unreadable:"无法读取星历文件，请重新选择。",
  invalid_ephemeris:"星历文件校验失败。请选择完整的 JPL 原版 de440s.bsp。",
  outside_ephemeris:"此时刻超出日月星历的覆盖范围。请改用 JPL DE440s 或核对日期与时区。",
  nonexistent_time:"该时区因调钟跳过了这个时间，请核对当地时间。",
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

function ask(request, kernel) {
  const text = JSON.stringify(request);
  const result = JSON.parse(kernel ? kernel.calculate(text) : calculate(text));
  if (result.error) throw new Error(errors[result.error] || "计算失败，请检查输入。", {cause:result.error});
  return result.ok;
}

function zone(text) {
  const s = text.trim().replace("−", "-");
  if (!s) throw new Error(errors.unknown_zone);
  if (!/^[+-]/.test(s)) return { iana:s };
  const parts = /^([+-])([01]\d|2[0-3]):([0-5]\d)(?::([0-5]\d))?$/.exec(s);
  if (!parts) throw new Error("请按 +08:00 或 −05:00 的格式填写偏移。");
  const seconds = Number(parts[2])*3600 + Number(parts[3])*60 + Number(parts[4] || 0);
  if (parts[1] === "-" && !seconds) throw new Error("−00:00 表示偏移未知。请填入已知偏移，若为 UTC 请填 +00:00。");
  return { offset_seconds: parts[1] === "-" ? -seconds : seconds };
}

function civilInput(data) {
  const time = data.time.length === 5 ? data.time + ":00" : data.time;
  return { local:data.date + "T" + time, zone:zone(data.zone) };
}

function offset(seconds, base="UTC") {
  const n = Math.abs(seconds);
  const parts = [Math.floor(n/3600), Math.floor(n/60)%60];
  if (n%60) parts.push(n%60);
  return base + (seconds < 0 ? "−" : "+") + parts.map(x => String(x).padStart(2,"0")).join(":");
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
  const clock = data.clock === "civil" ? "civil" : { [data.clock]:Number(data.lon) };
  const chart = { ...civilInput(data), clock, boundary:data.boundary,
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

const signs = ["白羊","金牛","双子","巨蟹","狮子","处女","天秤","天蝎","射手","摩羯","水瓶","双鱼"];
const bodyNames = { 10:"太阳", 301:"月亮", 199:"水星", 299:"金星", 4:"火星", 5:"木星",
  6:"土星", 7:"天王星", 8:"海王星", 9:"冥王星" };
const motions = { direct:"顺行", retrograde:"逆行", unresolved:"待定" };

function signed(value, places) {
  const n = Math.abs(value);
  // Retain the sign of tiny rates near a station without printing negative zero.
  const text = n > 0 && n < 0.5 * 10**-places ? n.toExponential(2) : n.toFixed(places);
  return (value < 0 ? "−" : "+") + text;
}

function rateLabel(speed, motion) {
  const value = signed(speed, 6);
  // Do not round a resolved speed onto the inclusive station threshold.
  const bound = motion !== "unresolved" && value.slice(1) === "0.000010"
    ? (speed < 0 ? "&lt;" : "&gt;") : "";
  return `${motions[motion]} ${bound}${value}°/日`;
}

// Truncate both readings so a point just inside a sign never displays 30°.
const degrees = (angle, circle=360) => (Math.floor(angle*1000)%(circle*1000)/1000).toFixed(3) + "°";
function inSign(angle) {
  return `<strong>${signs[Math.floor(angle/30)]}座</strong> ${degrees(angle,30)}`;
}

function position(angle, speed, motion) {
  const rate = motion ? ` <span class="motion ${motion}">${rateLabel(speed, motion)}</span>` : "";
  return `<td>${inSign(angle)}<small>黄经 ${degrees(angle)}${rate}</small></td>`;
}

function movingRow(body) {
  const {naif, latitude_deg} = body;
  const center = naif >= 4 && naif <= 9 ? "系统质心" : "天体中心";
  return `<tr data-naif="${naif}"><th scope="row">${bodyNames[naif]} <span>${center}</span>
    <small>${signed(latitude_deg,4)}°</small></th>
    ${position(body.tropical_deg, body.tropical_deg_per_day, body.tropical_motion)}
    ${position(body.lahiri_deg, body.lahiri_deg_per_day, body.lahiri_motion)}</tr>`;
}

function motionNotice(bodies) {
  const names = test => bodies.filter(test).map(b => bodyNames[b.naif]).join("、");
  const near = names(b => b.near_sun);
  const slow = names(b => b.tropical_motion === "unresolved" || b.lahiri_motion === "unresolved");
  const messages = [];
  if (near) messages.push(`${near}与太阳中心的角距不超过 0.30°。日面附近的视位置和速度对光线偏折模型敏感。`);
  if (slow) messages.push(`${slow}的顺逆行可能随时刻或模型改变。黄经速度的绝对值不超过 0.00001°/日时，该黄道标为待定。`);
  return messages.length ? `<p class="notice">${messages.join(" ")}</p>` : "";
}

function signScale(angle, shift, label) {
  // One sign spans 120 units. Keep the same point fixed on both scales.
  const i = Math.floor(angle/30);
  const x = 86 + 4*(angle%30);
  const scale = (start, y, dy, a, b) => `<g transform="translate(${start},${y})">
    <path d="M0 -5V5M0 0H240M120 -5V5M240 -5V5" stroke="currentColor"/>
    <text x="60" y="${dy}">${a}座</text><text x="180" y="${dy}">${b}座</text></g>`;
  return `<svg viewBox="0 0 340 112" aria-hidden="true" text-anchor="middle">
    <text x="21" y="36">回归</text>${scale(86,31,-12,signs[i],signs[(i+1)%12])}
    <text x="21" y="86">恒星</text>${scale(86+4*shift-120,81,25,signs[(i+11)%12],signs[i])}
    <g transform="translate(${x},0)" fill="var(--red)">
      <path d="M0 31l-5 10h10zM0 81l-5 -10h10z"/><text y="61">${label}</text>
    </g></svg>`;
}

function boundaryNotice(sun, moon) {
  const near = [];
  const check = (name, degrees, step, margin) => {
    const distance = Math.abs(degrees - Math.round(degrees/step)*step)*3600;
    if (distance <= margin) near.push(`${name}相距约 ${distance.toFixed(2)}″（提醒范围 ${margin}″）`);
  };
  check("太阳与回归黄道的星座分界（每 30°）", sun.tropical_deg, 30, 1);
  check("太阳与恒星黄道的星座分界（每 30°）", sun.lahiri_deg, 30, 1);
  check("月亮与回归黄道的星座分界（每 30°）", moon.tropical_deg, 30, 20);
  check("月亮与月宿的足分界（每 3°20′）", moon.lahiri_deg, 10/3, 20);
  return near.length ? `<p class="notice">${near.join("。")}。请核对时刻和星历，提醒范围不代表精度。</p>` : "";
}

function skyHeader(civil, site, a) {
  const history = a.time_model === "historical";
  const shift = offset(a.offset_seconds, history ? "UT1" : "UTC");
  const place = (n, plus, minus) => (n < 0 ? minus : plus) + Math.abs(n) + "°";
  const lon = site && place(site.longitude,"东经","西经");
  const lat = site && place(site.latitude,"北纬","南纬");
  el("subtitle").textContent = [pretty(civil.local), civil.zone.iana, shift, lon, lat].filter(Boolean).join("  ·  ");
  const time = history ? "历史换算 · 扣除时区偏移后按 UT1 计（修正 0 秒）"
    : `UT1 − UTC ≈ ${a.ut1_minus_clock_seconds.toFixed(3)} 秒`;
  el("rules").textContent = `${time}  ·  ΔT（TT − UT1）≈ ${a.delta_t_seconds.toFixed(3)} 秒  ·  按 Skyfield 采样表估算`;
  const polar = site && Math.abs(site.latitude) >= 66
    ? '<p class="notice">在高纬度地区，时间或位置的微小误差可能使上升点和下降点互换。</p>' : "";
  const forecast = a.time_model === "projected"
    ? '<p class="notice">此日期使用推算的地球自转数据，假设不再增加闰秒。实际时差可能改变结果。</p>' : "";
  const [sun, moon] = a.bodies || [a.sun, a.moon];
  return polar + forecast + boundaryNotice(sun, moon) + (a.bodies ? motionNotice(a.bodies) : "");
}

function axes(data, kernel) {
  if (Boolean(data.longitude) !== Boolean(data.latitude)) {
    throw new Error("请同时填写经度和纬度，或同时留空以略过四轴。");
  }
  const civil = civilInput(data);
  const site = data.longitude ? {longitude:Number(data.longitude), latitude:Number(data.latitude)} : null;
  if (data.mode !== "compare") {
    if (!site) throw new Error("本命盘需要出生地经度和纬度。");
    return natalReport(data, {birth:civil, ...site}, kernel);
  }
  const angles = site && ask({estimated_axes:{...civil,...site}});
  const a = kernel ? ask({planets:civil}, kernel) : ask({luminaries:civil});
  const [sun, moon, ...planets] = a.bodies || [a.sun, a.moon];
  const n = a.nakshatra;
  const row = (name, code, tropical, lahiri) => `<tr><th scope="row">${name}<small>${code}</small></th>
    ${position(tropical)}${position(lahiri)}</tr>`;
  const axis = (key, name, code) => row(name, code, angles.tropical[key], angles.lahiri[key]);
  const point = angles ? "上升点" : "月亮";
  const model = kernel ? "地心视位置 · JPL DE440s（本地校验通过）" : "地心日月 · 内置近似模型 EPV00 / Moon98";
  el("title").textContent = (kernel ? "天体" : "日月") + (angles ? "与四轴对照" : "黄经对照");
  const lights = kernel ? movingRow(sun) + movingRow(moon)
    : row("太阳","Sun",sun.tropical_deg,sun.lahiri_deg) + row("月亮","Moon",moon.tropical_deg,moon.lahiri_deg);
  el("result").innerHTML = skyHeader(civil, site, a) + `
    <p class="ephemeris"><b>${model}</b> ${kernel ? "顺逆行按各自的黄经速度判断。" : ""}靠近分界时，时刻或模型误差可能改变星座、月宿或足。</p>
    <section class="paper angles">
    <table aria-label="双黄道黄经对照"><thead><tr><th scope="col">位置${kernel ? "<small>地心黄纬</small>" : ""}</th>
      <th scope="col">回归黄道<small>西洋 · Tropical</small></th><th scope="col">恒星黄道<small>印度 · Lahiri</small></th>
    </tr></thead><tbody class="luminaries">${lights}</tbody>
    ${kernel ? `<tbody class="planets">${planets.map(movingRow).join("")}</tbody>` : ""}
    ${angles ? `<tbody class="axes">
      ${axis("ascendant","上升","ASC")}${axis("descendant","下降","DSC")}
      ${axis("midheaven","天顶","MC")}${axis("imum_coeli","天底","IC")}
    </tbody>` : ""}</table>
    <div class="nakshatra"><h3>月宿 · 第 ${n.number} 宿 ${n.name} · 第 ${n.pada} 足</h3>
      <p>按月亮的 Lahiri 恒星黄经定位。黄道等分为 27 宿，每宿 13°20′，再分为 4 足，每足 3°20′。</p></div>
    <div class="origins"><div><h3>黄道起点相差 ${a.lahiri_deg.toFixed(3)}°</h3>
      <p>回归黄道以春分点为起点。用回归黄经减去此时的 Lahiri 岁差值，若为负数再加 360°，就得到恒星黄经。</p>
      <p>每个星座占 30°。图中${point}的位置不变，星座分界随起点移动。</p></div>
      ${signScale(angles ? angles.tropical.ascendant : moon.tropical_deg, a.lahiri_deg, point)}</div></section>`;
}

function message(text) {
  el("save").hidden = true;
  el("save").onclick = null;
  el("report").hidden = true;
  el("subtitle").textContent = "";
  el("rules").textContent = "";
  el("result").replaceChildren();
  el("status").textContent = text;
  el("status").hidden = false;
}
// A later edit, tab change or reset supersedes a pending read or search.
let revision = 0;
let loaded, wasmModule;
function discardKernel() {
  loaded?.handle?.free();
  loaded?.worker?.terminate();
  loaded?.cancel?.();
  loaded = undefined;
}
function cancelPending() {
  ++revision;
  if (loaded?.cancel) discardKernel();
  el("stop").hidden = true;
}
async function draw() {
  cancelPending();
  const current = revision;
  const form = el(active);
  el("save").hidden = true;
  el("save").onclick = null;
  if (!form.checkValidity()) return message("请先填好排盘设置。");
  try {
    const data = Object.fromEntries(new FormData(form));
    if (active === "chart") four(data);
    else if (active === "ziwei") natal(data);
    else if (data.mode !== "compare" || data.ephemeris === "de440s") {
      const file = form.elements.kernel.files[0];
      if (!file) throw new Error("请先选择本地 de440s.bsp 文件。仅对照日月时可切换到内置星历。");
      if (file.size !== 32726016) throw new Error(errors.invalid_ephemeris);
      const search = data.mode === "timeline" || data.mode === "sensitivity";
      if (loaded && (loaded.file !== file || Boolean(loaded.worker) !== search)) discardKernel();
      if (search) {
        const query = searchRequests(data);
        message("正在计算，修改输入或切换页面可中止查询。");
        el("stop").hidden = false;
        const results = await searchEvents(file, query.requests);
        if (current !== revision) return;
        timeReport(data, query, results);
      } else {
        if (!loaded) {
          message("正在读取并校验本地星历…");
          const bytes = await file.arrayBuffer().catch(() => null);
          if (current !== revision) return;
          if (!bytes) throw new Error(errors.unreadable);
          const handle = load_de440s(new Uint8Array(bytes));
          if (!handle) throw new Error(errors.invalid_ephemeris);
          loaded = {file, handle};
        }
        axes(data, loaded.handle);
      }
    } else axes(data);
    el("status").hidden = true;
    el("report").hidden = false;
    return true;
  } catch (error) {
    if (current === revision) message(error.message);
  } finally {
    if (current === revision) el("stop").hidden = true;
  }
}
const movingBodies = [10,301,199,299,4,5,6,7,8,9];
const searchFields = el("axes").elements;
for (const id of movingBodies) searchFields.moving.add(new Option(bodyNames[id], id, id === 199, id === 199));
let previousMode;
const exampleWindow = ["2024-03-01T00:00","2024-06-01T00:00"];
const windows = {timeline:exampleWindow};
function adjustWindow(mode) {
  const {start,end,date,time} = searchFields;
  if (previousMode === mode) return;
  if (previousMode === "timeline" || previousMode === "sensitivity") windows[previousMode] = [start.value,end.value];
  previousMode = mode;
  if (mode === "sensitivity" && !windows.sensitivity) {
    // Suggest a pair of wall-clock labels. Resolve each in the chosen zone at submission.
    const center = Date.parse(date.value + "T" + time.value + "Z");
    windows.sensitivity = [-1,1].map(sign => {
      if (!Number.isFinite(center)) return "";
      const label = new Date(center + sign*1800000).toISOString().slice(0,19);
      return label < start.min ? start.min : label > end.max ? end.max : label;
    });
  }
  if (windows[mode]) [start.value,end.value] = windows[mode];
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
  const {mode, ephemeris, kernel, longitude, latitude, date, time, aspect_orb_deg} = searchFields;
  const compare = mode.value === "compare";
  const timeline = mode.value === "timeline";
  const sensitivity = mode.value === "sensitivity";
  adjustWindow(mode.value);
  for (const [name, show] of [["western",mode.value === "western" || sensitivity],
       ["indian",mode.value === "indian"], ["window",timeline || sensitivity], ["timeline",timeline]]) {
    const group = el(name + "-options");
    group.disabled = group.hidden = !show;
  }
  for (const field of [date,time,aspect_orb_deg]) field.disabled = field.parentElement.hidden = sensitivity;
  for (const field of [longitude,latitude]) field.disabled = field.parentElement.hidden = timeline;
  el("window-hint").textContent = sensitivity
    ? "输入可能的出生时间范围。最长 24 小时，限南北纬 66° 以内。"
    : "与出生时间共用时区。最长 366 天。始终查询太阳返照和印度大运。";
  el("coordinates").hidden = !compare;
  longitude.required = latitude.required = !compare && !timeline;
  el("source").hidden = ephemeris.disabled = !compare;
  if (!compare && kernel.files.length) ephemeris.value = "de440s";
  el("axes").querySelector(".submit").textContent = timeline ? "查询行运" : sensitivity ? "查找分界" : compare ? "对照黄经" : "排本命盘";
  el("kernel").hidden = kernel.disabled = compare && ephemeris.value === "builtin";
  if (kernel.disabled) kernel.value = "";
  if (loaded && loaded.file !== kernel.files[0]) discardKernel();
}

try {
  wasmModule = new WebAssembly.Module(Uint8Array.from(atob("@module"), c => c.charCodeAt(0)));
  initSync({module:wasmModule});
  window.addEventListener("pagehide", () => { cancelPending(); discardKernel(); });
  el("stop").onclick = () => { cancelPending(); message("已取消计算。"); };
  for (const form of document.forms) {
    form.addEventListener("submit", async event => {
      event.preventDefault();
      if (await draw() && matchMedia("(max-width:760px)").matches) el("view").scrollIntoView();
    });
    form.addEventListener("input", event => {
      cancelPending();
      if (form.id === "axes" && ["date","time"].includes(event.target.name)) delete windows.sensitivity;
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
  el("example").onclick = () => {
    if (active === "axes") {
      previousMode = undefined;
      delete windows.sensitivity;
      windows.timeline = exampleWindow;
    }
    el(active).reset(); adjust(); draw();
  };
  el("print").onclick = () => window.print();
  adjust();
  draw();
} catch {
  message("本地模块加载失败，请使用支持 WebAssembly 的现代浏览器打开完整文件。");
}

