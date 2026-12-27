// Only finite engine labels and validated numeric values go into chart markup.
// User-entered zone labels and civil dates are always displayed via textContent.
const get = id => document.getElementById(id);
const form = get("birth"), fields = form.elements;
const sign = x => signs[Math.floor(x/30)]+"座";
const num = x => x.toFixed(3);
const orb = x => x>0 && x<.001 ? "&lt;0.001°" : num(x)+"°";
const errors = {
  invalid_time:"请检查时分秒。",invalid_date:"请检查公历日期。",out_of_range:"日期超出计算范围，请核对 1900 至 2052 年的日期和时区。",
  unknown_zone:unknownZone,invalid_offset:"请检查 UTC 偏移。",ambiguous_time:"当地有两个这样的时刻。请改填当时实际的 UTC 偏移，例如 −05:00 或 −06:00。",
  nonexistent_time:"时钟调整跳过了该时刻，请核对当地时间。",invalid_longitude:"请核对经度。",invalid_latitude:"请核对纬度。",
  undefined_houses:"Placidus 在此处无解。可修改排法，选择整宫制或等宫制。",
  undefined_axes:"此时此地无法确定上升点，请核对经纬度。",unsupported_latitude:"纬度超出南北纬 66°，无法扫描。",
  invalid_event_search:"此时段无法扫描，请核对时间范围和宫制。",undefined_solar_day:"无法界定完整太阳日。",
  outside_ephemeris:"此时刻超出星历覆盖范围。",duration:"请让终点晚于起点，间隔最多 86,400 TT 秒。调钟、闰秒或早期时标差异可使整日超限，请缩短范围。",
  hypothesis:"假设出生时间必须在所选时段内，且早于终点。",unreadable:"无法读取本地星历，请重新选择。",
  network:"站内星历加载失败。可重试或改选本地文件。",invalid_ephemeris:"星历校验失败，请重新加载原版 DE440s。",
  worker:"计算模块未能运行，请刷新页面后重试。"
};
const explain = code => errors[code] || "当前条件无法计算此项，请核对输入。";
const systems = ["八字","紫微斗数","西洋占星","印度占星"];
const houses = {whole_sign:"整宫制",equal:"等宫制",placidus:"Placidus"};
const clocks = {civil:"民用时间",mean:"平太阳时",apparent:"真太阳时"};
const tables = {quan_shu:"紫微斗数全书",dou_shu_juan:"斗数卷五",yun_zhong_qing:"云中清"};
let report, worker, busy=false, source, sampleTime, selected;
const small = s => `<p class="hint">${s}</p>`;
const table = (title,head,rows) => `<div class="scroll"><table aria-label="${title}"><thead><tr>${head.map(h=>`<th scope="col">${h}</th>`).join("")}</tr></thead><tbody>${rows.map(([h,...r])=>`<tr><th scope="row">${h}</th>${r.map(x=>`<td>${x}</td>`).join("")}</tr>`).join("")}</tbody></table></div>`;

