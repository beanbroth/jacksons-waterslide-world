import { app } from './bridge.js';
import { save, starter } from './save.js';
import { SKINS, hex } from './swatches.js';

// Someone of the player's own, next to the ready-made people of src/character/wardrobe/cast.rs
export const OWN = 'MY OWN';

// How they looked at first, as [worn, paints, skin]. Whoever still looks so gets the new look
const WAS = {
  JACKSON: '[[1,16,0,21,1,2,0,0],{"4:1":[2381528,16765486],"5:2":[15214650,16777215]},16768156]',
  MALCOLM: '[[19,19,0,22,16,2,0,0],{"5:2":[4175178,16777215]},7226151]',
};

let people = [], catalog = [];

const key = (slot, item) => `${slot}:${item}`;
const place = who => people.findIndex(({ name }) => name === who);

export function gather(items) {
  catalog = items;
  people = JSON.parse(app.cast());
  // A new player has nothing on yet
  const old = JSON.stringify([save.worn, save.paints, save.skin]) === WAS[save.who];
  if (!save.worn || old || save.who !== OWN && place(save.who) < 0) become(save.who);
  app.be(place(save.who) < 0 ? people.length : place(save.who));
}

export const everyone = () => [...people.map(({ name }) => name), OWN];

// What the ready-made people wear is everybody's
export const given = (slot, item) => people.some(({ worn }) => worn[slot] === item);

// A look is all of a save that `become` swaps: the items worn, the paints on them and the skin
function look(who) {
  const person = people[place(who)];
  if (!person) return save.who === OWN && save.worn ? save : save.own ?? starter();
  const paints = {};
  person.worn.forEach((item, slot) => {
    const plain = catalog[slot].items[item].colors.map(hex), colors = person.colors[slot].slice(0, plain.length);
    if (colors.some((color, i) => color !== plain[i])) paints[key(slot, item)] = colors;
  });
  return { worn: person.worn, paints, skin: person.skin };
}

const copy = ({ worn, paints, skin }) => structuredClone({ worn, paints, skin });

export function become(who) {
  const next = copy(look(who));
  if (place(who) < 0) save.own = null;
  else if (save.who === OWN) save.own = copy(save);
  save.who = place(who) < 0 ? OWN : who;
  Object.assign(save, next);
}

// What `App::portrait` asks for
export function sitter(who) {
  const { worn, paints, skin } = look(who);
  const colors = worn.flatMap((item, slot) => {
    const [a = 0xffffff, b = a] = (catalog[slot].items[item]?.colors ?? []).map((color, i) => paints[key(slot, item)]?.[i] ?? hex(color));
    return [a, b];
  });
  return [place(who) < 0 ? people.length : place(who), worn, colors, skin ?? SKINS[0]];
}
