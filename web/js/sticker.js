// Letters as stickers: a face with a lit corner and a dark side, on a white backing, on ink with a drop below.
// Every length is a share of the letter's size, so a small word is a big one shrunk
export const FONT = '"Lilita One"';
export const INK = '#2e2737';
export const RED = { face: '#ff4d47', rim: '#d42530', side: '#5a1520', shine: '#ffa59e' };
export const ORANGE = { face: '#ff7539', rim: '#c23a28', side: '#512229', shine: '#ffb48a' };
export const YELLOW = { face: '#ffd23f', rim: '#e0901c', side: '#5b3413', shine: '#fff1b0' };
export const BLUE = { face: '#2fb4ff', rim: '#1273c9', side: '#123058', shine: '#b5e6ff' };
export const GREEN = { face: '#4fd35c', rim: '#1f9a43', side: '#12402a', shine: '#c0f5b4' };
export const PINK = { face: '#ff6fb5', rim: '#d23585', side: '#5c1a40', shine: '#ffc4e1' };

// How far the letters of a word step up and down and lean, and the room that takes
const TRACK = 0.02;
const WAVE = 0.045;
const TILT = 0.05;
const TALL = 0.86;

const CAP = 0.704;
const SIDE = [-0.034, 0.026];
const RIM = 0.018;
const BACKING = 0.06;
const EDGE = 0.036;
const DROP = 0.052;
const SHINE_IN = 0.05;
const SHINE = 0.022;
// Real pixels between the copies that make a side
const STEP = 1.5;
export const LAYERS = 3;

// Where the light catches: centre from the middle of the letter as shares of its width and height, then a radius as
// one of its size
const LIT = { J: [[0.42, -0.5, 0.2]], A: [[0.28, -0.5, 0.2]], L: [[-0.05, -0.5, 0.2], [0.45, 0.2, 0.16]], '!': [[0.4, -0.5, 0.2]], '1': [[0.35, -0.5, 0.2]] };
const LIT_CORNER = [[0.44, -0.44, 0.24]];

function pencil(width, height) {
  // A worker has no document. A canvas read from often is kept off the GPU, where so many small ones are slow
  const canvas = globalThis.document ? Object.assign(document.createElement('canvas'), { width, height }) : new OffscreenCanvas(width, height);
  return canvas.getContext('2d', { willReadFrequently: true });
}

const ruler = pencil(1, 1);

export function advance(text, size) {
  ruler.font = `${size}px ${FONT}`;
  return ruler.measureText(text).width;
}

// A thing to cut out: `fill` and `line` draw it round its middle, for a letter the middle of its capital height
export function letter(text, size, paint) {
  const width = advance(text, size), top = size * CAP / 2;
  const write = (pen, method) => {
    pen.font = `${size}px ${FONT}`;
    pen.textAlign = 'center';
    pen[method](text, 0, top);
  };
  return {
    size, paint, width, height: size * CAP, lit: (LIT[text] ?? LIT_CORNER).map(([x, y, r]) => [x * width, y * size * CAP, r * size]),
    fill: pen => write(pen, 'fillText'),
    line: pen => write(pen, 'strokeText'),
  };
}

const blank = ({ width, height }) => pencil(width, height);

// Units from the middle of the canvas, leaning with the shape
function aim(pen, scale, turn) {
  pen.translate(pen.canvas.width / 2, pen.canvas.height / 2);
  pen.rotate(turn);
  pen.scale(scale, scale);
  pen.lineJoin = pen.lineCap = 'round';
}

function sheet(shape, scale, turn) {
  const room = shape.size * (BACKING + EDGE + DROP + 0.05) * 2, { width, height } = shape;
  const pen = pencil(
    Math.ceil((width * Math.cos(turn) + height * Math.abs(Math.sin(turn)) + room) * scale / 2) * 2,
    Math.ceil((height * Math.cos(turn) + width * Math.abs(Math.sin(turn)) + room) * scale / 2) * 2);
  aim(pen, scale, turn);
  return { canvas: pen.canvas, pen };
}

