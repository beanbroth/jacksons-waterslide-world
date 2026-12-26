// Mirrors Event in src/events.rs
export const EVENT = Object.freeze({
  Count: 0, Go: 1, Star: 2, Bump: 3, Dodge: 4, Boost: 5, Fly: 6, Land: 7, Smash: 8, Fork: 9, Path: 10, Place: 11,
  Splash: 12, Finish: 13, Poke: 14, Wings: 15, Soar: 16, Rim: 17, Ouch: 18, Thud: 19, Row: 20, Loop: 21, Bounce: 22,
});

const listeners = new Map();

// `heard` gets { a, b, c, x, y }, with x and y the place on screen from 0 to 1
export function on(event, heard) {
  if (!listeners.has(event)) listeners.set(event, []);
  listeners.get(event).push(heard);
}

export function tell(event, detail) {
  for (const heard of listeners.get(event) ?? []) heard(detail);
}
