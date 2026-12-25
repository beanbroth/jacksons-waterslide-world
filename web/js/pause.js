import { play } from './audio.js';
import { app } from './bridge.js';
import { button, el } from './dom.js';
import { icon } from './icons.js';
import { lights } from './lights.js';
import { level, pop, push, race, show } from './flow.js';
import { cover } from './wipe.js';

export function pause() {
  const act = then => () => { play('click'); then(); };
  const main = button('menu primary snowy', act(pop), icon('play'), 'RESUME');
  main.dataset.main = '';
  const root = el('section', 'screen shade middle', lights(),
    el('div', 'pause-column',
      el('h2', 'huge in-pop', 'PAUSED'),
      el('div', 'buttons', main,
        button('menu', act(() => cover(() => race(level()))), icon('restart'), 'RESTART'),
        button('menu', act(() => push('settings')), icon('settings'), 'SETTINGS'),
        button('menu', act(() => cover(() => show('title'))), icon('home'), 'HOME'))));
  return { root, open: () => app.pause(true), close: () => app.pause(false), back: pop };
}
