import { play } from './audio.js';
import { button, el, star, write } from './dom.js';
import { icon } from './icons.js';
import { logo } from './logo.js';
import { push, race, show } from './flow.js';
import { save } from './save.js';
import { cover } from './wipe.js';

export function title() {
  const holder = el('div', 'logo');
  const art = logo(holder);
  const stars = el('span'), level = el('span');
  const go = (name, act) => () => { play('click'); act(name); };
  const main = button('play primary in-pop', go('play', () => cover(() => race(save.level))), icon('play'), 'PLAY');
  main.dataset.main = '';
  const root = el('section', 'screen',
    el('div', 'column', holder,
      el('div', 'menu-list', main,
        button('menu in-pop', go('wardrobe', show), icon('shirt'), 'CUSTOMIZE'),
        button('menu in-pop', go('settings', push), icon('settings'), 'SETTINGS'))),
    el('div', 'purse', el('div', 'chip in-top', star(), stars), el('div', 'chip in-top', level)));
  return {
    root,
    open() {
      write(stars, String(save.stars));
      write(level, `LEVEL ${save.level}`);
      art.open();
    },
    close: art.close,
  };
}