// The shape in one colour, `grow` fatter all round
function fat(shape, scale, turn, grow, color) {
  const on = sheet(shape, scale, turn), { pen } = on;
  pen.fillStyle = pen.strokeStyle = color;
  pen.lineWidth = grow * 2;
  shape.line(pen);
  shape.fill(pen);
  pen.resetTransform();
  return on;
}

// Three canvases of one size, to draw one over the other: ink, backing, face. `scale` is real pixels per unit.
// Lines are slow and copies are quick, so each line is drawn once and then copied about
export function cut(shape, scale, turn = 0) {
  const { size, paint } = shape, unit = size * scale;
  const [sideX, sideY] = SIDE.map(share => share * unit), drop = DROP * unit;

  const white = fat(shape, scale, turn, BACKING * size, '#fff'), dark = fat(shape, scale, turn, (BACKING + EDGE) * size, INK);
  const backing = blank(white.canvas), ink = blank(white.canvas);
  // Lines this thick hide the gaps between a few copies
  for (const t of [0, 0.5, 1]) {
    backing.drawImage(white.canvas, sideX * t, sideY * t);
    ink.drawImage(dark.canvas, sideX * t, sideY * t + drop * t);
  }
  ink.drawImage(dark.canvas, 0, drop);

  const face = blank(white.canvas);
  if (shape.draw) {
    aim(face, scale, turn);
    shape.draw(face);
    return [ink.canvas, backing.canvas, face.canvas];
  }
  const rim = fat(shape, scale, turn, RIM * size, paint.side), steps = Math.max(2, Math.ceil(Math.hypot(sideX, sideY) / STEP));
  for (let i = steps; i > 0; i--) face.drawImage(rim.canvas, sideX * i / steps, sideY * i / steps);
  rim.pen.globalCompositeOperation = 'source-in';
  rim.pen.fillStyle = paint.rim;
  rim.pen.fillRect(0, 0, rim.canvas.width, rim.canvas.height);
  face.drawImage(rim.canvas, 0, 0);
  aim(face, scale, turn);
  face.fillStyle = paint.face;
  shape.fill(face);
  face.resetTransform();
  face.drawImage(shine(shape, scale, turn), 0, 0);
  return [ink.canvas, backing.canvas, face.canvas];
}

// A line of light just inside the edges that face up and to the right, where the shape is lit
function shine(shape, scale, turn) {
  const { canvas, pen } = sheet(shape, scale, turn), shift = SHINE * shape.size * scale;
  pen.fillStyle = shape.paint.shine;
  pen.lineWidth = SHINE_IN * shape.size * 2;
  shape.fill(pen);
  pen.globalCompositeOperation = 'destination-out';
  shape.line(pen);
  const lit = blank(canvas);
  aim(lit, scale, turn);
  lit.beginPath();
  for (const [x, y, r] of shape.lit) {
    lit.moveTo(x, y);
    lit.arc(x, y, r, 0, Math.PI * 2);
  }
  lit.fill();
  lit.resetTransform();
  lit.globalCompositeOperation = 'source-in';
  lit.drawImage(canvas, 0, 0);
  lit.globalCompositeOperation = 'destination-out';
  lit.drawImage(canvas, -shift, shift);
  return lit.canvas;
}

// A word as one flat canvas, its letters a little out of line
export function flat(text, size, paint, scale) {
  let x = 0;
  const letters = [...text].map((glyph, i) => {
    const across = advance(glyph, size), side = i % 2 ? 1 : -1;
    const spot = { shape: letter(glyph, size, paint), x: x + across / 2, y: text.length > 1 ? side * WAVE * size : 0, turn: side * TILT };
    x += across + TRACK * size;
    return spot;
  });
  for (const spot of letters) spot.x -= x / 2;
  const each = method => pen => {
    for (const { shape, x, y, turn } of letters) {
      pen.save();
      pen.translate(x, y);
      pen.rotate(turn);
      shape[method](pen);
      pen.restore();
    }
  };
  const lit = letters.flatMap(({ shape, x, y }) => shape.lit.map(([dx, dy, r]) => [x + dx, y + dy, r]));
  const [ink, ...over] = cut({ size, paint, width: x, height: size * TALL, lit, fill: each('fill'), line: each('line') }, scale);
  for (const layer of over) ink.getContext('2d').drawImage(layer, 0, 0);
  return ink;
}
