// South fixes signs from Aries clockwise. North fixes houses from the top diamond.
function vargaChart(india, division, layout) {
  const south = layout === "south";
  const centers = south
    ? [[150,50],[250,50],[350,50],[350,150],[350,250],[350,350],
       [250,350],[150,350],[50,350],[50,250],[50,150],[50,50]]
    : [[200,100],[100,36],[37,100],[100,200],[37,300],[100,364],
       [200,300],[300,364],[363,300],[300,200],[363,100],[300,36]];
  const points = [["ascendant",india.ascendant], ...india.bodies.map(p => [p.naif,p]),
    ["rahu",india.rahu], ["ketu",india.ketu]];
  const marks = {ascendant:"升", 10:"日", 301:"月", 199:"水", 299:"金", 4:"火", 5:"木", 6:"土", rahu:"罗", ketu:"计"};
  const rising = india.ascendant[division + "_sign"];
  const title = division === "d1" ? "D1 本命盘" : "D9 九分盘";
  const cells = signs.map((_, i) => {
    const house = i + 1;
    const occupants = points.filter(([,p]) => p[division + "_house"] === house);
    // Empty houses have no placement row. Advance from this division's rising sign.
    const sign = occupants.length ? occupants[0][1][division + "_sign"] : (rising - 1 + i)%12 + 1;
    const [x,y] = centers[(south ? sign : house) - 1];
    const n = occupants.length;
    // The eight outer triangles fit three marks across. Squares and diamonds fit four.
    const columns = south || i%3 === 0 ? 4 : 3;
    const rows = Math.ceil(n/columns);
    const step = [0,n === 4 ? 21 : 24,20,17][rows];
    const labelSize = [16,16,14,13][rows];
    const top = y - rows*step/2;
    const color = i === 0 ? "var(--red)" : "var(--pine)";
    const glyphs = occupants.map(([key], j) => {
      const row = Math.floor(j/columns);
      const count = Math.min(columns, n - row*columns);
      const cx = x + (j%columns - (count-1)/2)*step;
      const cy = top + (row+1)*step;
      return `<text data-point="${key}" x="${cx}" y="${cy + (step-3)*0.38}" font-size="${step-3}"
        fill="${key === "ascendant" ? "var(--red)" : "currentColor"}" font-weight="700">${marks[key]}</text>`;
    });
    return `<g data-house="${house}" data-sign="${sign}">
      <text x="${x}" y="${top+5}" font-size="${labelSize}" fill="${color}">${signs[sign-1]} ${house}宫</text>
      ${glyphs.join("")}</g>`;
  });
  const [x,y] = centers[rising-1];
  const highlights = south
    ? `<rect x="${x-50}" y="${y-50}" width="100" height="100" fill="#fbf0de"/>
       <rect x="100" y="100" width="200" height="200" fill="#eef4ee"/>
       <text x="200" y="195" font-size="27" font-family="var(--serif)" font-weight="700">${title}</text>
       <text x="200" y="230" font-size="18">上升 · ${signs[rising-1]}座</text>`
    : '<path d="M200 0L300 100 200 200 100 100Z" fill="#fbf0de"/>';
  const lines = south
    ? "M100 0V400M300 0V400M0 100H400M0 300H400M200 0V100M200 300V400M0 200H100M300 200H400"
    : "M0 0L400 400M0 400L400 0M200 0L400 200 200 400 0 200Z";
  return `<svg class="varga" data-division="${division}" data-layout="${south ? "south" : "north"}"
    role="img" aria-label="${title} · ${south ? "南印" : "北印"}式 · 上升${signs[rising-1]}座"
    viewBox="-1 -1 402 402" text-anchor="middle" fill="var(--pine)">
    ${highlights}<path d="M0 0H400V400H0Z${lines}" fill="none" stroke="#799389"/>
    ${cells.join("")}</svg>`;
}
