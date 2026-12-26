// The Ascendant is on the left. Increasing longitude runs counterclockwise.
function westernWheel({tropical, cusps_deg:cusps, bodies, aspects}) {
  const point = (r, deg) => {
    const a = (deg - tropical.ascendant) * Math.PI/180;
    return [(-r*Math.cos(a)).toFixed(2), (r*Math.sin(a)).toFixed(2)];
  };
  const label = (r, deg, name) => `<text transform="translate(${point(r,deg)})" dy=".35em">${name}</text>`;
  const spoke = (start, end, deg) => `M${point(start,deg)}L${point(end,deg)}`;
  const zodiac = signs.map((name, i) => {
    const start = i*30;
    return `<g data-sign="${i+1}" fill="${["#a4402a","#806127","#165044","#335e76"][i%4]}">
      <path d="${spoke(203,254,start)}" stroke="#bdb598"/>
      ${label(228, start+15, name)}</g>`;
  }).join("");
  const ticks = Array.from({length:360}, (_,i) => spoke(i%5 ? 200 : i%10 ? 197 : 194,203,i)).join("");
  const houses = cusps.map((deg,i) => {
    const width = (cusps[(i+1)%12] - deg + 360)%360;
    return `<g data-house="${i+1}" data-deg="${deg}">
      <path d="${spoke(100,203,deg)}" stroke="#b4bcb5"/>
      ${width >= 14 ? label(116,deg+width/2,i+1) : ""}</g>`;
  }).join("");
  const axes = [["ASC",tropical.ascendant],["DSC",tropical.descendant],
    ["MC",tropical.midheaven],["IC",tropical.imum_coeli]].map(([name,deg],i) => {
    // Separate a meridian label from the horizon at high latitudes.
    const gap = (deg - tropical.ascendant + 450)%180 - 90;
    const shift = i < 2 || Math.abs(gap) >= 11 ? 0 : (gap < 0 ? -11 : 11) - gap;
    const ink = i < 2 ? "#af4129" : "#165044";
    return `<g data-axis="${name}" data-deg="${deg}" fill="${ink}">
      <path d="${spoke(132,203,deg)}" stroke="${ink}" stroke-width="2"/>
      <path d="M${point(253,deg-1.4)}L${point(263,deg)}L${point(253,deg+1.4)}Z"/>
      ${shift ? `<path d="M${point(262,deg)}L${point(276,deg+shift*.7)}" stroke="${ink}"/>` : ""}
      ${label(279,deg+shift,name)}</g>`;
  }).join("");
  const degrees = Object.fromEntries(bodies.map(b => [b.naif,b.tropical_deg]));
  const lines = aspects.map(({a_naif:a, b_naif:b, angle_deg:angle}) => {
    const color = angle === 0 ? "#b58430" : angle%90 ? "#25776f" : "#b5412c";
    // Bow conjunctions inward so their short chords remain visible.
    const segment = angle ? "L" : `Q${point(65,degrees[a])} `;
    return `<path data-aspect="${angle}" d="M${point(100,degrees[a])}${segment}${point(100,degrees[b])}" stroke="${color}" stroke-width="${angle ? 1.8 : 4}"/>`;
  }).join("");

  const ordered = [...bodies].sort((a,b) => a.tropical_deg - b.tropical_deg);
  const n = ordered.length;
  let leaders = "";
  const planets = ordered.map(({naif,tropical_deg:deg}, i) => {
    // Enforce 19° label spacing in both directions across 0°, then center.
    const limit = j => ordered[(j+n)%n].tropical_deg + 360*Math.floor(j/n) + (i-j)*19;
    const left = Math.max(...ordered.map((_,k) => limit(i-k)));
    const right = Math.min(...ordered.map((_,k) => limit(i+k)));
    const at = (left+right)/2;
    const ink = naif === 10 ? "#af4129" : naif === 301 ? "#335e76" : "#213b35";
    const mid = (at+deg)/2;
    const radius = 188/Math.cos((mid-deg)*Math.PI/180);
    leaders += `<path d="M${point(195,deg)}Q${point(radius,mid)} ${point(182,at)}L${point(160,at)}" fill="none" stroke="${ink}" stroke-width="1.5"/>`;
    return `<g data-body="${naif}" data-deg="${deg}" fill="${ink}">
      <circle transform="translate(${point(100,deg)})" r="3.6"/>
      <circle transform="translate(${point(195,deg)})" r="3.5"/>
      ${label(160,at,bodyNames[naif].slice(0,2))}</g>`;
  }).join("");
  return `<svg class="wheel" viewBox="-302 -302 604 604" role="img" aria-label="回归黄道本命盘，上升在左，星座及宫位按逆时针排列"
    text-anchor="middle" font-weight="600" font-size="20" fill="#213b35">
    <circle r="254" stroke="#b8a57b" stroke-width="1.6" fill="#f6f2e7"/>
    <circle r="203" stroke="#b8a57b" fill="#fffefa"/>
    <path d="${ticks}" stroke="#938768"/>
    <g font-family="var(--serif)">${zodiac}</g>
    <circle r="132" fill="#f2f4ed" stroke="#bac6ba"/>
    <circle r="100" fill="#fffefa" stroke="#bac6ba"/>
    <g fill="#47605a" font-size="17">${houses}</g>
    <g font-size="17">${axes}</g>
    <g stroke-linecap="round" fill="none" opacity=".8">${lines}</g>
    ${leaders}
    <g stroke="#fffefa" stroke-width="5" paint-order="stroke">${planets}</g>
  </svg>`;
}
