import { BLUE, GREEN, INK, LAYERS, ORANGE, RED, YELLOW, advance, cut, letter } from '/js/sticker.js';

// Lengths are in the art's own units
export const ART = { width: 1310, height: 850 };
// Round what is drawn, for the hat, the lights and the tilt
const LEFT = 28, TOP = 54;
const MIDDLE = 640;
// The hat's size as a share of the letter under it
const HAT = 0.0027;
const TRACK = 5;
const TILT = -0.035;
const EDGE = 8;
const BACKING = 13;

// A line drops `sag` at its ends. Its first letter stands `first` times as tall on the same foot
const LINES = [
  { text: "JACKSON'S", size: 236, first: 1.22, foot: 268, sag: 28, paint: RED },
  { text: 'WATERSLIDE', size: 192, first: 1.2, foot: 476, sag: -14, paint: ORANGE },
  { text: 'WORLD', size: 200, first: 1.2, foot: 686, sag: 12, paint: ORANGE },
];

const SNOW = '#ffffff', SNOW_SHADE = '#b9dcf5';
const SNOW_HIGH = 0.055;
const SNOW_DEEP = 0.075;
// How steep a ledge still holds snow, and the shortest one worth it as a share of the letter's size
const STEEP = 0.85;
const LEDGE = 0.13;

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

function drop(size) {
  const r = size * 0.105, path = new Path2D(`M0 ${-r * 1.9}C${r * 0.35} ${-r * 0.9} ${r} ${-r * 0.35} ${r} ${r * 0.35}A${r} ${r} 0 0 1 ${-r} ${r * 0.35}C${-r} ${-r * 0.35} ${-r * 0.35} ${-r * 0.9} 0 ${-r * 1.9}Z`);
  return { size, width: r * 2, height: r * 3.2, lit: [[r * 0.6, r * 0.3, size * 0.07]], paint: BLUE, bare: true, fill: pen => pen.fill(path), line: pen => pen.stroke(path) };
}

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
    size: 236, width: 1190, height: 240, bare: true,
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
  const groups = [[{ shape: splash(), x: MIDDLE, y: 610, turn: 0 }]];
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
  return groups;
}

const board = (width, height) => Object.assign(document.createElement('canvas'), { width, height }).getContext('2d', { willReadFrequently: true });

// Snow on every ledge of a shape that faces up: rounded heaps with a wavy foot, as paths round the shape's middle
function heaps(shape, seed) {
  const { size } = shape, room = 8, wide = Math.ceil(shape.width + room * 2), high = Math.ceil(shape.height + room * 2);
  const pen = board(wide, high);
  pen.translate(wide / 2, high / 2);
  shape.fill(pen);
  const { data } = pen.getImageData(0, 0, wide, high);
  const solid = (x, y) => data[(y * wide + x) * 4 + 3] > 127;
  const ledges = [];
  let open = [];
  for (let x = 0; x < wide; x++) {
    const next = [];
    for (let y = 1; y < high; y++) {
      if (!solid(x, y) || solid(x, y - 1)) continue;
      const old = open.find(run => !run.taken && Math.abs(run.at(-1)[1] - y) <= STEEP * 2);
      const run = old ?? [];
      run.taken = true;
      run.push([x, y]);
      // Nothing settles under a roof
      let sky = true;
      for (let up = y - 2; up > 0; up--) if (solid(x, up)) sky = false;
      run.roofed = (run.roofed ?? 0) + !sky;
      if (!old) ledges.push(run);
      next.push(run);
    }
    for (const run of next) run.taken = false;
    open = next;
  }
  const paths = [];
  ledges.forEach((run, r) => {
    // Its ends run on down the sides of round letters: cut them where they get too steep
    const slope = i => Math.abs(run[Math.min(i + 5, run.length - 1)][1] - run[Math.max(i - 5, 0)][1]) / 10;
    let from = 0, to = run.length - 1;
    while (from < to && slope(from) > STEEP) from++;
    while (to > from && slope(to) > STEEP) to--;
    const length = to - from;
    if (length < size * LEDGE || run.roofed > run.length * 0.3) return;
    const path = new Path2D(), top = [], foot = [], tall = Math.min(1, length / (size * 0.3)) * 0.4 + 0.6;
    for (let i = from; i <= to; i += 2) {
      const u = (i - from) / length, [x, y] = run[i];
      const round = Math.sqrt(Math.max(0, 1 - (2 * u - 1) ** 6)), wave = Math.sin(i / size * 21 + seed * 2.1 + r) * 0.5 + Math.sin(i / size * 43 + seed) * 0.22;
      top.push([x - wide / 2, y - high / 2 - SNOW_HIGH * size * round * tall * (1 + wave * 0.22)]);
      foot.push([x - wide / 2, y - high / 2 + SNOW_DEEP * size * round * tall * (1 + wave * 0.75)]);
    }
    [...top, ...foot.reverse()].forEach(([x, y], i) => (i ? path.lineTo(x, y) : path.moveTo(x, y)));
    path.closePath();
    paths.push(path);
  });
  return paths;
}

