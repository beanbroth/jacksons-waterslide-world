import { play } from './audio.js';
import { Spring, calm, clamp, wake } from './feel.js';
import { BLUE, INK, LAYERS, ORANGE, RED, advance, cut, letter } from './sticker.js';

// Lengths are in the art's own units
export const ART = { width: 1240, height: 690 };
const BLEED = 110;
const MIDDLE = ART.width / 2;
const TRACK = 5;

const POSE = [3.2, 0.4];
const SWELL = [4, 0.4];
const STAGGER = 0.045;
const FALL = -204;
const FALL_TURN = 16;
const BOB = 5;
const REACH = 336;
const NUDGE = 18;
const LIFT = 36;
const LEAN = 7;
const GROW = 0.14;
const KNOCK_SPEED = 3170;
const KNOCK_REACH = 408;
const KNOCK_LIFT = 98;
const KNOCK_TURN = 18;
const KNOCK_GROW = 0.16;

// A line drops `sag` at its ends. Its first letter stands `first` times as tall on the same foot
const LINES = [
  { text: "JACKSON'S", size: 236, first: 1.22, foot: 214, sag: 28, paint: RED },
  { text: 'WATERSLIDE', size: 192, first: 1.2, foot: 422, sag: -14, paint: ORANGE },
  { text: 'WORLD', size: 200, first: 1.2, foot: 632, sag: 12, paint: ORANGE },
];

const TURN = 180 / Math.PI;
const wave = turns => Math.sin(turns * Math.PI * 2);

// A rubber ring for the O
function ring(size) {
  const out = size * 0.41, hole = size * 0.15, middle = (out + hole) / 2, tube = out - hole;
  const circle = (pen, r) => {
    pen.beginPath();
    pen.arc(0, 0, r, 0, Math.PI * 2);
  };
  const arcs = (pen, r, width, color, from, to) => {
    pen.lineWidth = width;
    pen.strokeStyle = color;
    pen.beginPath();
    pen.arc(0, 0, r, from, to);
    pen.stroke();
  };
  return {
    size, width: out * 2, height: out * 2,
    fill: pen => { circle(pen, out); pen.fill(); },
    line: pen => { circle(pen, out); pen.stroke(); },
    draw(pen) {
      for (let i = 12; i >= 0; i--) {
        pen.save();
        pen.translate(-0.034 * size * i / 12, 0.026 * size * i / 12);
        arcs(pen, middle, tube + 0.036 * size, i ? RED.side : RED.rim, 0, 7);
        pen.restore();
      }
      arcs(pen, middle, tube - 0.008 * size, '#fff', 0, 7);
      pen.lineCap = 'butt';
      for (let i = 0; i < 4; i++) {
        const from = (i * 0.5 + 0.12) * Math.PI;
        arcs(pen, middle, tube - 0.008 * size, RED.rim, from - 0.03, from + 0.29 * Math.PI + 0.03);
        arcs(pen, middle, tube - 0.008 * size, RED.face, from, from + 0.29 * Math.PI);
      }
      pen.lineCap = 'round';
      pen.fillStyle = BLUE.face;
      circle(pen, hole - 0.012 * size);
      pen.fill();
      arcs(pen, hole - 0.022 * size, 0.024 * size, BLUE.side, Math.PI * 0.98, Math.PI * 1.72);
      arcs(pen, out - 0.05 * size, 0.024 * size, 'rgb(255 255 255 / 0.75)', -Math.PI * 0.42, -Math.PI * 0.1);
    },
  };
}

// A water drop for the apostrophe
function drop(size) {
  const r = size * 0.105, path = new Path2D(`M0 ${-r * 1.9}C${r * 0.35} ${-r * 0.9} ${r} ${-r * 0.35} ${r} ${r * 0.35}A${r} ${r} 0 0 1 ${-r} ${r * 0.35}C${-r} ${-r * 0.35} ${-r * 0.35} ${-r * 0.9} 0 ${-r * 1.9}Z`);
  return { size, width: r * 2, height: r * 3.2, lit: [[r * 0.6, r * 0.3, size * 0.07]], paint: BLUE, fill: pen => pen.fill(path), line: pen => pen.stroke(path) };
}

