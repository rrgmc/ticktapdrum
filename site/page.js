'use strict';
// The page's two moving parts: the playable grid, and the links to the newest release's files.
// Without this script every link still leads to the releases page.

{
  const ROWS = [
    ['kick', 'Kick', '#e25448'],
    ['snare', 'Snare', '#e88e2c'],
    ['hat', 'Closed hat', '#dabe2e'],
    ['open', 'Open hat', '#dabe2e'],
    ['clap', 'Clap', '#e88e2c'],
  ];

  // Pattern A of the app's one-bar presets, from crates/dm-project/src/presets.rs.
  // '.' off, 'o' soft, 'x' normal, 'X' loud. Swing delays every second step by that part of a step.
  const BEATS = {
    'Rock': { tempo: 110, swing: 0, kick: 'x.......x.x.....', snare: '....x.......x...', hat: 'X.x.X.x.X.x.X.x.' },
    'Pop': { tempo: 100, swing: 0, kick: 'x.....x.x.......', snare: '....x.......x...', hat: 'xoxoxoxoxoxoxoxo', clap: '....x.......x...' },
    'Hip-hop': { tempo: 90, swing: 0.16, kick: 'x......x..x.....', snare: '....X.......X...', hat: 'x.x.x.x.x.x.x.xo' },
    'Funk': { tempo: 100, swing: 0, kick: 'x.x.......x..x..', snare: '....X..o.o..X..o', hat: 'XoxoXoxoXoxoXoxo' },
    'House': { tempo: 124, swing: 0, kick: 'x...x...x...x...', hat: '.o.o.o.o.o.o.o.o', open: '..x...x...x...x.', clap: '....x.......x...' },
    'Reggae': { tempo: 76, swing: 0.33, kick: '........x.......', snare: '........x.......', hat: 'x.xox.xox.xox.xo' },
  };
  const GAIN = [0, 0.4, 0.75, 1];

  const $ = id => document.getElementById(id);
  const grid = $('grid');
  const levels = ROWS.map(() => new Array(16).fill(0));
  const cells = ROWS.map(() => []);
  let swing = 0;

  // ---- The grid ----

  const add = (parent, tag, className = '', text = '') => {
    const node = document.createElement(tag);
    node.className = className;
    node.textContent = text;
    parent.append(node);
    return node;
  };

  const set = (r, s, v) => {
    levels[r][s] = v;
    cells[r][s].dataset.v = v;
    cells[r][s].setAttribute('aria-pressed', v > 0);
  };

  const count = add(grid, 'div', 'row count');
  count.setAttribute('aria-hidden', 'true');
  add(count, 'span');
  for (let s = 0; s < 16; s++) add(count, 'span', `h${s >> 3}`, s % 4 ? '' : s / 4 + 1);

  ROWS.forEach(([, name, colour], r) => {
    const row = add(grid, 'div', 'row');
    row.style.setProperty('--c', colour);
    add(row, 'span', '', name);
    for (let s = 0; s < 16; s++) {
      const cell = add(row, 'button', `h${s >> 3}${s % 4 ? '' : ' beat'}${(s >> 2) % 2 ? ' alt' : ''}`);
      cell.type = 'button';
      cell.tabIndex = r || s ? -1 : 0;
      cell.setAttribute('aria-label', `${name}, step ${s + 1}`);
      cell.dataset.r = r;
      cell.dataset.s = s;
      cells[r].push(cell);
      set(r, s, 0);
    }
  });

  const tap = (cell, v) => {
    const r = +cell.dataset.r, s = +cell.dataset.s;
    if (levels[r][s] > 0 === v > 0) return;
    set(r, s, v);
    if (v && !playing) hear(r);
  };
  const cellOf = e => e.target.closest('button[data-r]');

  // A mouse paints as it is dragged. A finger only taps, so a swipe over the grid still scrolls.
  let paint = null, last = null;
  grid.addEventListener('pointerdown', e => {
    const cell = cellOf(e);
    if (!cell || e.pointerType === 'touch' || e.button) return;
    paint = cell.dataset.v > 0 ? 0 : 2;
    last = cell;
    tap(cell, paint);
  });
  grid.addEventListener('pointerover', e => {
    const cell = cellOf(e);
    if (!cell || paint === null) return;
    // A fast drag jumps over boxes, so fill in the ones between on the same row.
    const s = +cell.dataset.s, from = cell.dataset.r === last.dataset.r ? +last.dataset.s : s;
    for (let i = Math.min(s, from); i <= Math.max(s, from); i++) tap(cells[cell.dataset.r][i], paint);
    last = cell;
  });
  for (const end of ['pointerup', 'pointercancel', 'blur']) addEventListener(end, () => { paint = null; });
  grid.addEventListener('click', e => {
    // A mouse click was handled on pointerdown. The keyboard and screen readers send detail 0.
    const cell = cellOf(e);
    if (cell && (e.detail === 0 || e.pointerType === 'touch')) tap(cell, cell.dataset.v > 0 ? 0 : 2);
  });

  const showHalf = half => {
    if (grid.dataset.half === String(half)) return;
    grid.dataset.half = half;
    $('half').textContent = half ? 'Show beats 1–2' : 'Show beats 3–4';
  };
  showHalf(0);
  $('half').addEventListener('click', () => showHalf(grid.dataset.half === '1' ? 0 : 1));

  grid.addEventListener('keydown', e => {
    const move = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0] }[e.key];
    const cell = cellOf(e);
    if (!move || !cell) return;
    e.preventDefault();
    const r = Math.min(ROWS.length - 1, Math.max(0, +cell.dataset.r + move[0]));
    const s = Math.min(15, Math.max(0, +cell.dataset.s + move[1]));
    showHalf(s >> 3);
    cells[r][s].focus();
  });
  grid.addEventListener('focusin', e => {
    const cell = cellOf(e);
    if (!cell) return;
    cells.flat().forEach(c => { c.tabIndex = c === cell ? 0 : -1; });
  });

  // ---- The sounds, made here so the page downloads none ----

  let audio = null, out = null, noise = null;
  const start = () => {
    if (!audio) {
      audio = new (window.AudioContext || window.webkitAudioContext)();
      out = audio.createDynamicsCompressor();
      out.connect(audio.destination);
      noise = audio.createBuffer(1, audio.sampleRate, audio.sampleRate);
      const data = noise.getChannelData(0);
      for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    }
    return audio.resume();
  };

  const envelope = (t, peak, length) => {
    const gain = audio.createGain();
    gain.gain.setValueAtTime(peak, t);
    gain.gain.exponentialRampToValueAtTime(0.001, t + length);
    gain.connect(out);
    return gain;
  };
  const tone = (t, from, to, peak, length, type = 'sine') => {
    const osc = audio.createOscillator();
    osc.type = type;
    osc.frequency.setValueAtTime(from, t);
    osc.frequency.exponentialRampToValueAtTime(to, t + length * 0.4);
    osc.connect(envelope(t, peak, length));
    osc.start(t);
    osc.stop(t + length);
  };
  const hiss = (t, type, frequency, peak, length) => {
    const source = audio.createBufferSource(), filter = audio.createBiquadFilter();
    source.buffer = noise;
    filter.type = type;
    filter.frequency.value = frequency;
    source.connect(filter).connect(envelope(t, peak, length));
    source.start(t, Math.random() * 0.4);
    source.stop(t + length);
  };
  const DRUMS = {
    kick: (t, g) => { tone(t, 150, 45, g, 0.4); hiss(t, 'lowpass', 900, g * 0.3, 0.03); },
    snare: (t, g) => { tone(t, 230, 165, g * 0.45, 0.14, 'triangle'); hiss(t, 'highpass', 1400, g * 0.55, 0.2); },
    hat: (t, g) => hiss(t, 'highpass', 8000, g * 0.35, 0.06),
    open: (t, g) => hiss(t, 'highpass', 7000, g * 0.32, 0.34),
    clap: (t, g) => { for (const d of [0, 0.011, 0.023]) hiss(t + d, 'bandpass', 1500, g * 0.8, d === 0.023 ? 0.18 : 0.02); },
  };
  const hear = r => start().then(() => DRUMS[ROWS[r][0]](audio.currentTime + 0.005, GAIN[2]));

  // ---- Playing: steps are handed to the sound clock slightly early, and drawn when they sound ----

  let playing = false, step = 0, next = 0, timer = 0, shown = -1;
  const queue = [];

  const light = s => {
    for (const row of cells) {
      if (shown >= 0) row[shown].classList.remove('now');
      if (s >= 0) row[s].classList.add('now');
    }
    shown = s;
  };

  const schedule = () => {
    const length = 60 / $('tempo').value / 4;
    // After a delay, skip the steps that were missed instead of playing them all at once.
    while (next < audio.currentTime - length) { next += length; step = (step + 1) % 16; }
    while (next < audio.currentTime + 0.12) {
      const t = next + (step % 2 ? swing * length : 0);
      ROWS.forEach(([drum], r) => { if (levels[r][step]) DRUMS[drum](t, GAIN[levels[r][step]]); });
      queue.push({ t, s: step });
      next += length;
      step = (step + 1) % 16;
    }
  };

  const draw = () => {
    if (!playing) return;
    let due = null;
    while (queue.length && queue[0].t <= audio.currentTime) due = queue.shift();
    if (due) {
      light(due.s);
      if (!grid.contains(document.activeElement)) showHalf(due.s >> 3);
      const hit = levels[0][due.s] || levels[1][due.s];
      document.querySelector('.drum').classList.toggle('hit', hit > 0);
    }
    requestAnimationFrame(draw);
  };

  const stop = () => {
    playing = false;
    clearInterval(timer);
    queue.length = 0;
    light(-1);
    document.querySelector('.drum').classList.remove('hit');
    $('play').setAttribute('aria-pressed', 'false');
    $('play').lastElementChild.textContent = 'Play';
  };
  const play = async () => {
    playing = true;
    $('play').setAttribute('aria-pressed', 'true');
    $('play').lastElementChild.textContent = 'Stop';
    await start();
    if (!playing) return;
    step = 0;
    next = audio.currentTime + 0.06;
    clearInterval(timer);
    timer = setInterval(schedule, 25);
    schedule();
    draw();
  };
  $('play').addEventListener('click', () => (playing ? stop() : play()));
  // A hidden tab's timers slow down too much to keep time.
  document.addEventListener('visibilitychange', () => { if (document.hidden && playing) stop(); });

  // ---- The controls ----

  const setTempo = bpm => { $('tempo').value = bpm; $('bpm').textContent = bpm; };
  const load = name => {
    const beat = BEATS[name];
    setTempo(beat.tempo);
    swing = beat.swing;
    ROWS.forEach(([drum], r) => {
      for (let s = 0; s < 16; s++) set(r, s, '.oxX'.indexOf((beat[drum] || '')[s] || '.'));
    });
  };
  for (const name of Object.keys(BEATS)) $('beat').add(new Option(name));
  $('beat').addEventListener('change', e => load(e.target.value));
  $('tempo').addEventListener('input', e => setTempo(e.target.value));
  $('clear').addEventListener('click', () => ROWS.forEach((_, r) => levels[r].forEach((_, s) => set(r, s, 0))));
  $('beat').value = 'Rock'; // The browser may have kept another choice from before a reload.
  load('Rock');
}

