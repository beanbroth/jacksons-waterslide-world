import { EVENT, on } from './events.js';
import { BLUE, GREEN, ORANGE, PINK, RED, YELLOW } from './sticker.js';
import { shout } from './words.js';

const GAP = 0.45;
const AGAIN = 1.6;
const SIZE = 44;
const COMBOS = { 10: 'SUPER!', 20: 'AMAZING!', 35: 'STAR POWER!', 50: 'UNREAL!' };

// Mirrors PropKind in src/course/mod.rs
const SMASHED = [['CRASH!', 'SMASH!'], ['BOING!', 'BOUNCE!'], ['QUACK!', 'QUACK!'], ['SPLOOSH!', 'POP!'], ['STRIKE!', 'STRIKE!'], ['KABOOM!', 'SMASH!'], ['POP!', 'POP!'], ['SURPRISE!', 'YAY!']];
// Mirrors Flavor in src/course/mod.rs
const PATHS = [null, ['STARS!', YELLOW], ['TURBO!', ORANGE], ['BIG JUMP!', BLUE], ['SMASH TIME!', RED]];

const BONK = ['BONK!', 'OOPS!', 'BUMP!', 'WHOOPS!'];
const DODGE = ['CLOSE ONE!', 'NICE!', 'SLICK!', 'WOW!'];
const BOOST = ['ZOOM!', 'WHOOSH!', 'TURBO!'];
const FLY = ['WHEEE!', 'WOOHOO!', 'YIPPEE!'];
const LAND = ['SPLAT!', 'WHUMP!'];

const pick = list => list[Math.floor(Math.random() * list.length)];

// The words that pop up where things happen. One kind waits its turn, and so do they all
export function calls(air, open) {
  let clock = 0, next = 0;
  const after = {};

  function call(kind, text, { x, y }, paint, size = SIZE, wait = AGAIN) {
    if (!open() || clock < next || clock < (after[kind] ?? 0)) return;
    next = clock + GAP;
    after[kind] = clock + wait;
    shout(air, text, { x, y: y - 0.1, size, paint });
  }

  on(EVENT.Bump, at => call('bump', pick(BONK), at, RED));
  on(EVENT.Dodge, at => call('dodge', at.a > 2 ? `${at.a} IN A ROW!` : pick(DODGE), at, GREEN, 38));
  on(EVENT.Boost, at => call('boost', pick(BOOST), at, ORANGE));
  on(EVENT.Fly, at => call('fly', pick(FLY), at, BLUE, 52, 2));
  on(EVENT.Land, at => { if (at.a > 0.6) call('land', pick(LAND), at, PINK, 40, 3); });
  on(EVENT.Smash, at => call('smash', pick(SMASHED[at.a] ?? SMASHED[0]), at, YELLOW, 48));
  on(EVENT.Path, ({ a }) => { if (PATHS[a]) call('path', PATHS[a][0], { x: 0.5, y: 0.42 }, PATHS[a][1], 52, 0); });
  on(EVENT.Place, ({ a }) => { if (a === 1 && clock > 4) call('first', 'FIRST PLACE!', { x: 0.5, y: 0.4 }, YELLOW, 48, 8); });

  const all = (list, paint, size = SIZE) => list.map(text => [text, size, paint]);
  return {
    words: [
      ...all(FLY, BLUE, 52), ...all(BOOST, ORANGE), ...all(BONK, RED), ...all(DODGE, GREEN, 38), ...all([...new Set(SMASHED.flat())], YELLOW, 48),
      ...all(LAND, PINK, 40), ...PATHS.filter(Boolean).map(([text, paint]) => [text, 52, paint]), ['FIRST PLACE!', 48, YELLOW], ['SPLASH!', 84, BLUE],
      ...all(Object.values(COMBOS), PINK, 52),
    ],
    combo(stars) {
      if (COMBOS[stars]) call('combo', COMBOS[stars], { x: 0.5, y: 0.36 }, PINK, 52, 0);
    },
    step(dt) { clock += dt; },
    reset() {
      clock = next = 0;
      for (const kind of Object.keys(after)) delete after[kind];
    },
  };
}