function dial(lights) {
  const {moon,lahiri_deg:shift}=lights;
  const angle=moon.tropical_deg, sid=moon.lahiri_deg;
  const gold="#f5d592", mint="#a8e1d6";
  function xy(r,a) {
    const rad=(257-a)*Math.PI/180;
    return [r*Math.cos(rad),r*Math.sin(rad)];
  }
  const line=(r,R,a,c,w=1)=>`<path d="M${xy(r,a)}L${xy(R,a)}" stroke="${c}" stroke-width="${w}"/>`;
  let svg=`<g fill="none" stroke="#63847f">${[72,84,119,155,168].map(r=>`<circle r="${r}"/>`).join("")}</g>`;
  for(let j=0;j<120;j++) svg+=line(j%10?j%5?163:159:155,168,j*3,"#b7b69a",j%10?.6:1.5);
  for(const [origin,r,R,color,pos] of [[0,119,155,gold,angle],[shift,84,119,mint,sid]]) {
    const id=Math.floor(pos/30), a=origin+id*30, radius=(r+R)/2;
    svg+=`<path d="M${xy(radius,a)}A${radius} ${radius} 0 0 0 ${xy(radius,a+30)}" fill="none" stroke="${color}" stroke-width="${R-r-1}"/>`;
    signs.forEach((name,j)=>{
      const [x,y]=xy(radius,j*30+15+origin);
      svg+=line(r,R,j*30+origin,"#628079",.85)+`<text x="${x}" y="${y}" fill="${j===id?"#0d3137":color}" font-size="14" text-anchor="middle" dominant-baseline="central">${name}</text>`;
    });
  }
  svg+=line(55,84,angle,gold,1.7)+line(155,174,angle,gold,1.7);
  for(const radius of [83,118,156]){
    const [x,y]=xy(radius,angle);
    svg+=`<circle cx="${x}" cy="${y}" r="2.6" fill="${gold}" stroke="#183842"/>`;
  }
  get("dial").innerHTML=svg+`<g fill="#f3d99a"><path d="M-6 -47A17 17 0 1 0 12 -20 A20 20 0 0 1 -6 -47"/><path d="M12-46l1.6 5 5 1.5-5 1.5-1.6 5-1.6-5-5-1.5 5-1.5Z"/></g>
    <text y="9" text-anchor="middle" font-size="21" fill="#fbf3d9">${report.resolved.instant.local.slice(11,16)}</text>
    <text y="32" text-anchor="middle" font-size="13" fill="#b3d7d1">当地时间</text>`;
  get("trop").textContent=sign(angle)+" "+degrees(angle);
  get("sid").textContent=sign(sid)+" "+degrees(sid);
  get("why").textContent=`月亮的位置相同。回归黄道从春分点量起，减去 Lahiri 岁差值 ${degrees(shift)}${angle<shift?"，再加 360°":""}，就得到恒星黄经。两套刻度下，月亮${sign(angle)===sign(sid)?"仍在同一星座。":"落在不同星座。"}`;
}

function summaries(r) {
  const a=r.chart.ok,z=r.ziwei.ok,w=r.west?.ok,i=r.india?.ok;
  const l=r.lights.ok, axes=r.axes?.ok;
  const stem=a?.details.pillars[2].stem;
  const lines=[
    a ? `日主是${a.pillars[2][0]}${elements[stem.element]}，生于${a.pillars[1][1]}月。` : explain(r.chart.error),
    z ? `命宫在${z.palaces.life[1]}，身宫${z.body===z.palaces.life?"与命宫同宫":"与"+palaces[Object.keys(z.palaces).find(k=>z.palaces[k]===z.body)]+"宫同在"+z.body[1]}。` : explain(r.ziwei.error),
    w ? `上升${sign(w.tropical.ascendant)}，月亮在${sign(w.bodies[1].tropical_deg)}第 ${w.bodies[1].house} 宫。` : null,
    i ? `上升${signs[i.ascendant.d1_sign-1]}座，月亮在${signs[i.bodies[1].d1_sign-1]}座第 ${i.bodies[1].d1_house} 宫。` : null
  ];
  for (const [index,key,origin] of [[2,"west","tropical"],[3,"india","lahiri"]]) {
    if (lines[index]) continue;
    const error=r[key]?.error || r.axes?.error;
    lines[index]=error ? explain(error) : !l ? explain(r.lights.error) :
      (axes?"上升"+sign(axes[origin].ascendant)+"，":"")+"月亮在"+sign(l.moon[origin+"_deg"])+"。"+(r.input.site?"日月简表":"补充地点可看宫位");
  }
  return lines;
}

function bazi(r) {
  const a=r.chart.ok, input=r.input;
  if(!a) return explain(r.chart.error);
  const rollover={midnight:"零点换日",zi_start:"子初换日",split:"晚子时日不换，时按次日"};
  return `<p>四柱依次为${a.pillars.join("、")}。日柱的天干「${a.pillars[2][0]}」为日主，月柱的地支「${a.pillars[1][1]}」为月支。</p>`+
    small(`${clocks[input.clock]} · ${a.clock.replace("T"," ")} · ${rollover[input.boundary]}。月柱按交节瞬间划分，太阳时校正只影响日柱和时柱。土随火，三刑按闭环。`)+
    pillarGrid(a)+periods(a.luck,offset(a.offset_seconds),input.direction?"manual":input.sex)+
    (r.luckError?small("大运未排出。"+explain(r.luckError)):"");
}

function lunarDate(date) {
  return `农历 ${date.year} 年${date.leap?"闰":""}${date.month} 月 ${date.day} 日`;
}

