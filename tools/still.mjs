// Draws Dash for the loading page: web/art/dash.webp without the waving arm, and web/art/dash-arm.webp with only that
import { spawnSync } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';

const HEIGHT = 700;
const DRAWN = 1600;
// Where headX and headY are in Hud in src/hud.rs
const HEAD = 14;

const draw = `(async () => {
  const { memory } = await (await import('/pkg/waterslide.js')).default();
  const n = ${DRAWN};
  const pictures = [false, true].map(arm => ({ bytes: new Uint8ClampedArray(game.app.still(arm, n)), mark: [...new Float32Array(memory.buffer).slice(game.app.hud() / 4 + ${HEAD}, game.app.hud() / 4 + ${HEAD + 2})] }));
  let [left, top, right, bottom] = [n, n, 0, 0];
  for (const { bytes } of pictures) for (let i = 0; i < n * n; i++) {
    const a = bytes[i * 4 + 3];
    if (!a) continue;
    // The edges come mixed with black
    for (let c = 0; c < 3; c++) bytes[i * 4 + c] *= 255 / a;
    const x = i % n, y = Math.floor(i / n);
    [left, top, right, bottom] = [Math.min(left, x), Math.min(top, y), Math.max(right, x + 1), Math.max(bottom, y + 1)];
  }
  const [wide, tall] = [right - left, bottom - top];
  return pictures.map(({ bytes, mark }) => {
    const whole = new OffscreenCanvas(n, n);
    whole.getContext('2d').putImageData(new ImageData(bytes, n, n), 0, 0);
    const canvas = document.createElement('canvas');
    canvas.height = ${HEIGHT};
    canvas.width = Math.round(wide / tall * ${HEIGHT});
    const c = canvas.getContext('2d');
    c.imageSmoothingQuality = 'high';
    c.drawImage(whole, left, top, wide, tall, 0, 0, canvas.width, canvas.height);
    return { url: canvas.toDataURL('image/webp', 0.86), at: [(mark[0] * n - left) / wide, (mark[1] * n - top) / tall], size: [canvas.width, canvas.height] };
  });
})()`;

const { stdout } = spawnSync('node', ['tools/shot.mjs', 'wait:1', `eval:${draw}`], { encoding: 'utf8', maxBuffer: 1 << 26 });
const answer = stdout.split('\n').find(line => line.startsWith('[{'));
if (!answer) throw new Error('No picture came back:\n' + stdout.slice(0, 2000));
await mkdir('web/art', { recursive: true });
for (const [i, { url, at, size }] of JSON.parse(answer).entries()) {
  const file = ['web/art/dash.webp', 'web/art/dash-arm.webp'][i];
  const bytes = Buffer.from(url.split(',')[1], 'base64');
  await writeFile(file, bytes);
  console.log(`${file}  ${size.join('x')}  ${(bytes.length / 1024).toFixed(1)} KB  ${['head', 'shoulder'][i]} at ${at.map(x => x.toFixed(3)).join(', ')}`);
}
