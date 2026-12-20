// Semua gambar memakai piksel bulat dalam kanvas asli 240 × 160.
export function gardenArt(ctx, bytes, layout) {
  const sprites = [];
  for (let i = 0; i < bytes.length; i += 1024) {
    const c = document.createElement('canvas');
    c.width = c.height = 16;
    c.getContext('2d').putImageData(
      new ImageData(new Uint8ClampedArray(bytes.slice(i, i + 1024)), 16, 16),
      0,
      0,
    );
    sprites.push(c);
  }
  ctx.imageSmoothingEnabled = false;
  const round = Math.round,
    sin = Math.sin,
    cos = Math.cos;
  function box(x, y, w, h, color) {
    ctx.fillStyle = color;
    ctx.fillRect(round(x), round(y), round(w), round(h));
  }
  function oval(x, y, rx, ry, col) {
    for (let j = -ry; j <= ry; j++) {
      const w = round(rx * Math.sqrt(1 - (j * j) / (ry + 0.35) ** 2));
      box(x - w, y + j, 2 * w + 1, 1, col);
    }
  }
  function line(x, y, u, v, color) {
    const n = Math.ceil(Math.max(Math.abs(u - x), Math.abs(v - y))) || 1;
    for (let i = 0; i <= n; i++) box(x + ((u - x) * i) / n, y + ((v - y) * i) / n, 1, 1, color);
  }
  function print(str, x, y, color = '#fff7cf', size = 8) {
    ctx.font = 'bold ' + size + 'px monospace';
    ctx.textAlign = 'center';
    ctx.fillStyle = color;
    ctx.fillText(str, round(x), round(y));
  }
  function sprite(id, x, y, size = 16, flip = false) {
    ctx.save();
    ctx.translate(round(x), round(y));
    if (flip) ctx.scale(-1, 1);
    ctx.drawImage(sprites[id], -size / 2, -size, size, size);
    ctx.restore();
  }
  function portal(x, y, t) {
    oval(x, y, 12, 3, '#365953');
    oval(x, y - 10, 10, 13, '#515184');
    oval(x, y - 10, 8, 12, '#88ded0');
    oval(x, y - 10, 6, 10, '#7068af');
    oval(x, y - 10, 4, 8, '#b6a6f5');
    for (let i = 0; i < 10; i++) {
      const a = i * 0.63 + t / 22;
      box(x + cos(a) * 9, y - 10 + sin(a) * 12, 2, 2, '#fff5ab');
    }
  }
  function hedge(x, y, seed, low = false) {
    const h = low ? 3 : 10;
    oval(x + 2, y + 1, 10, 3, '#567857');
    box(x - 8, y - h, 17, h, '#335e50');
    box(x - 7, y - h, 15, h - 2, '#4f855b');
    for (let i = -1; i < 2; i++) {
      let u = x + i * 5,
        w = y - h + (i === 0 ? -3 : 0);
      oval(u, w, 5, 4, '#3f7355');
      oval(u, w - 1, 5, 3, low ? '#74b78a' : '#79a65f');
      oval(u - 1, w - 2, 3, 2, low ? '#a9d392' : '#9fc26e');
      box(u - 2, w - 3, 2, 1, '#cee497');
      if ((seed + i) % 4 === 0) {
        box(u + 1, w, 2, 2, '#c3696e');
        box(u + 1, w, 1, 1, '#ffc4a2');
      }
    }
  }
  function tree(x, y) {
    oval(x, y, 12, 4, '#507350');
    box(x - 3, y - 16, 6, 16, '#765449');
    box(x - 2, y - 12, 2, 11, '#b77c55');
    for (const [dx, dy] of [
      [-6, -14],
      [6, -14],
      [0, -21],
    ]) {
      oval(x + dx, y + dy, 9, 9, '#325a51');
      oval(x + dx, y + dy - 2, 9, 7, '#53865d');
      oval(x + dx - 1, y + dy - 4, 7, 5, '#88ae60');
      oval(x + dx - 2, y + dy - 6, 4, 2, '#b6d27d');
      box(x + dx + 3, y + dy, 3, 3, '#a45259');
      box(x + dx + 3, y + dy, 2, 1, '#ffb484');
    }
  }
  function gear(i, x, y) {
    if (i === 4) {
      for (let j = 0; j < 7; j++) {
        box(x - 4 + j, y + 1 - j, 4, 3, '#444553');
        box(x - 3 + j, y + 1 - j, 2, 2, '#fff0b2');
      }
      line(x - 6, y + 1, x - 2, y + 5, '#894e42');
      line(x - 5, y + 1, x - 2, y + 4, '#f2a856');
    } else if (i === 5) {
      oval(x, y, 5, 6, '#385956');
      oval(x, y - 1, 4, 5, '#8fce6c');
      line(x, y + 5, x, y - 4, '#f4e69a');
      line(x, y, x - 3, y - 3, '#528e57');
      line(x, y + 2, x + 3, y - 2, '#528e57');
    } else {
      box(x - 1, y, 3, 6, '#794d40');
      for (const a of [-1, 1]) {
        line(x, y, x + 4 * a, y - 5, '#6d4738');
        line(x + 1, y, x + 4 * a + 1, y - 5, '#d9914f');
      }
      box(x - 4, y - 5, 9, 1, '#52504b');
      box(x - 1, y - 6, 3, 3, '#ffd86a');
    }
  }
  function draw(s, debug) {
    const t = s.time;
    const anchorX = Math.min(28.1, Math.max(6.65, s.p.x)),
      anchorY = Math.min(8.3, Math.max(4.8, s.p.y));
    const project = (x, y) => [
      round(120 + (x - anchorX) * 16 - (y - anchorY) * 3),
      round(80 + (y - anchorY) * 12),
    ];
    const objects = [];
    function place(x, y, fn) {
      const [u, w] = project(x, y);
      if (u > -20 && u < 260 && w > -12 && w < 195) objects.push({ y, draw: () => fn(u, w) });
    }
    box(0, 0, 240, 160, '#37574e');
    for (let y = 0; y < layout.map.length; y++)
      for (let x = 0; x < layout.map[y].length; x++) {
        const c = layout.map[y][x],
          [u, w] = project(x, y);
        if (u < -22 || u > 262 || w < -10 || w > 195) continue;
        const seed = (x * 47 + y * 31 + x * y * 7) % 101;
        const wet = '~w='.includes(c);
        const ground = wet
          ? c === 'w'
            ? '#62b4b0'
            : '#468d9b'
          : c === 'm'
            ? '#78b683'
            : c === '.' || c === '!'
              ? '#d8bb85'
              : x > 26
                ? '#babb73'
                : ['#adc76e', '#b2ca72', '#aec870'][seed % 3];
        for (let j = -6; j < 6; j++) box(u - 8 - round(j / 4), w + j, 16, 1, ground);
        if (wet) {
          box(u - 6 + sin(t / 20 + seed) * 2, w - 3, 5, 1, '#99dad0');
          box(u + 1, w + 3, 3, 1, '#408e95');
          if (c === '=' && s.bridge) {
            for (let k = 0; k < 4; k++)
              if ((x - 20) * 4 + k < (46 - s.opening) / 5) {
                box(u - 8 + k * 4, w - 6, 4, 12, '#795444');
                box(u - 8 + k * 4, w - 6, 3, 10, '#dc9e5d');
                box(u - 8 + k * 4, w - 5, 3, 1, '#ffda89');
              }
          }
        } else if (c === '.' || c === '!') {
          for (let i = 0; i < 3; i++) {
            const a = u - 6 + i * 5,
              b = w + ((seed + i * 7) % 8) - 4;
            box(a, b, 4, 3, '#b39772');
            box(a, b, 4, 2, '#edd8a5');
          }
        } else {
          const a = u + (seed % 11) - 5,
            b = w + (seed % 7) - 3;
          line(a - 1, b - 1, a, b + 1, '#709951');
          line(a, b + 1, a + 2, b - 1, '#8ba95e');
          box(a + 3, b + 2, 2, 1, '#d4df88');
          if (seed % 5 === 0) {
            oval(a, b - 2, 2, 1, '#fff3b6');
            box(a, b - 2, 1, 1, '#ee9261');
          }
          if (seed % 13 === 0) {
            box(a, b - 2, 2, 3, '#ffdeb2');
            oval(a + 1, b - 3, 3, 1, '#c86252');
            box(a, b - 4, 1, 1, '#ffecd0');
          }
        }
        if (c === '#')
          place(x, y + 0.28, (a, b) => {
            if (y === 14 && x % 7 >= 4) {
              box(a - 10, b - 9, 20, 3, '#775346');
              box(a - 10, b - 9, 20, 2, '#dfae6b');
              box(a - 10, b - 4, 20, 3, '#845744');
              box(a - 10, b - 4, 20, 2, '#c6915b');
              box(a - 3, b - 12, 6, 14, '#855844');
              box(a - 2, b - 12, 4, 12, '#e4ad6b');
              box(a - 2, b - 13, 4, 2, '#ffe59f');
              return;
            }
            if ((x === 0 || y === 0 || x === 35 || y === 14) && seed % 3 === 0) tree(a, b);
            else if (x === 23 || x === 24) {
              box(a - 6, b - 13, 12, 13, '#737d70');
              box(a - 5, b - 12, 8, 10, '#a7b096');
              box(a - 7, b - 14, 14, 3, '#d4d2a6');
              box(a - 6, b - 15, 6, 2, '#78935b');
            } else hedge(a, b, seed);
          });
        if (c === 'b') place(x, y + 0.35, (a, b) => hedge(a, b, seed, true));
        if (c === '|' && (!s.bridge || s.items !== 127 || s.arena)) {
          for (let k = -6; k <= 6; k += 4) box(u + k, w - 9, 2, 14, '#775441');
          box(u - 7, w - 6, 16, 3, '#d59a62');
        }
        if (c === '!') {
          box(u - 1, w - 6, 2, 10, '#715040');
          box(u - 6, w - 10, 12, 7, '#815642');
          box(u - 5, w - 9, 10, 5, '#edbe7e');
          print('→', u, w - 4, '#624937');
        }
        if (c === '^')
          for (let j = -6; j <= 6; j += 4) {
            box(u + j - 1, w, 4, 2, '#a36457');
            if (s.thorns) {
              box(u + j, w - 4, 2, 5, '#a14c51');
              box(u + j, w - 6, 1, 3, '#fff0c5');
            } else if (t % 150 > 65) box(u + j, w - 2, 1, 2, '#fff4b2');
          }
        if (c === 'f') {
          oval(u, w, 4, 3, '#f7d389');
          oval(u, w, 2, 1, '#b16f45');
          box(u + 4 + (round(t / 3) % 7), w - 2, 4, 1, '#fff6da');
        }
      }
    const [ox, oy] = project(15, 7);
    for (let i = 0; i < 156; i++) {
      const a = i * 0.12 + t * 0.06,
        r = i * 0.19;
      box(ox + cos(a) * r, oy + sin(a) * r * 0.74, 2, 1, i % 7 < 2 ? '#ddfae3' : '#377d8f');
    }
    const [lx, ly] = project(s.leaf.x, s.leaf.y);
    oval(lx, ly, 9, 5, '#3e805f');
    oval(lx, ly - 1, 8, 4, '#96ca72');
    line(lx - 6, ly, lx + 6, ly - 2, '#d4e68f');
    place(s.acorn.x, s.acorn.y, (x, y) => {
      oval(x, y - 3, 4, 4, '#975839');
      oval(x, y - 4, 3, 3, '#e19354');
      box(x - 4, y - 7, 9, 3, '#6e483d');
      box(x + sin(t / 4) * 2, y - 9, 2, 3, '#604238');
    });
    place(1, 11, (x, y) => portal(x, y, t));
    if (s.won) place(34, 7, (x, y) => portal(x, y, t));
    layout.items.forEach(([x, y], i) => {
      if (s.items & (1 << i)) return;
      place(x, y, (a, b) => {
        oval(a, b + 2, 6, 2, '#75854f');
        const h = b - 6 + round(sin(t / 15 + i));
        if (i < 4) {
          oval(a, h, 6, 6, '#6b5062');
          oval(a, h - 1, 5, 5, '#8568ac');
          print('ABCD'[i], a, h + 2);
        } else {
          oval(a, h, 8, 7, '#f4d57b');
          gear(i, a, h);
        }
        box(a + 6, h - 6, 1, 3, '#fffbd2');
        box(a + 5, h - 5, 3, 1, '#fffbd2');
      });
    });
    s.cats.forEach((cat, i) => {
      if (cat.hp === 0 && !cat.timer) return;
      place(cat.pos.x, cat.pos.y, (x, y) => {
        oval(x, y, 7, 2, '#5d8054');
        sprite((Math.abs(cat.dir.x) > 0.6 ? 4 : 2) + i, x, y + 1 + round(sin(t / 7)), 16, cat.dir.x > 0);
        if (['Attack', 'Detect'].includes(cat.action)) {
          box(x - 3, y - 25, 7, 9, '#fff1c9');
          print('!', x, y - 17, '#a53735', 9);
        }
        if (s.arena) {
          box(x - 6, y - 16, 12, 2, '#75414b');
          box(x - 6, y - 16, cat.hp * 4, 2, '#ffb071');
        }
        if (debug)
          line(x, y, ...project(cat.pos.x + cat.dir.x * 1.2, cat.pos.y + cat.dir.y * 1.2), '#9b3c49');
      });
    });
    if (s.shot) {
      const [x, y] = project(s.shot.p.x, s.shot.p.y);
      oval(x, y - 6, 2, 2, '#fbe48a');
    }
    place(s.p.x, s.p.y, (x, y) => {
      oval(x, y, 7, 2, '#637c55');
      if (s.inv % 8 < 5)
        sprite(
          s.dir.y < -0.6 ? 1 : 0,
          x,
          y + 1 - (s.won || Math.hypot(s.vel.x, s.vel.y) > 0.01 ? round(Math.abs(sin(t / 6)) * 2) : 0),
          16,
          s.dir.x < 0,
        );
      if (s.shield) gear(5, x + 5, y - 5);
      if (s.slash >= 16) {
        const theta = Math.atan2(s.dir.y, s.dir.x);
        for (let j = 0; j < 25; j++) {
          const a = theta - 1 + j / 12;
          box(x + cos(a) * 19, y - 6 + sin(a) * 14, 2, 2, '#fff2a9');
        }
        gear(4, x + s.dir.x * 11, y - 7 + s.dir.y * 9);
      }
      if (debug) {
        for (const [vec, color] of [
          [s.vel, '#174763'],
          [s.force, '#b35349'],
        ]) {
          line(x, y, ...project(s.p.x + vec.x * 18, s.p.y + vec.y * 18), color);
        }
      }
    });
    objects.sort((a, b) => a.y - b.y).forEach((o) => o.draw());
    if (!debug && (s.vel.x || s.vel.y) && t % 12 < 8) {
      const [u, w] = project(s.p.x - s.vel.x * 6, s.p.y - s.vel.y * 6);
      box(u - 3, w - (t % 4), 2, 1, '#f5e9b5');
      box(u + 3, w + 1, 1, 1, '#ffe7a8');
    }
    for (let i = 0; i < 12; i++) {
      const x = (i * 43 + t / 5) % 244,
        y = (i * 69 + t / 9 + sin(t / 21 + i) * 3) % 160;
      box(x, y, 2, 1, '#f5e9a4');
    }
    box(3, 3, 43, 10, '#28463d');
    for (let i = 0; i < 5; i++) {
      const x = 6 + i * 8,
        col = i < s.hp ? '#fa897d' : '#63736a';
      box(x, 5, 2, 2, col);
      box(x + 3, 5, 2, 2, col);
      box(x, 7, 5, 2, col);
      box(x + 1, 9, 3, 1, col);
      box(x + 2, 10, 1, 1, col);
    }
    box(164, 3, 73, 16, '#28463d');
    for (let i = 4; i < 7; i++) {
      const x = 173 + (i - 4) * 15;
      if (s.items & (1 << i)) gear(i, x, 11);
      else box(x - 4, 10, 8, 2, '#70866d');
    }
    print([16, 32, 64].filter((k) => k & s.items).length + '/3', 225, 14);
    if (s.slash) box(167, 17, 12 * (1 - s.slash / 25), 1, '#ffe393');
    if (s.reload) box(197, 17, 12 * (1 - s.reload / 48), 1, '#ffe393');
    if (debug) {
      box(2, 138, 236, 20, '#203644');
      print(
        'v ' +
          s.vel.x.toFixed(3) +
          ', ' +
          s.vel.y.toFixed(3) +
          '   |v| ' +
          Math.hypot(s.vel.x, s.vel.y).toFixed(3),
        120,
        146,
        '#9edaf6',
      );
      print(
        'Gaya ' +
          s.force.x.toFixed(3) +
          ', ' +
          s.force.y.toFixed(3) +
          '   arah ' +
          s.dir.x.toFixed(1) +
          ', ' +
          s.dir.y.toFixed(1),
        120,
        155,
        '#ffbc95',
      );
    }
    if (s.exit) {
      box(28, 56, 184, 45, '#23394a');
      print('Level 1 Completed', 120, 75, '#f7dc86', 12);
      print('3/3 alat   4/4 vektor   2/2 kucing', 120, 92);
    }
  }
  function comic(i, t) {
    box(0, 0, 240, 160, '#252239');
    box(7, 7, 226, 119, '#ffe6ae');
    box(9, 9, 222, 115, ['#b9ce74', '#8e464d', '#ca805e', '#416759'][i]);
    ctx.save();
    ctx.beginPath();
    ctx.rect(9, 9, 222, 115);
    ctx.clip();
    for (let j = 0; j < 38; j++) {
      const a = j * 0.165;
      line(
        120 + cos(a) * 75,
        66 + sin(a) * 41,
        120 + cos(a) * 155,
        66 + sin(a) * 90,
        i === 1 ? '#f8a064' : '#ffdfa6',
      );
    }
    if (i === 0) {
      sprite(0, 100, 111 + sin(t / 7) * 3, 80);
      sprite(6, 157, 95, 48);
    }
    if (i === 1) {
      for (const x of [62, 178]) {
        sprite(x === 62 ? 2 : 3, x + 9, 158, 152);
        for (let k = 0; k < 5; k++) {
          line(x - 31, 47 + k, x - 6, 56 + k, '#36253b');
          line(x + 30, 47 + k, x + 5, 56 + k, '#36253b');
        }
      }
    }
    if (i === 2) {
      sprite(4, 68, 93, 64, true);
      sprite(5, 124, 115, 64, true);
      sprite(0, 195, 84, 32);
    }
    if (i === 3) {
      sprite(0, 77, 111, 64);
      ctx.save();
      ctx.scale(3, 3);
      portal(57, 34, t);
      ctx.restore();
    }
    ctx.restore();
    print(
      [
        'Akhirnya, keju!',
        'Dia mengambil kejunya!',
        'Jangan biarkan dia kabur!',
        'Gawat! Ada jalan keluar!',
      ][i],
      120,
      146,
      '#fff5cf',
      10,
    );
  }
  return { draw, portal, comic, sprite, box, print };
}
