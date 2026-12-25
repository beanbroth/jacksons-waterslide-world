// One object in localStorage. Whatever is missing or of the wrong kind falls back to a fresh save's
const KEY = 'waterslide';
const VERSION = 1;
const GIFT = 50;
// The item worn in each slot at first, as `Outfit::default`: a smile, tousled hair and swim clothes
const STARTER = [0, 1, 0, 0, 0, 0, 0, 0];

const fresh = () => ({
  version: VERSION,
  stars: GIFT,
  // The furthest level reached
  level: 1,
  // The best place in each level from the first, 0 or a hole for none
  best: [],
  // 'slot:item' for each bought
  owned: [],
  worn: [...STARTER],
  // 'slot:item' to its two colours, for items recoloured by hand
  paints: {},
  skin: null,
  // How far each difficulty has crept up
  skill: { easy: 0, medium: 0, hard: 0 },
  maths: 'easy',
  music: 0.6,
  sounds: 0.8,
  shake: true,
  steered: false,
  // Has seen what Dash shows on the loading screen
  greeted: false,
});

const count = (value, low, high, other) => Number.isFinite(value) ? Math.min(high, Math.max(low, value)) : other;
const color = value => Number.isInteger(value) && value >= 0 && value <= 0xffffff;

function read() {
  const save = fresh();
  let old;
  try {
    old = JSON.parse(localStorage.getItem(KEY));
  } catch {
    return save;
  }
  if (old?.version !== VERSION) return save;
  save.stars = Math.floor(count(old.stars, 0, 1e9, save.stars));
  save.level = Math.floor(count(old.level, 1, 1e6, save.level));
  if (Array.isArray(old.best)) save.best = old.best.slice(0, save.level).map(place => Number.isInteger(place) ? count(place, 0, 6, 0) : 0);
  if (Array.isArray(old.owned)) save.owned = old.owned.filter(key => /^\d+:\d+$/.test(key));
  if (Array.isArray(old.worn)) save.worn = save.worn.map((item, slot) => Number.isInteger(old.worn[slot]) && old.worn[slot] >= 0 ? old.worn[slot] : item);
  for (const [key, pair] of Object.entries(old.paints ?? {}))
    if (/^\d+:\d+$/.test(key) && Array.isArray(pair) && pair.length && pair.every(color)) save.paints[key] = pair;
  if (color(old.skin)) save.skin = old.skin;
  for (const name of Object.keys(save.skill)) save.skill[name] = Math.floor(count(old.skill?.[name], 0, 9, 0));
  if (old.maths in save.skill) save.maths = old.maths;
  save.music = count(old.music, 0, 1, save.music);
  save.sounds = count(old.sounds, 0, 1, save.sounds);
  save.shake = old.shake !== false;
  save.steered = old.steered === true;
  save.greeted = old.greeted === true;
  return save;
}

export const save = read();

export function keep() {
  try {
    localStorage.setItem(KEY, JSON.stringify(save));
  } catch {
    // Blocked or full storage: this visit still plays
  }
}

export function forget() {
  const { maths, music, sounds, shake } = save;
  Object.assign(save, fresh(), { maths, music, sounds, shake });
  keep();
}