function ziwei(r) {
  const z=r.ziwei.ok, {date,label,hour}=r.resolved, input=r.input;
  if(!z) return explain(r.ziwei.error);
  return `<p>出生瞬间换算到东八区为 ${label.replace("T"," ")}。按${input.early?"子初":"零点"}换日，采用 ${date}，${lunarDate(r.lunar.ok)}，${branches[hour]}时。</p>`+
    small(`命宫${z.palaces.life}，身宫${z.body}。四化按《${tables[input.table]}》，闰月按${input.leap==="repeat"?"本月":"下月"}，天马按生年。${z.limits?"大小限按虚岁标注，小限每十二年一次。":""}`)+ziweiBoard(z,hour);
}

const axes=[["上升","ascendant"],["下降","descendant"],["天顶","midheaven"],["天底","imum_coeli"]];
function skyTable(r) {
  const l=r.lights.ok;
  if (!l && !r.axes?.ok) return explain(r.lights.error);
  const a=r.axes?.ok;
  const rows=l?[["太阳",l.sun.tropical_deg,l.sun.lahiri_deg],["月亮",l.moon.tropical_deg,l.moon.lahiri_deg]]:[];
  if (a) for (const [name,k] of axes) rows.push([name,a.tropical[k],a.lahiri[k]]);
  return table("黄经对照",["位置","回归黄道","恒星黄道"],rows.map(([name,x,y])=>[name,inSign(x),inSign(y)])) +
    small(!l ? explain(r.lights.error) : `月亮在第 ${l.nakshatra.number} 宿 ${l.nakshatra.name} 第 ${l.nakshatra.pada} 足。${r.input.site?"完整盘需要有效的星历和可解的宫位。":"修改资料并填写经纬度后可计算上升和宫位。"}`);
}

function western(r) {
  const w=r.west?.ok;
  if (!w) return skyTable(r);
  const bodies=w.bodies.map(p=>[bodyNames[p.naif],inSign(p.tropical_deg),p.house,rateLabel(p.tropical_deg_per_day,p.tropical_motion)]);
  const phases={applying:"入相",separating:"出相",exact:"正相",unresolved:"待定"};
  const names={0:"合相",60:"六合",90:"刑相",120:"拱相",180:"对冲"};
  const pairs=w.aspects.map(p=>[bodyNames[p.a_naif]+" · "+bodyNames[p.b_naif],names[p.angle_deg]+" "+p.angle_deg+"°",orb(p.orb_deg),phases[p.phase]]);
  return `<p>回归黄道 · ${houses[r.input.houses]} · 容许度 ${w.aspect_orb_deg}°。上升点在左，星座与宫位逆时针排列。圆点是实际黄经，文字已错开。</p>
    <div class="west"><div>${westernWheel(w)}<div class="axis">${axes.map(([n,k])=>`<span>${n}　${inSign(w.tropical[k])}</span>`).join("")}</div></div>
    ${table("天体落宫",["天体","星座与度数","宫","黄经速度"],bodies)}</div>
    <h3>主要相位</h3>${pairs.length?table("相位",["天体组合","相位","偏差","趋势"],pairs):"<p>容许度内没有主要相位。</p>"}`;
}

function indian(r) {
  const i=r.india?.ok;
  if (!i) return skyTable(r);
  const points=[["上升",i.ascendant],...i.bodies.map(p=>[bodyNames[p.naif],p]),["罗睺",i.rahu],["计都",i.ketu]];
  const place=(p,d)=>signs[p[d+"_sign"]-1]+" "+p[d+"_house"]+" 宫";
  const rows=points.map(([name,p])=>[name,place(p,"d1"),place(p,"d9"),p.nakshatra.name+" · "+p.nakshatra.pada+" 足"]);
  const h=r.strength.ok?.houses[0];
  return `<p>Lahiri 恒星黄道 · ${r.input.nodes==="mean"?"平交点":"真交点"}。本命盘和九分盘分别从各自的上升星座数第一宫。</p>
    <div class="indian">${["d1","d9"].map(d=>`<div><h3>${d==="d1"?"D1 本命盘":"D9 九分盘"}</h3>${vargaChart(i,d,r.input.layout)}</div>`).join("")}</div>
    ${small("升为上升，罗为罗睺，计为计都。每段 3°20′ 对应一足，九分盘的星座会在这些分界处变化。")}
    ${table("分盘对照",["位置","D1","D9","月宿与足"],rows)}
    <h3>本命第一宫力量 · Sripati 法</h3>
    ${h ? `<p>宫主${bodyNames[h.lord_naif]}。宫主六力 ${num(h.adhipati)}，方位力 ${num(h.dig)}，相位力 ${num(h.drik)}，合计约 ${num(h.total_virupas)} virupas。</p>` : small(explain(r.strength.error))}
    ${small("宫力另按 Sripati 宫心计算，与上方 D1 整宫落点分开阅读。")}`;
}

