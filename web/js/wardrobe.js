import { play } from './audio.js';
import { app } from './bridge.js';
import { become, everyone, gather, given, sitter } from './cast.js';
import { confetti } from './confetti.js';
import { button, el, iconButton, star, write } from './dom.js';
import { enter, kick, refuse, wake } from './feel.js';
import { fly, middle } from './flight.js';
import { show } from './flow.js';
import { icon } from './icons.js';
import { lights } from './lights.js';
import { keep, save } from './save.js';
import { SKINS, SWATCHES, hex, lip } from './swatches.js';
import { portrait, thumbnail } from './thumbs.js';

// Mirrors Wear in src/character/wardrobe/mod.rs
const SLOTS = ['face', 'hair', 'hat', 'shirt', 'pants', 'shoes', 'back', 'trail'];
const SKIN = SLOTS.length;
// The people to be, on the first tab
const CAST = SKIN + 1;
const SHORT_SECONDS = 1.6;
const PAID = 12;

let catalog = [];

const key = (slot, item) => `${slot}:${item}`;
const itemOf = (slot, item) => catalog[slot]?.items[item];
const owned = (slot, item) => !itemOf(slot, item)?.price || given(slot, item) || save.owned.includes(key(slot, item));
const paintsOf = (slot, item) => itemOf(slot, item).colors.map((color, i) => save.paints[key(slot, item)]?.[i] ?? hex(color));

function put(slot, item) {
  if (!itemOf(slot, item)) return;
  app.wear(slot, item);
  paintsOf(slot, item).forEach((color, which) => app.paint(slot, which, color));
}

export function dress() {
  catalog = JSON.parse(app.catalog());
  gather(catalog);
  save.worn.forEach((item, slot) => {
    if (!itemOf(slot, item)) save.worn[slot] = 0;
    put(slot, save.worn[slot]);
  });
  app.skin(save.skin ?? SKINS[0]);
}

export function wardrobe(air) {
  // `trying` is a locked item on show, worn until something else is picked
  let slot = 0, which = 0, trying = null, cards = [], short = 0;
  const worn = () => trying ?? save.worn[slot];

  const tabs = ['cast', ...SLOTS, 'skin'].map((name, i) => {
    const to = i ? i - 1 : CAST, tab = iconButton('tab', name, name, () => { play('click'); turnTo(to); });
    tab.setAttribute('role', 'tab');
    tab.to = to;
    return tab;
  });
  const tablist = el('div', 'tabs', ...tabs);
  tablist.setAttribute('role', 'tablist');
  const name = el('span', 'name label');
  const parts = [0, 1].map(i => button('part', () => { play('click'); which = i; draw(); }, String(i + 1)));
  parts.forEach((part, i) => part.setAttribute('aria-label', `Colour ${i + 1}`));
  const dice = iconButton('dice', 'dice', 'Surprise me', surprise);
  const grid = el('div', 'grid');
  const swatches = SWATCHES.map(color => swatch(color, () => tint(color)));
  const custom = rainbow(tint);
  const skins = SKINS.map(color => swatch(color, () => tint(color)));
  const customSkin = rainbow(tint);
  const palette = el('div', 'palette', ...swatches, custom.root);
  const skinPage = el('div', 'grid skins', ...skins, customSkin.root);
  const price = el('span'), buy = button('play primary buy', purchase, el('span', '', 'GET IT'), star(), price);
  const done = button('play done primary snowy in-pop', () => { play('click'); show('title'); }, icon('check'), 'DONE');
  done.dataset.main = '';
  const stars = el('span'), purse = el('div', 'chip in-top', star(), stars);
  const root = el('section', 'screen', lights(),
    el('div', 'panel closet snowy in-bottom', tablist, el('div', 'bar row', name, ...parts, dice), grid, skinPage, palette),
    el('div', 'purse', purse), done, buy);

  function turnTo(to) {
    if (trying !== null) put(slot, save.worn[slot]);
    trying = null;
    slot = to;
    which = 0;
    grid.scrollTop = 0;
    const items = catalog[slot]?.items ?? [];
    cards = slot === CAST ? everyone().map(who => person(who, () => be(who))) : items.map((item, i) => card(slot, item, i, () => choose(i)));
    grid.classList.toggle('people', slot === CAST);
    grid.replaceChildren(...cards.map(c => c.root));
    grid.hidden = slot === SKIN;
    palette.hidden = slot === SKIN || slot === CAST;
    skinPage.hidden = slot !== SKIN;
    const shown = slot === SKIN ? [...skinPage.children] : cards.map(c => c.root);
    shown.forEach((element, i) => enter(element, 'in-pop', i * 0.018));
    draw();
    cards[worn()]?.root.scrollIntoView({ block: 'nearest' });
  }

  function be(who) {
    play('pop');
    become(who);
    keep();
    dress();
    app.cheer();
    cards.forEach(c => c.draw());
    const { root } = cards.find(c => c.who === who);
    kick(root);
    confetti(middle(root), 30, { spread: 1, speed: 460, size: 8 });
    draw();
  }

  function choose(item) {
    if (item === trying) return purchase();
    play(owned(slot, item) ? 'pop' : 'click');
    trying = owned(slot, item) ? null : item;
    if (trying === null) {
      save.worn[slot] = item;
      keep();
    }
    which = 0;
    put(slot, item);
    app.admire();
    draw();
    cards[item].root.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    if (trying !== null) enter(buy);
  }

  function tint(color) {
    if (slot === SKIN) {
      save.skin = color;
      app.skin(color);
    } else {
      const pair = paintsOf(slot, worn());
      pair[which] = color;
      save.paints[key(slot, worn())] = pair;
      app.paint(slot, which, color);
      cards[worn()].draw();
    }
    keep();
    draw();
  }

  function purchase() {
    const cost = itemOf(slot, trying).price;
    if (save.stars < cost) {
      play('refused');
      refuse(buy);
      refuse(purse);
      refuse(cards[trying].root);
      buy.firstChild.textContent = 'NEED';
      price.textContent = `${cost - save.stars} MORE`;
      if (short <= 0) wake(dt => {
        if ((short -= dt) > 0) return false;
        draw();
        return true;
      });
      short = SHORT_SECONDS;
      return;
    }
    const { root: bought, unlock } = cards[trying], from = middle(purse.firstChild), to = middle(bought);
    save.stars -= cost;
    save.owned.push(key(slot, trying));
    save.worn[slot] = trying;
    trying = null;
    keep();
    kick(purse);
    let landed = 0;
    const count = Math.min(PAID, cost);
    for (let i = 0; i < count; i++) fly(air, from, to, () => {
      kick(bought, 0.4);
      play('tick', { pitch: 1 + landed / count });
      if (++landed < count) return;
      unlock();
      kick(bought, 2);
      confetti(to, 60, { spread: 1, speed: 560, size: 9 });
      play('buy');
      app.admire();
    }, { wait: i * 0.045, burst: 0.7 });
    draw();
  }

  function surprise() {
    play('pop');
    trying = null;
    const pick = list => list[Math.floor(Math.random() * list.length)];
    catalog.forEach(({ items }, s) => {
      save.worn[s] = pick(items.map((_, i) => i).filter(i => owned(s, i)));
      const { colors } = items[save.worn[s]];
      if (colors.length) save.paints[key(s, save.worn[s])] = colors.map(() => pick(SWATCHES));
      put(s, save.worn[s]);
    });
    save.skin = pick(SKINS);
    app.skin(save.skin);
    keep();
    app.admire();
    cards.forEach(c => c.draw());
    draw();
  }

  function draw() {
    write(stars, String(save.stars));
    tabs.forEach(tab => {
      tab.classList.toggle('selected', tab.to === slot);
      tab.setAttribute('aria-selected', tab.to === slot);
    });
    const item = itemOf(slot, worn()), colors = slot === SKIN ? [save.skin ?? SKINS[0]] : item ? paintsOf(slot, worn()) : [];
    write(name, slot === SKIN ? 'SKIN' : slot === CAST ? save.who : item?.name ?? '');
    name.style.setProperty('--letters', name.textContent.length || 1);
    parts.forEach((part, i) => {
      part.hidden = colors.length < 2;
      part.classList.toggle('picked', i === which);
      if (colors[i] !== undefined) dye(part, colors[i]);
    });
    const now = colors[which];
    for (const s of [...swatches, ...skins]) s.classList.toggle('picked', s.color === now);
    custom.show(now, key(slot, worn()) in save.paints && !SWATCHES.includes(now));
    customSkin.show(now, !SKINS.includes(now));
    palette.inert = !colors.length;
    cards.forEach((c, i) => c.root.classList.toggle('selected', slot === CAST ? c.who === save.who : i === worn()));
    buy.hidden = trying === null;
    if (trying === null) return;
    short = 0;
    buy.firstChild.textContent = 'GET IT';
    price.textContent = item.price;
  }

  return {
    root,
    open: () => turnTo(CAST),
    close() {
      if (trying !== null) put(slot, save.worn[slot]);
      trying = null;
    },
    back: () => show('title'),
  };
}