{
  // The visitor's system goes first in the list, and the big button downloads for it.
  const agent = navigator.userAgent;
  const os = /Android/.test(agent) ? ['android', 'Android']
    // An iPad calls itself a Mac, but a Mac has no touch screen.
    : /iPhone|iPad|iPod/.test(agent) || (/Macintosh/.test(agent) && navigator.maxTouchPoints > 1) ? ['ios', 'iPhone and iPad']
    : /Windows/.test(agent) ? ['windows', 'Windows']
    : /Macintosh/.test(agent) ? ['macos', 'macOS']
    : /Linux/.test(agent) && !/CrOS/.test(agent) ? ['linux', 'Linux']
    : null;
  const mine = os && document.querySelector(`[data-os="${os[0]}"]`);
  const get = document.getElementById('get');
  if (mine) {
    mine.classList.add('yours');
    mine.parentElement.prepend(mine);
    get.textContent = `Get it for ${os[1]}`;
  }

  // File names carry the version, so ask GitHub for the newest release's. If it does not answer,
  // the links keep leading to the releases page.
  fetch('https://api.github.com/repos/rrgmc/ticktapdrum/releases/latest')
    .then(answer => (answer.ok ? answer.json() : Promise.reject(new Error(answer.status))))
    .then(release => {
      for (const link of document.querySelectorAll('[data-asset]')) {
        const asset = release.assets.find(a => a.name.endsWith(link.dataset.asset));
        if (asset) link.href = asset.browser_download_url;
      }
      document.getElementById('version').textContent = `See what’s new in version ${release.tag_name.replace(/^v/, '')}`;
      // iOS needs the steps beside the file, and Linux a choice, so there the button only scrolls.
      if (mine && !['ios', 'linux'].includes(os[0])) get.href = mine.querySelector('.button').href;
    })
    .catch(() => {});
}
