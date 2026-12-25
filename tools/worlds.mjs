// Takes the level picker's pictures of the worlds from the game itself: node tools/worlds.mjs
import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';

// Each world's first level, and how many seconds down it looks its best
const SHOTS = [['new-york', 1, 14], ['christmas', 2, 14], ['coney', 3, 14], ['broadway', 4, 14], ['park', 5, 14]];
const WIDTH = 288, HEIGHT = 180;

async function draw(shots, width, height) {
  const view = document.getElementById('view'), pictures = {};
  for (const [name, level, seconds] of shots) {
    game.race(level);
    game.app.autopilot(true);
    game.skip(seconds);
    const small = Object.assign(document.createElement('canvas'), { width, height }), pen = small.getContext('2d');
    pen.imageSmoothingQuality = 'high';
    // In the same task as the frame, before the browser clears what was drawn
    pen.drawImage(view, 0, 0, width, height);
    pictures[name] = small.toDataURL('image/webp', 0.7);
  }
  return pictures;
}

const { stdout } = spawnSync(process.execPath, ['tools/shot.mjs', '--size=1152x720', 'wait:1', `eval:(${draw})(${JSON.stringify(SHOTS)}, ${WIDTH}, ${HEIGHT})`], { encoding: 'utf8', maxBuffer: 64e6 });
const line = stdout.split('\n').find(text => text.startsWith('{'));
if (!line) throw new Error('The page drew nothing\n' + stdout);
mkdirSync('web/art/worlds', { recursive: true });
for (const [name, data] of Object.entries(JSON.parse(line))) {
  const bytes = Buffer.from(data.split(',')[1], 'base64');
  writeFileSync(`web/art/worlds/${name}.webp`, bytes);
  console.log(`web/art/worlds/${name}.webp ${(bytes.length / 1024).toFixed(1)} KB`);
}
