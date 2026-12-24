'use strict';
const $ = i => document.getElementById(i), app = $('app');
const esc = s => String(s).replace(/[&<>"']/g, c => '&#' + c.charCodeAt(0) + ';');
const LABEL = {pop: 'People at the end', peak: 'Most people ever', valleys: 'Valleys alive', craft: 'Craft knowledge', discoveries: 'Discoveries', losses: 'Forgotten crafts', repairs: 'Recipes repaired', accidents: 'Fatal accidents', accident_deaths: 'Accident deaths', wars: 'Raids', war_deaths: 'War deaths', scripts: 'Valleys that write'};
const POL = ['explore', 'teach', 'trade', 'raid', 'write', 'settle'], N = ['Aru', 'Benn', 'Cald', 'Dovi', 'Esk', 'Fenn'];
const num = x => Math.abs(x) >= 1e9 ? (x / 1e9).toFixed(2) + ' billion' : Math.abs(x) >= 1e6 ? (x / 1e6).toFixed(1) + ' million' : Math.abs(x) >= 1000 ? Math.round(x).toLocaleString('en-CA') : String(Math.round(x * 10) / 10);
const day = s => new Date(s * 1000).toLocaleDateString('en-CA', {year: 'numeric', month: 'short', day: 'numeric'});
const guessText = p => p.map(([m, d, v]) => `${LABEL[m]}, ${d === 'same' ? 'no change' : d}: <span class="v ${v === 'right' ? 'right' : v === 'wrong' ? 'wrong' : ''}">${v}</span>`).join('<br>');
let timer = 0, onsize = null;
new ResizeObserver(() => onsize && onsize()).observe(app);
const get = async f => { const r = await fetch('data/' + f + '.json'); if (!r.ok) throw Error(f + ': ' + r.status); return r.json(); };

// One line chart: sets = [{name, color, pts: [[x, y]]}]
function lines(svg, sets, h = 190) {
  const w = svg.clientWidth || 500, all = sets.flatMap(s => s.pts), mx = Math.max(1e-9, ...all.map(p => p[1])) * 1.05, xm = Math.max(1, ...all.map(p => p[0]));
  const L = 66, X = x => L + x / xm * (w - L - 14), Y = y => h - 26 - y / mx * (h - 40);
  let o = '';
  for (const k of [0, .5, 1]) o += `<path d="M${L} ${Y(mx * k / 1.05)}H${w - 14}" stroke="var(--line)"/><text x="${L - 8}" y="${Y(mx * k / 1.05) + 5}" text-anchor="end" font-size="13" fill="var(--soft)">${num(mx * k / 1.05).replace(' million', ' M').replace(' billion', ' B')}</text>`;
  for (const k of [0, .5, 1]) o += `<text x="${X(xm * k)}" y="${h - 6}" text-anchor="${k === 1 ? 'end' : 'middle'}" font-size="13" fill="var(--soft)">${k ? Math.round(xm * k) : 'Year 0'}</text>`;
  for (const s of sets) o += `<path d="M${s.pts.map(p => X(p[0]).toFixed(1) + ' ' + Y(p[1]).toFixed(1)).join('L')}" fill="none" stroke="var(--${s.color})" stroke-width="2.5"/>`;
  svg.setAttribute('height', h); svg.innerHTML = o;
}
const CH = [[1, 'People'], [2, 'Craft knowledge per valley (max 40)'], [5, 'Accident deaths so far'], [6, 'War deaths so far'], [4, 'Share of valleys that write'], [3, 'Soil health']];
const charts = (id, sets) => {
  $(id).innerHTML = CH.map(([k, t]) => `<div><h3>${t}</h3><svg id="${id}${k}" role="img" aria-label="${t} over time"></svg></div>`).join('');
  return () => CH.forEach(([k]) => lines($(id + k), sets.map(s => ({color: s.color, pts: s.series.map(p => [p[0], p[k]])}))));
};
const key = (a, b) => `<p class="key"><span><b style="background:var(--a)"></b>${esc(a)}</span>${b ? `<span><b style="background:var(--o)"></b>${esc(b)}</span>` : ''}</p>`;

function player(box, parts) {
  const last = Math.max(...parts.map(p => p.h.f[p.h.f.length - 1][0]));
  box.innerHTML = `<div class="worlds ${parts.length < 2 ? 'one' : ''}">${parts.map((p, i) => `<div><h3>${esc(p.name)}</h3><p class="k" id="pt${i}"></p><svg id="ps${i}" role="img" aria-label="Valleys of ${esc(p.name)}"></svg></div>`).join('')}</div>
<div class="ctl"><button class="go" id="play">Play</button><output id="yr"></output><button id="next">Next major event</button></div><input type="range" id="t" min="0" max="${last}" step="${parts[0].h.f[1][0]}" value="0" aria-label="Year">
<p class="k">Each dot is a person. A taller hill means more craft knowledge, a flag means the valley writes its recipes down.</p><div class="${parts.length < 2 ? '' : 'two'}">${parts.map((p, i) => `<ol id="pl${i}" tabindex="0" aria-label="Events in ${esc(p.name)}"></ol>`).join('')}</div>`;
  let year = 0; const step = parts[0].h.f[1][0];
  const draw = () => {
    $('yr').value = 'Year ' + year; $('t').value = year;
    parts.forEach((p, k) => {
      const f = p.h.f.filter(f => f[0] <= year).pop(), s = $('ps' + k), w = s.clientWidth || 500, h = s.clientHeight || 210, c = w / f[1].length, col = `var(--${p.color})`; let o = '';
      f[1].forEach((v, i) => {
        const x = c * (i + .5), H = 26 + Math.min(1, (v[1] + v[2] + v[3] + v[4]) / 30) * (h - 90), b = h - 24, rw = Math.min(c * .56, 90);
        o += `<path d="M${x - rw} ${b}C${x - rw * .5} ${b},${x - rw * .42} ${b - H},${x} ${b - H}S${x + rw * .5} ${b},${x + rw} ${b}Z" fill="${col}" opacity="${v[0] ? .35 + .65 * v[5] : .15}"/>`;
        if (v[6]) o += `<path d="M${x} ${b - H}v-24h15l-4 5 4 5h-15" fill="${col}" stroke="${col}" stroke-width="1.5"/>`;
        for (let j = 0; j < Math.min(v[0], 200); j++) { const q = ((j + 1) * .754878) % 1, z = ((j + 1) * .56984) % 1, half = rw * .5 * (1 - z * .72); o += `<circle cx="${(x + (q * 2 - 1) * half).toFixed(1)}" cy="${(b - 3 - z * (H - 9)).toFixed(1)}" r="1.9" fill="var(--bg)"/>`; }
        o += `<text x="${x}" y="${h - 6}" text-anchor="middle" font-size="14" fill="var(--ink)">${N[i] || i + 1} ${v[0]}</text>`;
      });
      s.innerHTML = o;
      $('pt' + k).textContent = f[1].reduce((a, v) => a + v[0], 0) + ' people. Now: ' + f[1].map((v, i) => v[0] ? N[i] + ' ' + POL[v[7]] : '').filter(Boolean).join(', ');
      $('pl' + k).replaceChildren(...p.h.e.filter(e => e[0] <= year).slice(-60).reverse().map(e => { const l = document.createElement('li'), b = document.createElement('b'), t = document.createElement('span'); l.className = e[1]; b.textContent = e[0]; t.textContent = (e[2] >= 0 ? (N[e[2]] || 'Valley ' + (e[2] + 1)) + ': ' : '') + e[3]; l.append(b, t); return l; }));
    });
  };
  const stop = () => { clearInterval(timer); timer = 0; $('play').textContent = 'Play'; };
  $('play').onclick = () => { if (timer) return stop(); if (year >= last) year = 0; $('play').textContent = 'Pause'; timer = setInterval(() => { year = Math.min(last, year + step); draw(); if (year >= last) stop(); }, 250); };
  $('t').oninput = () => { year = +$('t').value; draw(); };
  $('next').onclick = () => { stop(); const n = parts.flatMap(p => p.h.e).filter(e => e[4] >= 2 && Math.ceil(e[0] / step) * step > year).map(e => e[0]); if (n.length) year = Math.ceil(Math.min(...n) / step) * step; draw(); };
  return draw;
}

async function home() {
  const ix = await get('index'), r = ix.filter(x => x.kind === 'report'), led = ix.filter(x => x.kind === 'played');
  app.innerHTML = `<h1>What happens when one law changes</h1><p>Each universe differs from its control in one thing. The guess is written before the run, and the engine judges it: a difference counts only if it is clear of chance and at least 5% of the control.</p>
<div class="list"><div class="h">Universe</div><div class="h">Hypothesis</div><div class="h">Verdict</div><div class="h">Biggest effect</div>${r.map(x => `<div><a href="#u-${x.file}">${esc(x.name)}</a><br>${esc(x.change)}</div><div>${esc(x.guess)}</div><div>${guessText(x.predict)}</div><div>${x.top.map(m => `${LABEL[m[0]]}: ${num(m[1])} to ${num(m[2])}`).join('') || 'nothing clear'}</div>`).join('')}</div>
${led.length ? `<section><h2>Histories led by outside minds</h2><p>Here six leaders were played by an AI instead of rules. One history is a story, not evidence.</p>${led.map(x => `<p><a href="#u-${x.file}">${esc(x.name)}</a>, ${x.years} years, ${day(x.made)}</p>`).join('')}</section>` : ''}`;
}
async function universe(f) {
  const d = await get(f);
  if (d.kind === 'played') {
    app.innerHTML = `<h1>${esc(d.name)}, led by an AI</h1><p>${esc(d.change)}. ${d.years} years, played ${day(d.made)}.</p><section id="pl"></section><section><h2>Over time</h2><div class="two" id="ch"></div></section>`;
    const a = player($('pl'), [{name: d.name, color: 'o', h: d.history}]), b = charts('ch', [{color: 'o', series: d.series}]);
    return () => { a(); b(); };
  }
  if (d.kind === 'world') {
    app.innerHTML = `<h1>${esc(d.name)}: ${num(d.metrics[1][1])} people at its peak</h1><p>${esc(d.change)}. ${d.years} years in ${num(d.seconds / 60)} minutes with ${num(d.mb / 1000)} GB of memory, on ${d.threads} cores. ${num(d.person_years)} years of life simulated.</p>
<section><h2>Hypothesis</h2><p>${esc(d.guess)}</p></section><section><h2>Over time</h2><div class="two" id="ch"></div></section><section class="two"><div><h2>First in the world</h2><ol>${d.firsts.map(e => `<li><b>${e[0]}</b><span>${esc(e[1])}</span></li>`).join('')}</ol></div><div><h2>At the end</h2><table>${d.metrics.map(m => `<tr><th scope="row">${LABEL[m[0]]}</th><td class="num">${num(m[1])}</td></tr>`).join('')}</table></div></section>`;
    return charts('ch', [{color: 'a', series: d.series}]);
  }
  const ms = d.metrics.filter(m => m[1] || m[2]), pct = m => m[1] ? m[3] / m[1] * 100 : 100;
  app.innerHTML = `<h1>${esc(d.name)}</h1><div class="hyp"><div><p class="k">The one change</p><p>${esc(d.change)}</p><p class="k" style="font-size:16px;margin-top:8px">${d.diff.map(x => `${esc(x[0])}: ${esc(x[1])} to ${esc(x[2])}`).join('<br>')}</p></div><div><p class="k">Hypothesis</p><p>${esc(d.guess)}</p></div><div><p class="k">Verdict</p><p>${guessText(d.predict)}</p></div></div>
<section><h2>What moved</h2><p>${d.pairs.toLocaleString('en-CA')} pairs of ${d.years}-year histories against "${esc(d.control)}". Faded bars are not clear of chance or are under 5%.${d.extinct[0] + d.extinct[1] ? ` Died out: ${d.extinct[0]} and ${d.extinct[1]}.` : ' No history died out.'}</p>
${ms.map(m => { const p = pct(m), w = Math.min(50, Math.abs(p) / 2), dim = Math.abs(m[3]) <= m[4] || Math.abs(p) < 5; return `<div class="m"><div>${LABEL[m[0]]}</div><div class="t"><i class="${p > 0 ? 'up' : ''} ${dim ? 'dim' : ''}" style="width:${w}%;${p > 0 ? 'left:50%' : `right:50%`}"></i></div><div class="num">${num(m[1])} to ${num(m[2])}${m[1] ? ` (${p > 0 ? '+' : ''}${p.toFixed(0)}%)` : ''}</div></div>`; }).join('')}</section>
<section><h2>Over time, average of all histories</h2>${key(d.control, d.name)}<div class="two" id="ch"></div></section>
<section><h2>Playback of history 1</h2><p>One pair out of ${d.pairs.toLocaleString('en-CA')}. It can go against the average.</p><div id="pl"></div></section>
<section><h2>All settings</h2><div class="scroll"><table>${d.settings.map(s => `<tr><th scope="row">${esc(s[0])}</th><td>${esc(s[1])}</td></tr>`).join('')}</table></div><p class="k">Run ${day(d.made)}: ${num(d.seconds)} s, ${num(d.mb)} MB. Seeds ${d.first_seed || 1} to ${(d.first_seed || 1) + d.pairs - 1}. ${d.guess_commit ? `Guess saved ${new Date(d.guess_time * 1000).toLocaleString('en-CA')}, before the run (commit ${esc(d.guess_commit)}).` : 'No proof of when the guess was written.'}</p></section>`;
  const a = charts('ch', [{color: 'a', series: d.series[0]}, {color: 'o', series: d.series[1]}]), b = player($('pl'), [{name: d.control, color: 'a', h: d.sample[0]}, {name: d.name, color: 'o', h: d.sample[1]}]);
  return () => { a(); b(); };
}
async function worlds() {
  const w = (await get('index')).filter(x => x.kind === 'world');
  app.innerHTML = `<h1>How big a world Citadel can hold</h1><p>One person takes 64 bytes. With room for births and towns, plan about 90 bytes each.</p>${w.map(x => `<p><a href="#u-${x.file}">${esc(x.name)}</a>: ${num(x.people)} people at the peak, ${x.years} years, ${num(x.seconds / 60)} minutes, ${num(x.mb / 1000)} GB</p>`).join('') || '<p>No big world yet. Run: pu world planet</p>'}
<section><h2>Plan a world</h2><div class="form"><label>Most people, in millions<input type="number" id="wp" value="100" min="1"></label><label>Years<input type="number" id="wy" value="300" min="1"></label><label>Cores<input type="number" id="wc" value="4" min="1" max="8"></label></div><p id="wo" style="font-size:20px"></p></section>`;
  const best = w.sort((a, b) => b.people - a.people)[0], full = best ? await get(best.file) : null, rate = full ? full.person_years / full.seconds / full.threads : 15e6, fill = full ? full.person_years / full.years / full.metrics[1][1] : .7;
  const go = () => { const p = $('wp').value * 1e6, gb = p * 90 / 1e9, s = p * fill * $('wy').value / (rate * $('wc').value); $('wo').textContent = `${num(gb)} GB of memory and about ${s < 5400 ? num(s / 60) + ' minutes' : num(s / 3600) + ' hours'}. ${gb <= 12 ? 'Fits on Citadel with room for its other services.' : gb <= 14 ? 'Tight: Citadel needs about 4 GB free for its other services.' : 'Does not fit on Citadel next to its other services.'}`; };
  for (const i of ['wp', 'wy', 'wc']) $(i).oninput = go; go();
}
function costs() {
  const M = [['Claude Haiku 5.5', .1, .5], ['DeepSeek Flash, off-peak', .15, .6], ['DeepSeek Flash, peak hours', .3, 1.2], ['Claude Sonnet 5.6', 2, 10], ['Claude Opus 5.6', 4, 20]];
  app.innerHTML = `<h1>The minds cost money, the worlds do not</h1><p>Rule-based people run free on Citadel. Each decision by an AI model is a paid call once you use an API. List prices in US dollars read in December 2026, no caching or batch discount.</p>
<div class="form"><label>AI minds<input type="number" id="ca" value="6" min="1"></label><label>Decisions each<input type="number" id="cd" value="100" min="1"></label><label>Histories<input type="number" id="ch" value="20" min="1"></label><label>Tokens read per decision<input type="number" id="ci" value="1500" min="1"></label><label>Tokens written per decision<input type="number" id="co" value="400" min="1"></label></div><p id="cc"></p><table id="ct"></table>`;
  const go = () => { const [a, d, h, i, o] = ['ca', 'cd', 'ch', 'ci', 'co'].map(k => +$(k).value), n = a * d * h; $('cc').textContent = `${num(n)} decisions`; $('ct').innerHTML = M.map(([m, x, y]) => { const c = n * (i * x + o * y) / 1e6; return `<tr><th scope="row">${m}</th><td class="num">$${c < 10 ? c.toFixed(2) : num(c)}</td></tr>`; }).join(''); };
  for (const i of ['ca', 'cd', 'ch', 'ci', 'co']) $(i).oninput = go; go();
}
async function route() {
  clearInterval(timer); timer = 0; onsize = null;
  const h = location.hash.slice(1) || 'home';
  document.querySelectorAll('nav a').forEach(a => a.hash.slice(1) === (h.startsWith('u-') ? 'home' : h) ? a.setAttribute('aria-current', 'page') : a.removeAttribute('aria-current'));
  try {
    const f = h === 'worlds' ? await worlds() : h === 'costs' ? costs() : /^u-[a-z0-9.-]+$/.test(h) ? await universe(h.slice(2)) : await home();
    onsize = f || null; if (f) f(); scrollTo(0, 0);
  } catch (e) { app.innerHTML = `<h1>That page could not load</h1><p>${esc(e.message)}. Run "pu site" on Citadel, then reload.</p>`; }
}
addEventListener('hashchange', route); route();
