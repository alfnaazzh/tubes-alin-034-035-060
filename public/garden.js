import { gardenArt } from './garden-art.js';
import { drawVectorPreview } from './vector-preview.js';
const el = (id) => document.getElementById(id);
const near = (p, x, y, r = 1.2) => Math.hypot(p.x - x, p.y - y) <= r;
function goal(s, layout) {
  if (s.exit) return 'Level 1 Completed';
  if (s.won) return near(s.p, 34, 7, 0.75) ? 'E · Masuk portal' : 'Portal keluar →';
  if (s.arena) return 'Usir kedua kucing · Spasi / Q / Shift';
  if (!(s.items & 16)) return 'Cari pedang duri di labirin ↗';
  if (!(s.items & 32)) return 'Ambil perisai di kolam →';
  if ((s.items & 15) !== 15) {
    const i = [0, 1, 2, 3].find((j) => !(s.items & (1 << j)));
    const [x, y] = layout.items[i];
    const angle = Math.atan2(y - s.p.y, x - s.p.x);
    return 'Cari kristal ' + 'ABCD'[i] + ' ' + '→↘↓↙←↖↑↗'[(Math.round((angle * 4) / Math.PI) + 8) % 8];
  }
  if (!s.bridge) return near(s.p, 19, 7) ? 'E · Buka jembatan' : 'Ke papan di timur kolam →';
  if (s.opening) return 'Jembatan terbuka!';
  if (!(s.items & 64)) return 'Ambil pelontar di kuil →';
  return 'Masuk arena →';
}
function bridgePuzzle(g, layout, release) {
  const dialog = el('puzzle');
  const selectors = [el('col1'), el('col2')],
    inputs = [el('c1'), el('c2')];
  const vectors = layout.vectors.map(([x, y], i) => ({ x, y, label: 'ABCD'[i] }));
  selectors.forEach((sel, i) => {
    sel.replaceChildren(
      ...vectors.map(({ x, y, label }, j) => new Option(label + ' (' + x + ', ' + y + ')', j)),
    );
    sel.value = String(i);
  });
  function preview() {
    const [i, j] = selectors.map((f) => Number(f.value));
    const [a, b] = [vectors[i], vectors[j]];
    const [x, y] = inputs.map((f) => f.valueAsNumber);
    const [d] = g.preview(i, j);
    drawVectorPreview(el('plot'), el('result'), a, b, x, y, d === 0);
    el('det').textContent =
      'det = ' + d + ' · ' + (d === 0 ? 'Dependen, pilih arah lain' : 'Basis valid');
    el('clue').textContent =
      d === 0
        ? 'Kedua kolom segaris.'
        : 'Cramer · c₁ = ' +
          (4 * b.y - 2 * b.x) +
          ' / ' +
          d +
          '   c₂ = ' +
          (2 * a.x - 4 * a.y) +
          ' / ' +
          d;
    el('unlock').disabled = !d || ![x, y].every(Number.isFinite);
    return [i, j, x, y];
  }
  for (const f of [...selectors, ...inputs]) f.oninput = preview;
  el('bridge-form').onsubmit = (e) => {
    e.preventDefault();
    if (g.unlock(...preview())) dialog.close();
    else el('result').textContent += ' Dekatkan ujung panah ke bendera.';
  };
  dialog.onclose = release;
  return () => {
    inputs.forEach((f) => (f.value = ''));
    el('help-math').open = false;
    preview();
    release();
    dialog.showModal();
  };
}
export function adventure(mod, wasm, engine, ctx, data, release) {
  let saved = {};
  try {
    const entry = JSON.parse(data.garden || '{}');
    if (['yard', 'comic', 'portal', 'garden'].includes(entry?.phase)) saved = entry;
  } catch {
    /* Jika progres lama rusak, tetap muat posisi kebun. */
  }
  let phase = saved.phase || 'yard',
    panel = [0, 1, 2, 3].includes(saved.panel) ? saved.panel : 0,
    t = 0,
    paused = false,
    debug = phase !== 'garden';
  const garden = new mod.Garden(typeof saved.world === 'string' ? saved.world : '');
  const layout = JSON.parse(garden.layout());
  const art = gardenArt(ctx, mod.garden_sprites(), layout);
  const puzzle = bridgePuzzle(garden, layout, release);
  let s = JSON.parse(garden.snapshot()),
    lastStamp = '',
    notice = '',
    until = 0;
  let distance = data.distance_walked || 0;
  const actions = Array.from(el('actions').children);
  const gearBits = [16, 64, 32];
  if (phase !== 'yard') engine.open_portal();
  function switchTo(next) {
    phase = next;
    t = 0;
    release();
    if (next === 'garden') setDebug(false);
  }
  function next() {
    if (phase === 'comic' && ++panel > 3) switchTo('portal');
  }
  function pause() {
    if (phase === 'comic' || phase === 'pickup' || el('puzzle').open || s.exit) return;
    paused = !paused;
    release();
    el('pause').textContent = paused ? 'Lanjut' : 'Ⅱ Jeda';
  }
  function use() {
    if (paused || el('puzzle').open) return;
    if (phase === 'comic') {
      next();
      return;
    }
    if (
      phase === 'portal' &&
      !engine.is_spotted() &&
      near({ x: engine.get_pos_x() + 8, y: engine.get_pos_y() + 8 }, 232, 152, 15)
    ) {
      switchTo('garden');
      return;
    }
    if (phase !== 'garden') return;
    if (s.won && near(s.p, 34, 7, 0.75)) {
      garden.step(128);
      s = JSON.parse(garden.snapshot());
      return;
    }
    if (!s.bridge && near(s.p, 19, 7)) {
      if ((s.items & 63) === 63) {
        puzzle();
        return;
      }
      notice = 'Cari 4 kristal, pedang dan perisai';
      until = t + 120;
    } else if (near(s.p, 3, 11)) {
      notice = 'WASD · Cari pedang di timur laut';
      until = t + 150;
    } else if (near(s.p, 11, 7)) {
      notice = 'Naik daun di selatan pusaran';
      until = t + 150;
    } else if (near(s.p, 19, 7)) {
      notice = 'Seberangi jembatan →';
      until = t + 90;
    } else if (near(s.p, 25, 7)) {
      notice = 'Spasi · tebas   Q · lempar   Shift · lindung';
      until = t + 160;
    }
  }
  el('pause').onclick = pause;
  function setDebug(on) {
    debug = on;
    engine.set_vectors(on);
    el('vectors').setAttribute('aria-pressed', String(on));
  }
  el('vectors').onclick = () => setDebug(!debug);
  setDebug(debug);
  el('pause').textContent = 'Ⅱ Jeda';
  el('next').onclick = next;
  el('skip').onclick = () => switchTo('portal');
  el('interact').onclick = use;
  function key(e) {
    if (el('puzzle').open || e.repeat) return;
    if (e.code === 'Escape' || e.code === 'KeyP') pause();
    if (e.code === 'KeyV') el('vectors').click();
    if (e.code === 'KeyE') use();
  }
  function step(mask) {
    if (paused || el('puzzle').open) return;
    t++;
    if (phase === 'pickup') {
      if (t >= 60) switchTo('comic');
      return;
    }
    if (phase === 'comic') return;
    if (phase === 'garden') {
      const prev = s;
      garden.step(mask);
      s = JSON.parse(garden.snapshot());
      distance += s.steps - prev.steps;
      if (s.items !== prev.items) {
        const id = Math.log2(s.items ^ prev.items);
        notice = [
          'Kristal A',
          'Kristal B',
          'Kristal C',
          'Kristal D',
          'Thorn Blade · Spasi',
          'Leaf Shield · Shift',
          'Cheese Sling · Q',
        ][id];
        until = t + 80;
      }
      if (s.checkpoint !== prev.checkpoint) {
        notice = 'Checkpoint ' + (s.checkpoint + 1);
        until = t + 60;
      }
      if (s.won && !prev.won) {
        notice = 'Level 1 Completed · 3 alat · 4 kristal';
        until = t + 170;
      }
      return;
    }
    const dead = engine.is_spotted(),
      x = engine.get_pos_x(),
      y = engine.get_pos_y();
    engine.set_input(mask);
    engine.update();
    if (!(dead && !engine.is_spotted()))
      distance += Math.hypot(engine.get_pos_x() - x, engine.get_pos_y() - y);
    if (phase === 'yard' && !engine.is_spotted() && engine.cheese_distance() <= 9) {
      engine.open_portal();
      switchTo('pickup');
    }
  }
  function paint() {
    const inGarden = phase === 'garden',
      comic = phase === 'comic';
    el('film').hidden = !comic;
    el('buttons').hidden = comic;
    el('actions').hidden = !inGarden || s.won;
    actions.forEach((btn, i) => (btn.hidden = !(s.items & gearBits[i])));
    el('interact').hidden =
      phase !== 'portal' &&
      (!inGarden ||
        s.exit ||
        !(
          near(s.p, 3, 11) ||
          [11, 19, 25].some((x) => near(s.p, x, 7)) ||
          (s.won && near(s.p, 34, 7, 0.75))
        ));
    const label = phase === 'portal' ? 'E · Portal' : 'E';
    if (el('interact').textContent !== label) el('interact').textContent = label;
    if (comic) art.comic(panel, t);
    else if (inGarden) art.draw(s, debug);
    else {
      const pixels = new Uint8ClampedArray(wasm.memory.buffer, engine.get_buffer_ptr(), 240 * 160 * 4);
      ctx.putImageData(new ImageData(pixels, 240, 160), 0, 0);
      if (phase === 'pickup') {
        art.sprite(6, engine.portal_x() + 32, engine.portal_y() - t * 0.4, 16);
        art.box(0, 0, 240, 160, 'rgba(27,24,47,' + Math.max(0, (t - 22) / 38) + ')');
      }
      if (phase === 'portal') art.portal(engine.portal_x(), engine.portal_y() + 6, t);
    }
    if (paused) {
      art.box(0, 0, 240, 160, '#1b203980');
      art.print('Jeda', 120, 82, '#fff6dc', 12);
    }
    const x = inGarden ? s.p.x * 16 : engine.get_pos_x(),
      y = inGarden ? s.p.y * 16 : engine.get_pos_y();
    const title = inGarden ? 'Forbidden Garden · CP ' + (s.checkpoint + 1) : 'Peta kebun';
    const text =
      title + ' · ' + x.toFixed(1) + ', ' + y.toFixed(1) + ' · ' + distance.toFixed(1) + ' px';
    if (lastStamp !== text) {
      el('status').textContent = text;
      lastStamp = text;
    }
    let hud = inGarden
      ? t < until && !s.exit
        ? notice
        : goal(s, layout)
      : comic
        ? ''
        : phase === 'portal'
          ? 'Dekati portal · E'
          : phase === 'pickup'
            ? 'Keju ditemukan!'
            : engine.is_spotted()
              ? '! Tertangkap kucing'
              : 'WASD / ↑↓←→ · Cari keju';
    if (el('hud').textContent !== hud) el('hud').textContent = hud;
  }
  function payload() {
    return {
      distance_walked: distance,
      pos_x: engine.get_pos_x(),
      pos_y: engine.get_pos_y(),
      garden: JSON.stringify({
        phase: phase === 'pickup' ? 'comic' : phase,
        panel,
        world: garden.snapshot(),
      }),
    };
  }
  return {
    paint,
    step,
    key,
    payload,
    dispose: () => {
      el('puzzle').close();
      garden.free();
      engine.free();
    },
  };
}
