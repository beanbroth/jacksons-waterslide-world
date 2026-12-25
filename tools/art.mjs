// Draws the logo, the icons and the social card: node tools/art.mjs
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';

const LOGO = readFileSync(new URL('./logo.js', import.meta.url), 'utf8');

async function draw(source) {
  // A blob has no address for the page's own modules to be found from
  const code = source.replaceAll("from '/", `from '${location.origin}/`);
  const { ART, drawIcon, drawLogo } = await import(URL.createObjectURL(new Blob([code], { type: 'text/javascript' })));
  const page = (width, height) => {
    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = height;
    return canvas.getContext('2d');
  };
  const shade = (pen, from, to, ...stops) => {
    const paint = pen.createLinearGradient(...from, ...to);
    stops.forEach((color, i) => paint.addColorStop(i / (stops.length - 1), color));
    return paint;
  };

  function icon(size, full) {
    const pen = page(size, size);
    drawIcon(pen, size, full);
    return pen.canvas.toDataURL();
  }

  function logo() {
    const pen = page(1080, Math.round(1080 * ART.height / ART.width));
    drawLogo(pen, 0, 0, 1080);
    return pen.canvas.toDataURL('image/webp', 0.7);
  }

  function card() {
    const pen = page(1200, 630);
    pen.fillStyle = shade(pen, [0, 0], [0, 430], '#3fa9f5', '#c9efff');
    pen.fillRect(0, 0, 1200, 630);

    pen.save();
    pen.translate(600, 330);
    pen.fillStyle = '#ffffff2e';
    for (let i = 0; i < 14; i++) {
      pen.rotate(Math.PI / 7);
      pen.beginPath();
      pen.moveTo(0, 0);
      pen.lineTo(-80, -900);
      pen.lineTo(80, -900);
      pen.fill();
    }
    pen.restore();

    pen.fillStyle = '#ffffff';
    for (const [x, y, size] of [[95, 120, 1], [1090, 95, 1.15], [1130, 330, 0.7], [60, 330, 0.65]]) {
      pen.beginPath();
      for (const [dx, dy, r] of [[-52, 8, 26], [-18, -10, 38], [26, -4, 32], [58, 10, 22]]) {
        pen.moveTo(x + (dx + r) * size, y + dy * size);
        pen.arc(x + dx * size, y + dy * size, r * size, 0, Math.PI * 2);
      }
      pen.fill();
    }

    pen.fillStyle = shade(pen, [0, 430], [0, 630], '#2fb4ff', '#1273c9');
    pen.fillRect(0, 430, 1200, 200);

    // The slide, from far on the left round to the front: wall, bed, then the wall nearest the eye
    const wall = (points, paint) => {
      pen.beginPath();
      points.forEach((p, i) => (i ? pen.bezierCurveTo(...p) : pen.moveTo(...p)));
      pen.closePath();
      pen.fillStyle = paint;
      pen.fill();
    };
    wall([[-10, 400], [260, 380, 420, 470, 640, 480], [860, 490, 1010, 420, 1210, 450], [1210, 510, 1210, 580, 1210, 640], [800, 640, 400, 640, -10, 640]], '#b51a2b');
    wall([[-10, 420], [260, 400, 420, 492, 640, 502], [860, 512, 1010, 442, 1210, 472], [1210, 520, 1210, 580, 1210, 640], [800, 640, 400, 640, -10, 640]], shade(pen, [0, 420], [0, 630], '#ff6a60', '#ff4d47', '#d42530'));
    pen.fillStyle = '#ffffff66';
    for (const [x, y, r, turn] of [[90, 478, 13, 0.1], [240, 520, 17, 0.2], [110, 572, 24, 0.1], [400, 566, 22, 0.25], [560, 540, 15, 0.1], [700, 588, 24, -0.05], [850, 540, 16, -0.1], [960, 588, 24, -0.2], [1080, 520, 17, -0.15], [1150, 590, 24, -0.1]]) {
      pen.beginPath();
      pen.ellipse(x, y, r * 1.7, r * 0.7, turn, 0, Math.PI * 2);
      pen.fill();
    }

    const width = 860;
    drawLogo(pen, 600 - width / 2, 50, width);
    return pen.canvas.toDataURL();
  }

  return {
    'logo.webp': logo(), 'icon-32.png': icon(32, false), 'icon-180.png': icon(180, true), 'icon-192.png': icon(192, false),
    'icon-512.png': icon(512, true), 'social-card.png': card(),
  };
}

const { stdout } = spawnSync(process.execPath, ['tools/shot.mjs', 'wait:1', `eval:(${draw})(${JSON.stringify(LOGO)})`], { encoding: 'utf8', maxBuffer: 64e6 });
const line = stdout.split('\n').find(text => text.startsWith('{"logo'));
if (!line) throw new Error('The page drew nothing\n' + stdout);
for (const [name, data] of Object.entries(JSON.parse(line))) {
  const bytes = Buffer.from(data.split(',')[1], 'base64');
  writeFileSync(`web/art/${name}`, bytes);
  console.log(`web/art/${name} ${Math.round(bytes.length / 1024)} KB`);
}
