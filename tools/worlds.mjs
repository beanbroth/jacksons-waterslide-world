// Takes the level picker's pictures of the worlds, and the blurred ones behind the loading screen, from the game itself:
// node tools/worlds.mjs
import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';

// Each world's first level, and how many seconds down it looks its best
const WORLDS = [['new-york', 1, 21.5], ['christmas', 2, 20], ['coney', 3, 24], ['broadway', 4, 16], ['park', 5, 16]];
// The stage on a wide screen and a tall one, so small that little more is needed to blur them
const STAGES = [['stage-wide', 98, 55], ['stage-tall', 55, 110]];
const SHRUNK = 13;
const PART = 0.5;

function take(name, width, height, shrink, scene, blur) {
  const view = document.getElementById('view');
  Object.assign(view, { width: width * shrink, height: height * shrink });
  game.app.resize(view.width, view.height);
  scene();
  const small = Object.assign(document.createElement('canvas'), { width, height }), pen = small.getContext('2d');
  pen.imageSmoothingQuality = 'high';
  pen.filter = blur;
  // In the same task as the frame, before the browser clears what was drawn
  pen.drawImage(view, 0, 0, width, height);
  return { name, data: small.toDataURL('image/webp', 0.7) };
}

const step = (...args) => `eval:(${take})(${args.join()})`;
const steps = [
  ...WORLDS.flatMap(([name, level, seconds]) => [
    `race:${level}`,
    'eval:game.app.autopilot(true)',
    // In parts, as shot.mjs gives a step 30 seconds
    ...Array(seconds / PART).fill(`skip:${PART}`),
    step(`'worlds/${name}'`, 288, 180, 4, '() => game.skip(0.1)', "'none'"),
  ]),
  ...STAGES.map(([name, width, height]) => step(`'${name}'`, width, height, SHRUNK, '() => { game.app.intro(); game.skip(0.1); game.app.backdrop(); }', "'blur(1.5px)'")),
];
const { stdout } = spawnSync(process.execPath, ['tools/shot.mjs', 'wait:1', ...steps], { encoding: 'utf8', maxBuffer: 64e6 });
const pictures = stdout.split('\n').filter(line => line.startsWith('{"name"')).map(line => JSON.parse(line));
if (pictures.length < WORLDS.length + STAGES.length) throw new Error('The page did not draw them all\n' + stdout.slice(-2000));
mkdirSync('web/art/worlds', { recursive: true });
for (const { name, data } of pictures) {
  const bytes = Buffer.from(data.split(',')[1], 'base64');
  writeFileSync(`web/art/${name}.webp`, bytes);
  console.log(`web/art/${name}.webp ${(bytes.length / 1024).toFixed(1)} KB`);
}
