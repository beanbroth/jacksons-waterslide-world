import { EVENT, on } from './events.js';
import { BLUE, ORANGE, PINK, RED, YELLOW } from './sticker.js';
import { shout } from './words.js';

const SIZE = 38;
const LAND_SIZE = 64;
const SOFT = 0.2;
const REST = 260;
const LAND = 'SPLAT!';

// Mirrors BumpKind in src/course/hole.rs
const WORDS = [
  [['BONK!', 'OOF!', 'OUCH!'], RED],
  [['THWACK!', 'OOF!'], ORANGE],
  [['BOING!'], BLUE],
  [['SPROING!'], PINK],
  [['BOP!'], ORANGE],
  [['CLONK!'], YELLOW],
  [['OUCH!'], RED],
  [['CLANG!'], YELLOW],
];

const pick = list => list[Math.floor(Math.random() * list.length)];

export const bonkWords = [...WORDS.flatMap(([list, paint]) => list.map(text => [text, SIZE, paint])), [LAND, LAND_SIZE, YELLOW]];

// Comic book words where the player hits something down the hole
export function bonks(layer, open) {
  let last = 0;
  on(EVENT.Ouch, ({ a, b, c, x, y }) => {
    const now = performance.now();
    if (!open() || c || a < SOFT || now - last < REST) return;
    last = now;
    const [list, paint] = WORDS[b] ?? WORDS[0];
    shout(layer, pick(list), { at: [x + (x < 0.5 ? -0.14 : 0.14), y - 0.08], size: SIZE, paint, hold: 0.4, rise: 40 });
  });
  on(EVENT.Thud, ({ c }) => {
    if (open() && !c) shout(layer, LAND, { at: [0.5, 0.3], size: LAND_SIZE, paint: YELLOW });
  });
}
