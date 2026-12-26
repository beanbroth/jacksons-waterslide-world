import { play } from './audio.js';
import { button, el, logo, star, write } from './dom.js';
import { kick } from './feel.js';
import { icon } from './icons.js';
import { lights } from './lights.js';
import { push, race, show } from './flow.js';
import { save } from './save.js';
import { cover } from './wipe.js';

export function title() {
  const art = logo();
  art.addEventListener('pointerdown', () => { play('pop'); kick(art); });
  const stars = el('span'), level = el('span');
  const go = (name, act) => () => { play('click'); act(name); };
  const main = button('play primary snowy in-pop', go('play', () => cover(() => race(save.level))), icon('play'), 'PLAY');
  main.dataset.main = '';
  const root = el('section', 'screen', lights(),
    el('div', 'column', art,
      el('div', 'menu-list', main,
        button('menu in-pop', go('wardrobe', show), icon('shirt'), 'CUSTOMIZE'),
        button('menu in-pop', go('settings', push), icon('settings'), 'SETTINGS'))),
    el('div', 'purse', el('div', 'chip in-top', star(), stars), button('pick in-top', go('levels', push), icon('flag'), level)));
  return {
    root,
    open() {
      write(stars, String(save.stars));
      write(level, `LEVEL ${save.level}`);
    },
  };
}
