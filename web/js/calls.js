import { EVENT, on } from './events.js';
import { BLUE, GREEN, ORANGE, PINK, RED, YELLOW } from './sticker.js';
import { shout } from './words.js';

const SIZE = 24;
const HOLD = 0.8;
const GAP = 2.5;
const COMBOS = { 10: 'SUPER!', 20: 'AMAZING!', 35: 'STAR POWER!', 50: 'UNREAL!' };

// Mirrors PropKind in src/course/mod.rs
const SMASHED = [
  'CRASH!', 'BOUNCE!', 'QUACK!', 'BOING!', 'STRIKE!', 'KABOOM!', 'POP!', 'SURPRISE!',
  'BONK!', 'TAXI!', 'PIZZA!', 'TWIST!', 'YUM!', 'HOT DOG!', 'LUNCH!', 'WHOOPS!', 'SPLOOSH!',
  'JINGLE!', 'SWEET!', 'SNOWBALL!', 'CRUNCH!', 'SPLAT!', 'POPCORN!', 'LIGHTS!', 'BOOM!', 'TA-DA!', 'N-Y-C!',
  'SQUASH!', 'RUSTLE!', 'PICNIC!',
];
// Mirrors Flavor in src/course/mod.rs
const PATHS = [null, ['STARS!', YELLOW], ['TURBO!', ORANGE], ['BIG JUMP!', BLUE], ['SMASH TIME!', RED]];

const BONK = ['BONK!', 'OOPS!', 'BUMP!'];
const DODGE = ['CLOSE ONE!', 'NICE!', 'SLICK!'];
const RIM = ['BIG AIR!', 'RADICAL!', 'AIR TIME!'];
const SOAR = 'SUPER WINGS!';
const ROW = 'ALL STARS!';
const PICK = 'PICK A PATH!';
const FIRST = 'FIRST PLACE!';

const pick = list => list[Math.floor(Math.random() * list.length)];

// One small word at a time in `slot`, off to the side. News cuts in on what is there, the rest waits its turn
export function calls(slot, open, busy) {
  let clock = 0, next = 0, end = () => {};

  function news(text, paint) {
    if (!open()) return;
    next = clock + GAP;
    end();
    end = shout(slot, text, { size: SIZE, paint, hold: HOLD, rise: 0 });
  }

  const chat = (text, paint) => { if (clock >= next && !busy()) news(text, paint); };

  on(EVENT.Bump, () => chat(pick(BONK), RED));
  on(EVENT.Dodge, () => chat(pick(DODGE), GREEN));
  on(EVENT.Smash, ({ a }) => chat(SMASHED[a] ?? SMASHED[0], YELLOW));
  on(EVENT.Rim, () => chat(pick(RIM), BLUE));
  on(EVENT.Soar, () => news(SOAR, YELLOW));
  on(EVENT.Row, () => news(ROW, YELLOW));
  on(EVENT.Fork, () => news(PICK, YELLOW));
  on(EVENT.Path, ({ a }) => { if (PATHS[a]) news(...PATHS[a]); });
  on(EVENT.Place, ({ a }) => { if (a === 1 && clock > 4) news(FIRST, YELLOW); });

  const all = (list, paint) => list.map(text => [text, SIZE, paint]);
  return {
    words: [
      ...all(BONK, RED), ...all(DODGE, GREEN), ...all(RIM, BLUE), ...all([...SMASHED, PICK, FIRST, SOAR, ROW], YELLOW), ...all(Object.values(COMBOS), PINK),
      ...PATHS.filter(Boolean).map(([text, paint]) => [text, SIZE, paint]),
    ],
    combo(stars) {
      if (COMBOS[stars]) news(COMBOS[stars], PINK);
    },
    step(dt) { clock += dt; },
    reset() {
      clock = next = 0;
      end();
    },
  };
}