function changes(r) {
  if (!r.resolved.window) return "";
  const {input,scan,labels}=r;
  const [a,b]=input.interval || [{local:"2000-01-01T19:30:00"},{local:"2000-01-01T20:30:00"}];
  const range=a.local.replace("T"," ")+" 至 "+(b.local.slice(0,10)===a.local.slice(0,10)?b.local.slice(11):b.local.replace("T"," "));
  const title=`<h2>出生时段内的变化</h2>${small(range+" · 当地时间，含起点，不含终点")}`;
  if (!scan?.ok) return title+small(scan ? explain(scan.error) : "需要完整星历和出生地点才能核对分界。本页仅显示所选假设时刻。");
  const rows=scan.ok.changes.map((e,k)=>{
    const {before_placement:p,after_placement:q}=e;
    const at=labels[k].ok;
    const when=at ? at.local.replace("T"," ").slice(0,19)+" "+offset(at.offset_seconds,at.time_model==="historical"?"UT1":"UTC") : "TT "+e.tt_seconds.toFixed(3);
    let label=bodyNames[e.naif] || "上升";
    const separator=e.grazing?" 或 ":" → ";
    const pair=(a,b)=>signs[a-1]+separator+signs[b-1];
    let diff;
    if (e.kind==="house") diff="西洋第 "+e.before+separator+e.after+" 宫";
    if (e.kind==="tropical_sign") diff="西洋 "+pair(e.before,e.after);
    if (e.kind==="lahiri_pada") {
      diff=(p.d1_sign!==q.d1_sign?"D1 "+pair(p.d1_sign,q.d1_sign)+"　":"")+"D9 "+pair(p.d9_sign,q.d9_sign);
    }
    return `<li><time>${when}</time><b>${label}</b>${diff}${e.grazing?" · 掠过，结果不确定":""}</li>`;
  });
  const count=scan.ok.changes.filter(e=>e.naif===null && e.kind==="lahiri_pada" && !e.grazing).length;
  return title+`<p>九分盘上升换座 ${count} 次。${sampleTime?"本命盘上升从巨蟹换到狮子，只看两端会错过中间的三个九分盘上升星座。":""}</p>
    <ol>${rows.join("") || "<li>扫描范围内没有检出变化。</li>"}</ol>`+
    small("上表显示事件所在的整秒。已核对西洋十天体落座和宫位、印度七曜的宿足及两盘上升分界。未核对交点、相位、八字和紫微的时段变化。");
}

function detail(index, move=true) {
  const panel=get("detail");
  selected=index;
  get("cards").querySelectorAll("button").forEach((b,i)=>b.setAttribute("aria-expanded",i===index));
  panel.hidden=index===undefined;
  panel.innerHTML="";
  if(index===undefined) return;
  panel.innerHTML=`<div class="byline"><h2>${systems[index]} · 命盘与依据</h2><button id="back">返回总览</button></div>`+
    [bazi,ziwei,western,indian][index](report);
  get("back").onclick=()=>{
    detail();
    const button=get("cards").children[index];
    button.focus({preventScroll:true});
    get("overview").scrollIntoView();
  };
  if(move) {
    panel.focus({preventScroll:true});
    panel.scrollIntoView();
  }
}