function dye(element, color) {
  element.style.setProperty('--face', '#' + color.toString(16).padStart(6, '0'));
  element.style.setProperty('--lip', lip(color));
}

function swatch(color, act) {
  const root = button('swatch tight', () => { play('pop'); act(); }, icon('check'));
  root.color = color;
  root.setAttribute('aria-label', '#' + color.toString(16).padStart(6, '0'));
  dye(root, color);
  return root;
}

function rainbow(act) {
  const input = el('input'), root = el('label', 'btn swatch tight rainbow', icon('check'), input);
  input.type = 'color';
  input.setAttribute('aria-label', 'Any colour');
  input.addEventListener('input', () => act(hex(input.value)));
  return {
    root,
    show(color, picked) {
      root.classList.toggle('picked', picked);
      if (color !== undefined) input.value = '#' + color.toString(16).padStart(6, '0');
    },
  };
}

function person(who, act) {
  const canvas = el('canvas'), root = button('card person', act, canvas, el('span', 'who', who));
  const draw = () => portrait(canvas, sitter(who));
  draw();
  return { root, draw, who };
}

function card(slot, item, index, act) {
  const canvas = el('canvas'), locked = !owned(slot, index);
  const tag = locked ? el('span', 'tag', star(), String(item.price)) : null, lock = locked ? icon('lock') : null;
  // Stands in for an empty picture, as of wearing nothing
  const word = el('span', 'word', item.name), longest = Math.max(...item.name.split(/[ -]/).map(part => part.length));
  word.style.fontSize = Math.min(1.4, 10.6 / longest) + 'rem';
  const root = button(locked ? 'card locked' : 'card', act, canvas, word, tag, lock);
  root.setAttribute('aria-label', item.name);
  const draw = () => {
    const [a = 0xffffff, b = a] = paintsOf(slot, index);
    thumbnail(canvas, slot, index, a, b);
  };
  draw();
  return {
    root, draw,
    unlock() {
      tag?.remove();
      lock?.remove();
      root.classList.remove('locked');
    },
  };
}
