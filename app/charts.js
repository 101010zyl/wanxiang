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
const stars = { zi_wei:"紫微", tian_ji:"天机", tai_yang:"太阳", wu_qu:"武曲", tian_tong:"天同",
  lian_zhen:"廉贞", tian_fu:"天府", tai_yin:"太阴", tan_lang:"贪狼", ju_men:"巨门", tian_xiang:"天相",
  tian_liang:"天梁", qi_sha:"七杀", po_jun:"破军", wen_chang:"文昌", wen_qu:"文曲", zuo_fu:"左辅", you_bi:"右弼" };
const extraStars = { lu_cun:"禄存", qing_yang:"擎羊", tuo_luo:"陀罗", tian_kui:"天魁", tian_yue:"天钺",
  di_kong:"地空", di_jie:"地劫", huo_xing:"火星", ling_xing:"铃星", tian_ma:"天马" };
const palaces = { life:"命宫", siblings:"兄弟", spouse:"夫妻", children:"子女", wealth:"财帛",
  health:"疾厄", travel:"迁移", friends:"交友", career:"官禄", property:"田宅", fortune:"福德", parents:"父母" };
const roles = { lu:"禄", quan:"权", ke:"科", ji:"忌" };

const unknownZone = "未找到时区。可输入 Asia/Shanghai 或 +08:00。";
function zone(text) {
  const s = text.trim().replace("−", "-");
  if (!s) throw new Error(unknownZone);
  if (!/^[+-]/.test(s)) return { iana:s };
  const parts = /^([+-])([01]\d|2[0-3]):([0-5]\d)(?::([0-5]\d))?$/.exec(s);
  if (!parts) throw new Error("请按 +08:00 或 −05:00 的格式填写偏移。");
  const seconds = Number(parts[2])*3600 + Number(parts[3])*60 + Number(parts[4] || 0);
  if (parts[1] === "-" && !seconds) throw new Error("−00:00 表示偏移未知。请填入已知偏移，若为 UTC 请填 +00:00。");
  return { offset_seconds: parts[1] === "-" ? -seconds : seconds };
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

function ziweiBoard(chart, hourIndex) {
  const {bureau, transformations:t} = chart;
  const ring = [5,6,7,8,4,9,3,10,2,1,0,11];
  const labels = Object.entries(chart.palaces);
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
  return `<section class="paper board" aria-label="紫微十二宫">${board.join("")}
    <div class="center"><p>${t.lunar_year}年 · ${branches[hourIndex]}时</p><strong>${elements[bureau.element]}${"〇一二三四五六"[bureau.number]}局</strong>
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