function display(r,warning) {
  report=r;
  const {input,resolved,lunar}=r;
  const {instant}=resolved;
  const unknown=input.unknown;
  get("results").hidden=false;
  get("editor").hidden=true;
  get("example").hidden=!!sampleTime;
  get("status").textContent="";
  get("switcher").hidden=!sampleTime;
  get("edit").hidden=!!sampleTime;
  get("warning").hidden=!warning;
  get("warning").textContent=warning ? explain(warning)+" 已改用内置近似模型，未生成完整西印盘。" : "";
  get("tag").textContent=sampleTime?"上海示例":unknown?"仅历日":resolved.window?"假设时刻":"个人排盘";
  const site=input.site;
  const location=site ? `${site.longitude<0?"西":"东"}经 ${Math.abs(site.longitude)}°　${site.latitude<0?"南":"北"}纬 ${Math.abs(site.latitude)}°` : "未填写经纬度";
  get("title").textContent=sampleTime ? "上海 · 2000 年 1 月 1 日" : unknown ? input.date : instant.local.replace("T"," ");
  get("record").textContent=unknown ? "已确认东八区历日" : location+"　"+offset(instant.offset_seconds,instant.time_model==="historical"?"UT1":"UTC");
  for (const btn of get("switcher").querySelectorAll("button")) btn.setAttribute("aria-pressed",btn.textContent===sampleTime);
  get("overview").hidden=!!unknown;
  get("dates").hidden=!unknown;
  get("dates").textContent=unknown ? (lunar.ok?lunarDate(lunar.ok):explain(lunar.error))+"。时间不详，未推算时柱、时辰、上升和宫位。" : "";
  get("changes").innerHTML=changes(r);
  get("changes").hidden=!resolved.window;
  if(!unknown) {
    const lines=summaries(r);
    get("cards").innerHTML=lines.map((line,i)=>`<button aria-expanded="false" aria-controls="detail"><span class="glyph" aria-hidden="true">${["日","命","星","月"][i]}</span><span><strong>${systems[i]}</strong>${line}</span><span class="plus" aria-hidden="true"></span></button>`).join("");
    Array.from(get("cards").children).forEach((button,i)=>button.onclick=()=>detail(selected===i?undefined:i));
    const lights=r.lights.ok;
    get("compare").hidden=!lights;
    if(lights) dial(lights);
    const model=lights?.ephemeris==="de440s" ? "JPL DE440s" : lights?"内置近似 · EPV00 / Moon98":"日月不可用";
    const asc=r.india?.ok?.ascendant;
    const system=instant.time_model==="projected"?"地球自转采用推算值，未加入未来闰秒。":instant.time_model==="historical"?"1972 年前以 UT1 近似世界时。":"";
    get("caption").innerHTML=`${asc?"九分盘上升为"+signs[asc.d9_sign-1]+"座。":""}${system} <span>${model} · ${sampleTime?"预计算示例":"浏览器计算"}</span>`+
      (lights?boundaryNotice(lights.sun,lights.moon):"");
  }
  detail(selected,false);
}

