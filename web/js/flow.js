import { music } from './audio.js';
import { app } from './bridge.js';
import { enterAll } from './feel.js';

// A screen is { root, open(detail), close(), back() }, all but the root optional. One stands at the bottom of the
// stack, or none in a race, and the rest are sheets over it
const PLACES = ['intro', 'title', 'wardrobe'];
const screens = {};
const stack = [];
let place = 'title', raced = 1;

export const where = () => place;
export const level = () => raced;
export const top = () => stack.at(-1);

export function add(name, screen) {
  screens[name] = screen;
  screen.root.id = name;
  screen.root.hidden = true;
  if (!screen.root.isConnected) document.getElementById('ui').append(screen.root);
}

export function push(name, detail) {
  const screen = screens[name];
  if (stack.includes(screen)) return;
  if (top()) top().root.inert = true;
  stack.push(screen);
  screen.root.hidden = false;
  screen.root.inert = false;
  screen.open?.(detail);
  enterAll(screen.root);
  cover();
}

export function pop() {
  const screen = stack.pop();
  screen.root.hidden = true;
  screen.close?.();
  if (top()) top().root.inert = false;
  cover();
}

function clear() {
  while (stack.length) pop();
  app.pause(false);
}

// The HUD steps aside for whatever stands over a race
const cover = () => document.getElementById('hud').classList.toggle('covered', stack.length > 0);

const arrivals = [];

// `heard` gets the new place and, for a race, its level
export function onArrive(heard) {
  arrivals.push(heard);
}

export function show(name) {
  if (!PLACES.includes(name)) return push(name);
  clear();
  place = name;
  app[name]();
  for (const heard of arrivals) heard(name);
  push(name);
  music('menu');
}

export function race(number) {
  clear();
  place = 'race';
  raced = number;
  app.start(number);
  for (const heard of arrivals) heard('race', number);
}
