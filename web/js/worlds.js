// Mirrors WORLDS in src/world/theme.rs, with each theme's name and web/art/worlds/<art>.webp, drawn by tools/worlds.mjs
const WORLDS = [
  { name: 'NEW YORK CITY', art: 'new-york' },
  { name: 'CHRISTMAS IN NEW YORK', art: 'christmas' },
  { name: 'CONEY ISLAND', art: 'coney' },
  { name: 'BROADWAY LIGHTS', art: 'broadway' },
  { name: 'CENTRAL PARK', art: 'park' },
];

// Levels in one trip round the worlds
export const ROUND = WORLDS.length;
export const worldOf = level => WORLDS[(level - 1) % ROUND];
// Which levels end in the hole, as src/course/generate.rs has it
export const drops = level => level % 2 === 0;