function clear() {
  busy=false;
  report=undefined;
  sampleTime=undefined;
  selected=undefined;
  get("results").hidden=true;
  get("cancel").hidden=true;
  for(const id of ["cards","detail","changes","dates","title","record","tag","caption","warning","dial","why","trop","sid","status"]) get(id).textContent="";
}
function release(clearFile=true) {
  worker?.terminate();
  worker=source=undefined;
  get("cache").textContent="星历未载入";
  get("release").hidden=true;
  if (clearFile) fields.kernel.value="";
}
function editor(blank) {
  if(busy) release();
  clear();
  if(blank) {
    form.reset();
    get("settings").open=false;
    if(source==="file") release();
  }
  get("editor").hidden=false;
  get("example").hidden=false;
  adjust();
  get("form-heading").focus();
}
function sample(t) {
  if(busy || source==="file") release();
  if (!sampleTime) {
    clear();
    form.reset();
  }
  sampleTime=t;
  display(samples[t]);
}
function adjust() {
  const mode=fields.accuracy.value;
  const unknown=mode==="unknown", range=mode==="range";
  for(const [attr,hide] of [["known",unknown],["unknown",!unknown],["range",!range]]) {
    for (const item of form.querySelectorAll(`[data-${attr}]`)) {
      item.hidden=hide;
      for (const field of item.querySelectorAll("input,select")) field.disabled=hide;
    }
  }
  get("dayLabel").textContent=unknown?"已确认的东八区公历日期":"当地公历日期";
  get("hourLabel").textContent=range?"假设出生时间":"当地出生时间";
  const file=fields.model.value==="file";
  get("fileRow").hidden=!file;
  fields.kernel.disabled=unknown || !file;
  fields.kernel.required=!fields.kernel.disabled;
  get("draw").textContent=unknown?"换算历日":"查看四盘";
  get("modelHint").textContent=file ? "选择 32,726,016 字节的原版 de440s.bsp。文件只在浏览器中读取。" :
    fields.model.value==="builtin" ? "八字和紫微可用。西洋和印度仅显示日月及可用的四轴，采用近似模型。" :
    source==="site"?"将复用已验证的星历。":"点击查看四盘将从本站加载约 31.2 MiB 星历。每个出生日期使用同样的文件，验证后在当前页面复用。";
}
function inputRecord() {
  const v=Object.fromEntries(new FormData(form));
  if(v.accuracy==="unknown") return {unknown:true,date:v.date};
  if(Boolean(v.longitude)!==Boolean(v.latitude)) throw Error("经纬度请同时填写或同时留空。");
  if(!v.longitude && v.clock!=="civil") throw Error("平太阳时和真太阳时需要经度，请补齐经纬度。");
  const site=v.longitude ? {longitude:Number(v.longitude),latitude:Number(v.latitude)} : null;
  const tz=zone(v.zone);
  const civil=label=>({local:label.length===16 ? label+":00" : label,zone:tz});
  return {birth:civil(v.date+"T"+v.time),site,model:v.model,
    interval:v.accuracy==="range"?[civil(v.start),civil(v.end)]:undefined,
    sex:v.sex,direction:v.direction,clock:v.clock,boundary:v.boundary,early:!!v.early,leap:v.leap,
    table:v.table,houses:v.houses,nodes:v.nodes,layout:v.layout};
}
function fail(msg) {
  busy=false;
  get("cancel").hidden=true;
  get("editor").hidden=false;
  get("status").textContent=msg;
  get("status").scrollIntoView({block:"nearest"});
}
form.onsubmit=event=>{
  event.preventDefault();
  if(busy) return;
  try {
    const input=inputRecord();
    if(!worker) worker=new Worker("./worker.js",{type:"module"});
    const current=worker;
    worker.onerror=()=>{
      if(worker!==current) return;
      release();
      adjust();
      fail(errors.worker);
    };
    worker.onmessage=({data})=>{
      if(worker!==current) return;
      if(data.loading) {
        get("status").textContent="正在读取并验证完整星历…";
        return;
      }
      if(data.error) {
        if(data.error==="worker") {release();adjust();}
        const hint=data.error==="ambiguous_time" && input.interval
          ? "请把假设时刻和两个端点全部换算到同一个已知偏移后填写，避免漏算或多算一小时。":"";
        fail((data.endpoint || "")+explain(data.error)+hint);
        return;
      }
      busy=false;
      get("cancel").hidden=true;
      if(data.source) {
        source=data.source;
        get("cache").textContent=(source==="file"?"本地":"站内")+" DE440s · 已验证";
        get("release").hidden=false;
      }
      display(data.report,data.warning);
      get("title").focus();
      window.scrollTo(0,0);
    };
    busy=true;
    get("editor").hidden=true;
    get("status").textContent="正在计算…";
    get("cancel").hidden=false;
    worker.postMessage({input,file:input.model==="file"?fields.kernel.files[0]:null});
  } catch(e) {
    fail(e.message);
  }
};
fields.accuracy.onchange=adjust;
fields.model.onchange=()=>{
  if(source && source!==fields.model.value) release();
  fields.kernel.value="";
  adjust();
};
fields.kernel.onchange=()=>{
  // A replacement must be verified even if it has the same filename.
  if(source) release(false);
};
get("release").onclick=()=>{release();if(busy) fail("计算已取消。");adjust()};
get("cancel").onclick=()=>{release();fail("计算已取消。");adjust()};
get("new").onclick=get("clear-form").onclick=()=>editor(true);
get("edit").onclick=()=>editor(false);
get("home").onclick=get("example").onclick=()=>sample("20:00");
for (const b of get("switcher").querySelectorAll("button")) b.onclick=()=>sample(b.textContent);
get("print").onclick=()=>window.print();
get("save").onclick=()=>{
  if(!report) return;
  const data={schema:"wanxiang.reading.v1",wasm_sha256:wasmDigest,example:!!sampleTime,...report};
  const a=document.createElement("a");
  a.href=URL.createObjectURL(new Blob([JSON.stringify(data,null,2)],{type:"application/json"}));
  a.download=sampleTime?"Wanxiang-example.json":"Wanxiang-reading.json";
  a.click();
  setTimeout(()=>URL.revokeObjectURL(a.href),1000);
};
sample("20:00");
