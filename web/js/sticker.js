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

const CAP = 0.704;
const SIDE = [-0.034, 0.026];
const RIM = 0.018;
const BACKING = 0.06;
const EDGE = 0.036;
const DROP = 0.052;
const SHINE_IN = 0.05;
const SHINE = 0.022;
const STEPS = 6;
export const LAYERS = 3;

// Where the light catches: centre from the middle of the letter as shares of its width and height, then a radius
const LIT = { J: [[0.42, -0.5, 0.2]], A: [[0.28, -0.5, 0.2]], L: [[-0.05, -0.5, 0.2], [0.45, 0.2, 0.16]], '!': [[0.4, -0.5, 0.2]], '1': [[0.35, -0.5, 0.2]] };
const LIT_CORNER = [[0.44, -0.44, 0.24]];

const ruler = document.createElement('canvas').getContext('2d');

export function advance(text, size) {
  ruler.font = `${size}px ${FONT}`;
  return ruler.measureText(text).width;
}

// A thing to cut out: `fill` and `line` draw it round its middle, for a letter the middle of its capital height
export function letter(text, size) {
  const width = advance(text, size), top = size * CAP / 2;
  const write = (pen, method) => {
    pen.font = `${size}px ${FONT}`;
    pen.textAlign = 'center';
    pen[method](text, 0, top);
  };
  return {
    size, width, height: size * CAP, lit: LIT[text] ?? LIT_CORNER,
    fill: pen => write(pen, 'fillText'),
    line: pen => write(pen, 'strokeText'),
  };
}

function sheet(shape, scale, turn) {
  const canvas = document.createElement('canvas');
  const reach = Math.hypot(shape.width, shape.height) / 2 + shape.size * (BACKING + EDGE + DROP + 0.05);
  canvas.width = canvas.height = Math.ceil(reach * scale) * 2;
  const pen = canvas.getContext('2d');
  pen.lineJoin = pen.lineCap = 'round';
  pen.translate(canvas.width / 2, canvas.height / 2);
  pen.scale(scale, scale);
  // The drop and the side fall the same way however the letter leans
  const at = (x, y, draw) => {
    pen.save();
    pen.translate(x, y);
    pen.rotate(turn);
    draw();
    pen.restore();
  };
  return { canvas, pen, at };
}

function solid(shape, on, x, y, grow, color) {
  on.pen.fillStyle = on.pen.strokeStyle = color;
  on.pen.lineWidth = grow * 2;
  on.at(x, y, () => {
    shape.line(on.pen);
    shape.fill(on.pen);
  });
}

// The shape less `by` all round
function shrunk(shape, scale, turn, by, color) {
  const on = sheet(shape, scale, turn);
  on.pen.fillStyle = color;
  on.pen.lineWidth = by * 2;
  on.at(0, 0, () => {
    shape.fill(on.pen);
    on.pen.globalCompositeOperation = 'destination-out';
    shape.line(on.pen);
  });
  return on;
}

function stamp(on, canvas, x = 0, y = 0) {
  on.pen.save();
  on.pen.resetTransform();
  on.pen.drawImage(canvas, x, y);
  on.pen.restore();
}

// Three canvases of one size, to draw one over the other: ink, backing, face. `scale` is real pixels per unit
export function cut(shape, scale, turn = 0) {
  const { size, paint } = shape;
  const ink = sheet(shape, scale, turn), backing = sheet(shape, scale, turn), face = sheet(shape, scale, turn);
  for (let i = 0; i <= STEPS; i++) {
    const t = i / STEPS, x = SIDE[0] * size * t, y = SIDE[1] * size * t;
    solid(shape, backing, x, y, BACKING * size, '#fff');
    solid(shape, ink, x, y + DROP * size * t, (BACKING + EDGE) * size, INK);
    solid(shape, ink, 0, DROP * size * t, (BACKING + EDGE) * size, INK);
  }
  if (shape.draw) face.at(0, 0, () => shape.draw(face.pen));
  else {
    for (let i = STEPS * 2; i > 0; i--)
      solid(shape, face, SIDE[0] * size * i / STEPS / 2, SIDE[1] * size * i / STEPS / 2, RIM * size, paint.side);
    solid(shape, face, 0, 0, RIM * size, paint.rim);
    stamp(face, shrunk(shape, scale, turn, 0.004 * size, paint.face).canvas);
    const shine = shrunk(shape, scale, turn, SHINE_IN * size, paint.shine);
    shine.pen.globalCompositeOperation = 'destination-out';
    stamp(shine, shrunk(shape, scale, turn, SHINE_IN * size, '#000').canvas, -SHINE * size * scale, SHINE * size * scale);
    shine.pen.globalCompositeOperation = 'destination-in';
    shine.at(0, 0, () => {
      shine.pen.beginPath();
      for (const [x, y, r] of shape.lit) {
        shine.pen.moveTo(x * shape.width, y * shape.height);
        shine.pen.arc(x * shape.width, y * shape.height, r * size, 0, Math.PI * 2);
      }
      shine.pen.fill();
    });
    stamp(face, shine.canvas);
  }
  return [ink.canvas, backing.canvas, face.canvas];
}