// The splash WORLD lands in
function splash() {
  const half = 'M-30 104H0C90 128 150 92 236 106C330 122 420 118 500 92C566 74 604 28 590 -32C578 -6 556 2 530 -4C544 -52 530 -92 492 -118C500 -72 484 -44 446 -38C440 -68 420 -90 388 -98C396 -66 376 -48 330 -50H-30Z';
  const right = new Path2D(half), left = new Path2D(), beads = new Path2D();
  left.addPath(right, new DOMMatrix([-1, 0, 0, 1, 0, 0]));
  for (const x of [-568, 568]) {
    beads.moveTo(x + 15, -84);
    beads.arc(x, -84, 15, 0, Math.PI * 2);
  }
  // Apart, since shapes wound opposite ways cut holes in each other
  const all = (pen, method) => { for (const path of [left, right, beads]) pen[method](path); };
  return {
    size: 236, width: 1190, height: 240,
    fill: pen => all(pen, 'fill'),
    line: pen => all(pen, 'stroke'),
    draw(pen) {
      pen.strokeStyle = BLUE.rim;
      pen.lineWidth = 9;
      all(pen, 'stroke');
      pen.fillStyle = BLUE.face;
      all(pen, 'fill');
      pen.globalCompositeOperation = 'source-atop';
      pen.fillStyle = '#1590ea';
      pen.beginPath();
      pen.moveTo(-600, 52);
      for (let x = -600; x < 600; x += 120) pen.bezierCurveTo(x + 40, 24, x + 80, 80, x + 120, 52);
      pen.lineTo(600, 200);
      pen.lineTo(-600, 200);
      pen.fill();
      pen.globalCompositeOperation = 'source-over';
      pen.strokeStyle = BLUE.shine;
      pen.lineWidth = 9;
      for (const side of [-1, 1]) {
        pen.beginPath();
        pen.moveTo(side * 512, -72);
        pen.quadraticCurveTo(side * 518, -40, side * 504, -14);
        pen.moveTo(side * 576, 10);
        pen.quadraticCurveTo(side * 566, 34, side * 546, 44);
        pen.stroke();
      }
    },
  };
}

function lay() {
  const groups = [[{ shape: splash(), x: MIDDLE, y: 556, turn: 0 }]];
  for (const { text, size, first, foot, sag, paint } of LINES) {
    const shapes = [...text].map((glyph, i) => {
      const shape = glyph === "'" ? drop(size) : text === 'WORLD' && glyph === 'O' ? ring(size) : letter(glyph, i ? size : size * first, paint);
      shape.across = glyph === "'" ? size * 0.2 : shape.draw ? shape.width + size * 0.03 : advance(glyph, shape.size);
      return shape;
    });
    const width = shapes.reduce((sum, s) => sum + s.across + TRACK, -TRACK);
    let x = MIDDLE - width / 2;
    groups.push(shapes.map(shape => {
      const at = x + shape.across / 2, u = (at - MIDDLE) / (width / 2);
      x += shape.across + TRACK;
      const high = shape.paint === BLUE ? size * 0.56 : shape.height / 2;
      return { shape, x: at, y: foot - high + sag * u * u, turn: Math.atan(2 * sag * u / (width / 2)) };
    }));
  }
  let i = 0;
  for (const piece of groups.flat())
    Object.assign(piece, { i: i++, wait: 0, knock: 0, knockIn: 0, dx: new Spring(POSE), dy: new Spring(POSE), lean: new Spring(POSE), grow: new Spring(SWELL) });
  return groups;
}

function paint(pen, groups) {
  for (const group of groups)
    for (let layer = 0; layer < LAYERS; layer++)
      for (const p of group) {
        const size = p.wait > 0 ? 0 : Math.max(0, 1 + p.grow.value);
        if (!size) continue;
        const sheet = p.sheets[layer], wide = sheet.width / p.scale, high = sheet.height / p.scale;
        pen.save();
        pen.translate(p.x + p.dx.value, p.y + p.dy.value);
        pen.rotate(p.lean.value / TURN);
        pen.scale(size, size);
        pen.drawImage(sheet, -wide / 2, -high / 2, wide, high);
        pen.restore();
      }
}

const cutAll = (groups, scale) => {
  for (const p of groups.flat()) Object.assign(p, { scale, sheets: cut(p.shape, scale, p.turn) });
};

// The logo standing still, `width` wide with its top left at x, y
export function drawLogo(pen, x, y, width) {
  const groups = lay(), scale = width / ART.width;
  cutAll(groups, scale);
  pen.save();
  pen.translate(x, y);
  pen.scale(scale, scale);
  paint(pen, groups);
  pen.restore();
}

// The app's icon: the J, with the sky and the water behind it when it must fill the square
export function drawIcon(pen, size, full) {
  pen.save();
  pen.scale(size / 512, size / 512);
  if (full) {
    const sky = pen.createLinearGradient(0, 0, 0, 512);
    sky.addColorStop(0, '#8fdcff');
    sky.addColorStop(1, '#2fb4ff');
    pen.fillStyle = sky;
    pen.fillRect(0, 0, 512, 512);
    pen.fillStyle = '#1590ea';
    pen.beginPath();
    pen.moveTo(0, 400);
    for (let x = 0; x < 512; x += 128) pen.bezierCurveTo(x + 42, 360, x + 86, 440, x + 128, 400);
    pen.lineTo(512, 512);
    pen.lineTo(0, 512);
    pen.fill();
  }
  const shape = letter('J', full ? 380 : 500, RED);
  const scale = size / 512, sheets = cut(shape, scale, -0.08), wide = sheets[0].width / scale, high = sheets[0].height / scale;
  for (const sheet of sheets) pen.drawImage(sheet, 256 - wide / 2 + (full ? 0 : 8), 238 - high / 2, wide, high);
  pen.restore();
}