const stroke = (pen, path, color, width) => {
  pen.strokeStyle = color;
  pen.lineWidth = width;
  pen.stroke(path);
};

function snow(pen, paths, layer) {
  for (const path of paths) {
    if (layer === 0) stroke(pen, path, INK, (EDGE + 7) * 2);
    if (layer === 1) stroke(pen, path, SNOW, 14);
    if (layer < 2) continue;
    pen.save();
    pen.translate(-1, 5);
    stroke(pen, path, SNOW_SHADE, 5);
    pen.fillStyle = SNOW_SHADE;
    pen.fill(path);
    pen.restore();
    pen.fillStyle = SNOW;
    pen.fill(path);
    stroke(pen, path, SNOW, 3);
  }
}

// A thing of coloured paths on a white backing and an ink edge, like the letters
function sticker(pen, outline, draw) {
  pen.save();
  pen.translate(0, 9);
  stroke(pen, outline, INK, (BACKING + EDGE) * 2);
  pen.restore();
  stroke(pen, outline, INK, (BACKING + EDGE) * 2);
  stroke(pen, outline, '#fff', BACKING * 2);
  draw();
}

const blob = (path, x, y, r) => {
  path.moveTo(x + r, y);
  path.arc(x, y, r, 0, Math.PI * 2);
};

// A Santa hat whose brim's middle is at 0, 0 and is about 200 wide, its tip flopping to the left
function hat(pen) {
  const cone = new Path2D('M-84 -8C-78 -70 -40 -132 30 -150C70 -158 92 -140 92 -140C70 -126 74 -92 86 -8Z');
  const fold = new Path2D('M-84 -8C-78 -70 -40 -132 30 -150C-6 -116 -30 -70 -34 -8Z');
  const flop = new Path2D('M20 -148C66 -176 124 -158 142 -92C118 -112 84 -112 74 -96Z');
  const brim = new Path2D(), ball = new Path2D(), all = new Path2D();
  for (let i = 0; i < 8; i++) blob(brim, -92 + i * 26.5, (i % 2 ? 3 : -3) + 4, 23 + (i % 3) * 2);
  for (let i = 0; i < 9; i++) blob(ball, 146 + Math.cos(i * 0.785) * 15 * Math.min(i, 1), -80 + Math.sin(i * 0.785) * 15 * Math.min(i, 1), 17);
  for (const path of [cone, flop, brim, ball]) all.addPath(path);
  sticker(pen, all, () => {
    pen.fillStyle = RED.face;
    pen.fill(cone);
    pen.fillStyle = RED.rim;
    pen.fill(fold);
    pen.fill(flop);
    pen.save();
    pen.clip(flop);
    pen.fillStyle = RED.face;
    pen.beginPath();
    pen.ellipse(84, -160, 66, 38, 0.35, 0, Math.PI * 2);
    pen.fill();
    pen.restore();
    for (const path of [brim, ball]) {
      pen.save();
      pen.translate(-2, 6);
      pen.fillStyle = SNOW_SHADE;
      pen.fill(path);
      pen.restore();
      pen.fillStyle = SNOW;
      pen.fill(path);
    }
  });
}

function holly(pen) {
  const leaf = new Path2D('M0 0C8 -16 18 -14 22 -30C34 -24 44 -30 50 -44C62 -36 74 -40 84 -50C88 -36 96 -28 110 -26C100 -16 100 -4 106 8C92 6 82 12 76 24C66 14 54 14 44 22C38 10 20 12 0 0Z');
  const berries = [[-4, 6], [22, 14], [8, -14]];
  const turned = angle => new DOMMatrix().rotate(angle);
  const all = new Path2D();
  for (const angle of [-28, 188]) all.addPath(leaf, turned(angle));
  for (const [x, y] of berries) blob(all, x, y, 15);
  sticker(pen, all, () => {
    for (const [angle, face] of [[-28, GREEN.face], [188, '#35b94b']]) {
      const path = new Path2D(), rib = new Path2D();
      path.addPath(leaf, turned(angle));
      rib.addPath(new Path2D('M14 -4C40 -14 70 -16 98 -20'), turned(angle));
      pen.fillStyle = face;
      pen.fill(path);
      stroke(pen, path, GREEN.rim, 5);
      stroke(pen, rib, GREEN.rim, 5);
    }
    for (const [x, y] of berries) {
      const berry = new Path2D(), light = new Path2D();
      blob(berry, x, y, 14);
      blob(light, x + 4, y - 5, 4);
      pen.fillStyle = RED.face;
      pen.fill(berry);
      stroke(pen, berry, RED.rim, 4);
      pen.fillStyle = RED.shine;
      pen.fill(light);
    }
  });
}

