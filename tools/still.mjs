// Draws Dash for the loading page in layers and records how they move over one wave, into web/art/dash.webp and
// web/css/dash.css: node tools/still.mjs
import { spawnSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';

// Mirrors LAYERS in src/still.rs. The last one is the shut eyes
const LAYERS = 10;
const SECONDS = 4 / 3;
const DRAWN = 1600;
const SIDE = 900;
const GAP = 4;
const SHEET = 760;

const draw = `(async () => {
  const n = ${DRAWN}, k = ${SIDE} / n, layers = [];
  for (let layer = 0; layer < ${LAYERS}; layer++) {
    const bytes = new Uint8ClampedArray(game.app.still(layer, n));
    let [left, top, right, bottom] = [n, n, 0, 0];
    for (let i = 0; i < n * n; i++) {
      const a = bytes[i * 4 + 3];
      if (!a) continue;
      // The edges come mixed with black
      for (let c = 0; c < 3; c++) bytes[i * 4 + c] *= 255 / a;
      const x = i % n, y = Math.floor(i / n);
      [left, top, right, bottom] = [Math.min(left, x), Math.min(top, y), Math.max(right, x + 1), Math.max(bottom, y + 1)];
    }
    const whole = new OffscreenCanvas(n, n);
    whole.getContext('2d').putImageData(new ImageData(bytes, n, n), 0, 0);
    layers.push({ whole, left, top, wide: right - left, tall: bottom - top });
  }
  let x = 0, y = 0, row = 0;
  for (const l of [...layers].sort((a, b) => b.tall - a.tall)) {
    Object.assign(l, { w: Math.ceil(l.wide * k), h: Math.ceil(l.tall * k) });
    if (x + l.w > ${SHEET}) [x, y, row] = [0, y + row + ${GAP}, 0];
    Object.assign(l, { x, y });
    x += l.w + ${GAP};
    row = Math.max(row, l.h);
  }
  const sheet = Object.assign(document.createElement('canvas'), { width: ${SHEET}, height: y + row }), pen = sheet.getContext('2d');
  pen.imageSmoothingQuality = 'high';
  for (const l of layers) pen.drawImage(l.whole, l.left, l.top, l.wide, l.tall, l.x, l.y, l.w, l.h);
  return {
    url: sheet.toDataURL('image/webp', 0.84), width: sheet.width, height: sheet.height, moves: [...game.app.moves()],
    layers: layers.map(({ left, top, wide, tall, x, y, w, h }) => ({ left: left / n, top: top / n, wide: wide / n, tall: tall / n, x, y, w, h })),
  };
})()`;

const { stdout } = spawnSync(process.execPath, ['tools/shot.mjs', 'wait:1', `eval:${draw}`], { encoding: 'utf8', maxBuffer: 1 << 27 });
const answer = stdout.split('\n').find(line => line.startsWith('{"url'));
if (!answer) throw new Error('No picture came back:\n' + stdout.slice(0, 2000));
const { url, width, height, moves, layers } = JSON.parse(answer);

const short = (number, places) => String(Number(number.toFixed(places)));
const share = number => short(number * 100, 2) + '%';
const frames = moves.length / 6 / LAYERS;
const rules = ['/* Made by tools/still.mjs */', `.dash > i { position: absolute; transform-origin: 0 0; background: url('../art/dash.webp'); }`];
layers.forEach(({ left, top, wide, tall, x, y, w, h }, layer) => {
  const spot = `left: ${share(left)}; top: ${share(top)}; width: ${share(wide)}; height: ${share(tall)}`;
  const slice = `background-size: ${share(width / w)} ${share(height / h)}; background-position: ${share(x / (width - w))} ${share(y / (height - h))}`;
  const blink = layer === LAYERS - 1 ? ', blink 3.4s 1.5s step-end infinite' : '';
  rules.push(`.dash > :nth-child(${layer + 1}) { ${spot}; ${slice}; animation: dash-${layer} ${short(SECONDS, 4)}s linear infinite${blink}; }`);
  const steps = [];
  for (let i = 0; i <= frames; i++) {
    const [a, b, c, d, e, f] = moves.slice((i % frames * LAYERS + layer) * 6);
    const across = (a * left + c * top + e - left) / wide, down = (b * left + d * top + f - top) / tall;
    steps.push(`${share(i / frames)} { transform: translate(${share(across)}, ${share(down)}) matrix(${[a, b, c, d].map(v => short(v, 3)).join(', ')}, 0, 0); }`);
  }
  rules.push(`@keyframes dash-${layer} { ${steps.join(' ')} }`);
});
rules.push('@keyframes blink { 0% { opacity: 1; } 4% { opacity: 0; } }', `.dash > :nth-child(${LAYERS}) { opacity: 0; }`, '@media (prefers-reduced-motion: reduce) { .dash > i { animation: none !important; } }');
const picture = Buffer.from(url.split(',')[1], 'base64');
writeFileSync('web/art/dash.webp', picture);
writeFileSync('web/css/dash.css', rules.join('\n') + '\n');
console.log(`web/art/dash.webp  ${width}x${height}  ${(picture.length / 1024).toFixed(1)} KB, web/css/dash.css ${(rules.join('\n').length / 1024).toFixed(1)} KB, ${frames} frames`);
