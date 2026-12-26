import { play } from './audio.js';
import { TAKE, hud } from './bridge.js';
import { button } from './dom.js';
import { Spring, calm, enter, px, wake } from './feel.js';
import { show, where } from './flow.js';
import { icon } from './icons.js';
import { loaded } from './loading.js';
import { keep, save } from './save.js';
import { BLUE, GREEN, ORANGE, RED, YELLOW } from './sticker.js';
import { cover } from './wipe.js';
import { prepare, shout } from './words.js';

const SIZE = 60;
// Design pixels the longest caption takes at that size, GRAB STARS!, with room for its lean
const LONGEST = 420;
const CAPTIONS = {
  [TAKE.Bend]: [['RACE DOWN', RED], ['THE SLIDES!', RED]],
  [TAKE.Jump]: [['FLY!', BLUE]],
  [TAKE.Smash]: [['SMASH IT!', ORANGE]],
  [TAKE.Stars]: [['GRAB STARS!', YELLOW]],
  [TAKE.Wings]: [['SPROUT', GREEN], ['WINGS!', GREEN]],
};
const HIGH = 0.2;
const HOLD = 1.9;
const FADE = [2.2, 1];
const FOLLOW = [2.4, 0.7];

// The loading screen of index.html, taken over once the game can draw Dash itself
export function intro() {
  const root = document.getElementById('intro');
  const still = root.querySelector('.still'), bubble = root.querySelector('.bubble');
  const start = button('play primary snowy start', () => {}, icon('play'), 'TAP TO START');
  start.dataset.main = '';
  const x = new Spring(FOLLOW), y = new Spring(FOLLOW), shown = new Spring(FADE, 1);
  let open = false, take = TAKE.Hello, ends = [], rest = null, size = SIZE;
  addEventListener('resize', () => { rest = null; });

  function leave() {
    if (!open) return;
    save.greeted = true;
    keep();
    cover(() => { if (where() === 'intro') show('title'); });
  }
  root.addEventListener('click', () => { if (open) play('click'); leave(); });

  function turn(to) {
    take = to;
    for (const end of ends) end();
    const lines = CAPTIONS[take];
    ends = (lines ?? []).map(([text, paint], i) => shout(root, text, { at: [0.5, HIGH + i * size * px() / innerHeight], size, paint, hold: HOLD, rise: 0 }));
    bubble.hidden = Boolean(lines);
    if (take === TAKE.Ready) {
      bubble.firstChild.textContent = 'Ready to slide?';
      if (!calm.matches) enter(bubble.firstChild);
    }
  }

  function step(dt) {
    if (!open) return true;
    if (still.isConnected) {
      still.style.opacity = shown.step(0, Math.min(dt, 1 / 30)).toFixed(3);
      if (shown.value < 0.01) still.remove();
    }
    if (hud.take !== take) {
      if (save.greeted) {
        leave();
        return true;
      }
      turn(hud.take);
    }
    if (bubble.hidden) return false;
    // It waits where the still's head is, and follows the real one from there
    rest ??= ['--head-x', '--head-y'].map(name => Number(getComputedStyle(root).getPropertyValue(name)));
    x.step(innerWidth > innerHeight ? (hud.headX - rest[0]) * innerWidth : 0, dt);
    y.step((hud.headY - rest[1]) * innerHeight, dt);
    bubble.style.transform = `translate(${x.value.toFixed(1)}px, ${y.value.toFixed(1)}px)`;
    return false;
  }

  return {
    root,
    open() {
      open = true;
      size = Math.floor(SIZE * Math.min(1, innerWidth / px() / LONGEST));
      prepare(Object.values(CAPTIONS).flat().map(([text, paint]) => [text, size, paint]));
      wake(step);
      loaded(() => {
        root.append(start);
        enter(start);
      });
    },
    close() {
      open = false;
      still.remove();
      for (const end of ends) end();
    },
    back: leave,
  };
}
