import { play } from './audio.js';
import { button, el, iconButton } from './dom.js';
import { enter, refuse } from './feel.js';
import { pop, race } from './flow.js';
import { icon } from './icons.js';
import { save } from './save.js';
import { cover } from './wipe.js';
import { ROUND, drops, worldOf } from './worlds.js';

// More cards than this are never made: the oldest levels drop off
const MOST = 100;
const PLACES = ['', '1ST', '2ND', '3RD', '4TH', '5TH', '6TH'];
const POP_STEP = 0.02, POPS = 14;

function card(level, open) {
  const { name, art } = worldOf(level), next = level === save.level, place = save.best[level - 1];
  const picture = el('img');
  Object.assign(picture, { src: `art/worlds/${art}.webp`, alt: '', loading: 'lazy', draggable: false });
  const root = button('level' + (next ? ' next' : '') + (open ? '' : ' shut'), () => {
    if (!open) {
      play('refused');
      return refuse(root);
    }
    play('click');
    cover(() => race(level));
  },
    el('span', 'scene', picture, el('b', 'world', String(level)), drops(level) ? el('span', 'drop', 'BIG DROP') : null, open ? null : icon('lock'), place ? el('span', `medal p${place}`, PLACES[place]) : null),
    el('span', 'where', name));
  root.setAttribute('aria-label', `Level ${level}, ${name}${drops(level) ? ', ends in a big drop' : ''}${open ? '' : ', locked'}`);
  if (next) {
    root.dataset.main = '';
    root.firstChild.append(el('span', 'flag', 'NEXT'));
  }
  return root;
}

export function levels() {
  const grid = el('div', 'levels');
  const back = () => { play('click'); pop(); };
  const root = el('section', 'screen wash middle',
    el('div', 'panel sheet picker snowy in-bottom',
      el('div', 'row head', el('h2', 'title', 'PICK A SLIDE'), iconButton('tight', 'close', 'Close', back)), grid));
  return {
    root,
    open() {
      // The first round is open from the start, so that every world can be seen
      const open = Math.max(save.level, ROUND), last = (Math.floor(open / ROUND) + 1) * ROUND;
      const first = Math.max(last - MOST, 0) + 1;
      const cards = Array.from({ length: last - first + 1 }, (_, i) => card(first + i, first + i <= open));
      grid.replaceChildren(...cards);
      grid.scrollTop = 0;
      cards[save.level - first].scrollIntoView({ block: 'center' });
      const top = grid.getBoundingClientRect().top;
      cards.filter(c => c.getBoundingClientRect().bottom > top).slice(0, POPS).forEach((c, i) => enter(c, 'in-pop', 0.1 + i * POP_STEP));
    },
    close: () => grid.replaceChildren(),
    back: pop,
  };
}
