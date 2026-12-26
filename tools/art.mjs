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
    pen.fillStyle = shade(pen, [0, 0], [0, 630], '#2f8fe8', '#8fd6ff');
    pen.fillRect(0, 0, 1200, 630);
    const width = 880;
    drawLogo(pen, 600 - width / 2, (630 - width * ART.height / ART.width) / 2, width);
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
