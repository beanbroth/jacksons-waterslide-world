import { el } from './dom.js';
import { calm } from './feel.js';

const BLINK = 1100;
const strings = [];

// A string of fairy lights along the top of a screen. A CSS animation would cost a restyle every frame, even in steps
export function lights() {
  const root = el('div', 'lights');
  strings.push(root);
  return root;
}

setInterval(() => {
  if (calm.matches) return;
  for (const root of strings) if (!root.closest('[hidden]')) root.classList.toggle('odd');
}, BLINK);