// A canvas in `holder` as wide as it is, alive between open() and close()
export function logo(holder) {
  const canvas = document.createElement('canvas');
  const pen = canvas.getContext('2d');
  canvas.setAttribute('role', 'img');
  canvas.setAttribute('aria-label', "Jackson's Waterslide World");
  holder.append(canvas);
  const groups = lay(), pieces = groups.flat(), letters = pieces.slice(1);
  let scale = 0, real = 0, pointer = null, over = null, clock = 0, open = false;

  function fit() {
    const width = holder.clientWidth;
    if (!width) return;
    const ratio = Math.min(devicePixelRatio || 1, 3);
    scale = width / ART.width;
    holder.style.height = ART.height * scale + 'px';
    if (Math.abs(scale * ratio / real - 1) > 0.01) {
      real = scale * ratio;
      cutAll(groups, real);
    }
    canvas.width = Math.round((ART.width + BLEED * 2) * real);
    canvas.height = Math.round((ART.height + BLEED * 2) * real);
    canvas.style.width = (ART.width + BLEED * 2) * scale + 'px';
    canvas.style.margin = -BLEED * scale + 'px';
    draw();
  }

  function draw() {
    pen.setTransform(1, 0, 0, 1, 0, 0);
    pen.clearRect(0, 0, canvas.width, canvas.height);
    pen.setTransform(real, 0, 0, real, BLEED * real, BLEED * real);
    paint(pen, groups);
  }

  function local(event) {
    const box = holder.getBoundingClientRect();
    return { x: (event.clientX - box.left) / scale, y: (event.clientY - box.top) / scale };
  }

  function under(at) {
    return at && letters.findLast(({ x, y, shape }) => Math.abs(at.x - x) < shape.width / 2 && Math.abs(at.y - y) < shape.height / 2);
  }

  function step(dt) {
    if (!open) return true;
    if (!scale) return false;
    clock += dt;
    holder.style.transform = `translateY(${(3 * wave(clock / 2.4)).toFixed(2)}px) rotate(${(-2 + 1.5 * wave(clock / 3.6)).toFixed(3)}deg)`;
    const now = under(pointer) ?? null;
    if (now !== over) {
      over = now;
      if (over) {
        over.lean.kick(over.i % 2 ? -LEAN : LEAN);
        play('hover');
      }
    }
    for (const p of pieces) {
      if (p.wait > 0) {
        p.wait -= dt;
        continue;
      }
      const bob = clock / 2 - p.i * 0.7 / (2 * Math.PI);
      let x = 0, y = BOB * wave(bob), lean = p === pieces[0] ? 0 : wave(bob + 0.25), grow = 0;
      if (pointer && p !== pieces[0]) {
        const dx = pointer.x - p.x, dy = pointer.y - p.y, far = Math.hypot(dx, dy);
        const t = clamp(1 - far / REACH, 0, 1), near = t * t * (3 - 2 * t), nudge = Math.min(1, NUDGE / (far || 1));
        x += dx * nudge * near;
        y += (dy * nudge - LIFT) * near;
        lean += LEAN * clamp(dx / REACH, -1, 1) * near;
        grow = GROW * near;
      }
      if (p.knock && (p.knockIn -= dt) <= 0) {
        p.dy.kick(-KNOCK_LIFT * Math.abs(p.knock));
        p.lean.kick(KNOCK_TURN * p.knock);
        p.grow.kick(KNOCK_GROW * Math.abs(p.knock));
        p.knock = 0;
      }
      p.dx.step(x, dt);
      p.dy.step(y, dt);
      p.lean.step(lean, dt);
      p.grow.step(grow, dt);
    }
    draw();
    return false;
  }

  new ResizeObserver(fit).observe(holder);
  addEventListener('pointermove', event => { if (open && event.pointerType === 'mouse') pointer = local(event); });
  document.documentElement.addEventListener('pointerleave', () => { pointer = null; });
  // Every letter jumps, the one hit first and hardest
  canvas.addEventListener('pointerdown', event => {
    const at = local(event);
    play('pop');
    for (const p of letters) {
      const far = Math.hypot(p.x - at.x, p.y - at.y);
      p.knockIn = far / KNOCK_SPEED;
      p.knock = (p.x < at.x ? -1 : 1) / (1 + far / KNOCK_REACH);
    }
  });

  return {
    open() {
      open = true;
      fit();
      if (calm.matches) return;
      pieces.forEach((p, i) => {
        p.wait = i * STAGGER;
        p.knock = 0;
        p.dx.set(0);
        p.dy.set(FALL);
        p.lean.set(i % 2 ? -FALL_TURN : FALL_TURN);
        p.grow.set(-1);
      });
      wake(step);
    },
    close() {
      open = false;
    },
  };
}