// Bulbs on a wire that hangs in swags between points
function lights(pen, posts, sag) {
  const wire = new Path2D(), bulbs = [], paints = [YELLOW, RED, GREEN, BLUE, ORANGE];
  posts.slice(1).forEach(([x1, y1], i) => {
    const [x0, y0] = posts[i], count = Math.max(2, Math.round((x1 - x0) / 62));
    const at = t => [x0 + (x1 - x0) * t, y0 + (y1 - y0) * t + sag * 4 * t * (1 - t)];
    wire.moveTo(x0, y0);
    for (let k = 1; k <= 24; k++) wire.lineTo(...at(k / 24));
    for (let k = 0; k < count; k++) bulbs.push(at((k + 0.5) / count));
  });
  stroke(pen, wire, INK, 13);
  stroke(pen, wire, '#1f9a43', 6);
  bulbs.forEach(([x, y], i) => {
    const paint = paints[i % paints.length], bulb = new Path2D(`M${x - 8} ${y + 4}H${x + 8}C${x + 19} ${y + 22} ${x + 13} ${y + 40} ${x} ${y + 46}C${x - 13} ${y + 40} ${x - 19} ${y + 22} ${x - 8} ${y + 4}Z`);
    stroke(pen, bulb, INK, 14);
    pen.fillStyle = paint.face;
    pen.fill(bulb);
    const light = new Path2D(`M${x + 6} ${y + 18}C${x + 9} ${y + 24} ${x + 7} ${y + 30} ${x + 4} ${y + 34}`);
    stroke(pen, light, paint.shine, 5);
    pen.fillStyle = '#1f9a43';
    pen.fillRect(x - 8, y - 3, 16, 9);
  });
}

function paint(pen, groups) {
  groups.forEach((group, g) => {
    for (let layer = 0; layer <= LAYERS; layer++)
      for (const p of group) {
        pen.save();
        pen.translate(p.x, p.y);
        const sheet = p.sheets[layer];
        if (sheet) pen.drawImage(sheet, -sheet.width / p.scale / 2, -sheet.height / p.scale / 2, sheet.width / p.scale, sheet.height / p.scale);
        pen.rotate(p.turn);
        // Snow goes on last of all, but its ink goes under every letter of the line
        if (p.heaps && (layer < 2 || layer === LAYERS)) snow(pen, p.heaps, layer);
        pen.restore();
      }
    if (!g) lights(pen, [[74, 672], [330, 708], [640, 718], [950, 708], [1206, 672]], 16);
  });
  const [j] = groups[1];
  pen.save();
  pen.translate(j.x + 10, j.y - j.shape.height / 2 + 6);
  pen.rotate(-0.16);
  pen.scale(j.shape.size * HAT, j.shape.size * HAT);
  hat(pen);
  pen.restore();
  pen.save();
  pen.translate(1108, 640);
  pen.scale(0.8, 0.8);
  holly(pen);
  pen.restore();
}

// The logo, `width` wide with its top left at x, y
export function drawLogo(pen, x, y, width) {
  const groups = lay(), scale = width / ART.width;
  let seed = 0;
  for (const p of groups.flat()) {
    Object.assign(p, { scale, sheets: cut(p.shape, scale, p.turn) });
    if (!p.shape.bare) p.heaps = heaps(p.shape, seed++);
  }
  // Its hat is on the J
  groups[1][0].heaps = [];
  pen.save();
  pen.translate(x, y);
  pen.scale(scale, scale);
  pen.translate(LEFT, TOP);
  pen.translate(MIDDLE, ART.height / 2);
  pen.rotate(TILT);
  pen.translate(-MIDDLE, -ART.height / 2);
  pen.lineJoin = pen.lineCap = 'round';
  paint(pen, groups);
  pen.restore();
}

export function drawIcon(pen, size, full) {
  pen.save();
  pen.scale(size / 512, size / 512);
  pen.lineJoin = pen.lineCap = 'round';
  if (full) {
    const sky = pen.createLinearGradient(0, 0, 0, 512);
    sky.addColorStop(0, '#8fdcff');
    sky.addColorStop(1, '#2fb4ff');
    pen.fillStyle = sky;
    pen.fillRect(0, 0, 512, 512);
    pen.fillStyle = '#ffffff';
    pen.beginPath();
    pen.moveTo(0, 430);
    for (let x = 0; x < 512; x += 128) pen.bezierCurveTo(x + 42, 400, x + 86, 460, x + 128, 430);
    pen.lineTo(512, 512);
    pen.lineTo(0, 512);
    pen.fill();
  }
  const shape = letter('J', full ? 360 : 440, RED), y = full ? 300 : 308;
  const scale = size / 512, sheets = cut(shape, scale, -0.08), wide = sheets[0].width / scale, high = sheets[0].height / scale;
  for (const sheet of sheets) pen.drawImage(sheet, 256 - wide / 2, y - high / 2, wide, high);
  pen.translate(262, y - shape.height / 2 + 8);
  pen.rotate(-0.2);
  pen.scale(shape.size * HAT * 0.85, shape.size * HAT * 0.85);
  hat(pen);
  pen.restore();
}
