import { BLUE, FONT, INK, RED, YELLOW } from '/js/sticker.js';

// Lengths are in the art's own units
export const ART = { width: 1000, height: 632 };
const MIDDLE = 500;
const EDGE = 17;
const DROP = 15;
const WIDE = 930;
const TRACK = 4;
const CAP = 0.704;
// How far inside its first and last letters a line's ink is solid
const INSET = 58;

// Each line is as wide as the whole logo, or else as big as `size`. `foot` is where its letters stand
const LINES = [
  { text: "JACKSON'S", foot: 262, paint: YELLOW.face },
  { text: 'WATERSLIDE', foot: 426, paint: '#ffffff' },
  { text: 'WORLD', foot: 594, size: 212, paint: '#ffffff' },
];

// The hat's size as a share of the letter under it
const HAT = 0.0028;

function lines(pen) {
  return LINES.map(line => {
    pen.font = `100px ${FONT}`;
    pen.letterSpacing = '0px';
    const room = TRACK * (line.text.length - 1), size = line.size ?? (WIDE - room) / pen.measureText(line.text).width * 100;
    pen.font = `${size}px ${FONT}`;
    return { ...line, size, wide: pen.measureText(line.text).width + room };
  });
}

// Closes the gaps between letters, inside them and between lines, so that the ink is one shape
function fill(pen, all) {
  all.forEach(({ size, foot, wide }, i) => {
    const next = all[i + 1], top = foot - size * CAP;
    pen.fillRect(MIDDLE - wide / 2 + INSET, top, wide - 2 * INSET, foot + DROP - top);
    if (!next) return;
    const both = Math.min(wide, next.wide) - 2 * INSET;
    pen.fillRect(MIDDLE - both / 2, foot, both, next.foot - next.size * CAP - foot);
  });
}

function write(pen, { text, size, foot }, method, down = 0) {
  pen.font = `${size}px ${FONT}`;
  pen.letterSpacing = `${TRACK}px`;
  pen.textAlign = 'left';
  // The last letter's own spacing hangs off the end
  pen[method](text, MIDDLE - (pen.measureText(text).width - TRACK) / 2, foot + down);
}

const blob = (path, x, y, r) => {
  path.moveTo(x + r, y);
  path.arc(x, y, r, 0, Math.PI * 2);
};

// A Santa hat whose brim's middle is at 0, 0 and is about 200 wide, its tip flopping to the left
function hat(pen) {
  const cone = new Path2D('M-84 -8C-78 -70 -40 -132 30 -150C66 -176 124 -158 142 -92C118 -112 84 -112 78 -88C76 -62 82 -36 86 -8Z');
  const brim = new Path2D(), ball = new Path2D(), all = new Path2D();
  brim.roundRect(-108, -22, 214, 48, 24);
  blob(ball, 144, -78, 30);
  for (const path of [cone, brim, ball]) all.addPath(path);
  pen.strokeStyle = INK;
  pen.lineWidth = EDGE * 2;
  pen.stroke(all);
  pen.fillStyle = RED.face;
  pen.fill(cone);
  pen.fillStyle = '#fff';
  pen.fill(brim);
  pen.fill(ball);
}

// The logo, `width` wide with its top left at x, y
export function drawLogo(pen, x, y, width) {
  pen.save();
  pen.translate(x, y);
  pen.scale(width / ART.width, width / ART.width);
  pen.lineJoin = pen.lineCap = 'round';
  const all = lines(pen);
  pen.strokeStyle = pen.fillStyle = INK;
  pen.lineWidth = EDGE * 2;
  for (const down of [DROP, 0]) for (const line of all) write(pen, line, 'strokeText', down);
  fill(pen, all);
  for (const line of all) {
    pen.fillStyle = line.paint;
    write(pen, line, 'fillText');
  }
  const [{ size, foot }] = all;
  pen.translate(MIDDLE - WIDE / 2 + size * 0.24, foot - size * CAP - 4);
  pen.rotate(-0.14);
  pen.scale(size * HAT, size * HAT);
  hat(pen);
  pen.restore();
}

export function drawIcon(pen, size, full) {
  pen.save();
  pen.scale(size / 512, size / 512);
  pen.lineJoin = pen.lineCap = 'round';
  if (full) {
    pen.fillStyle = BLUE.face;
    pen.fillRect(0, 0, 512, 512);
  }
  const tall = full ? 340 : 400, foot = full ? 416 : 462;
  pen.font = `${tall}px ${FONT}`;
  pen.textAlign = 'center';
  pen.strokeStyle = INK;
  pen.lineWidth = 54;
  for (const down of [22, 0]) pen.strokeText('J', 244, foot + down);
  pen.fillStyle = YELLOW.face;
  pen.fillText('J', 244, foot);
  pen.translate(252, foot - tall * CAP + 2);
  pen.rotate(-0.16);
  pen.scale(tall * 0.0026, tall * 0.0026);
  hat(pen);
  pen.restore();
}
