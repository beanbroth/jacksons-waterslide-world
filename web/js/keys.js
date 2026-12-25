import { top } from './flow.js';

const WAYS = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
// How much worse a control to the side of the way is than one straight along it
const ASIDE = 2.5;
const CONTROLS = 'button:not(:disabled), [tabindex="0"], input';

const middle = box => [box.left + box.width / 2, box.top + box.height / 2];

function nearest(root, from, [wayX, wayY]) {
  const [x, y] = middle(from);
  let best = null, least = Infinity;
  for (const control of root.querySelectorAll(CONTROLS)) {
    if (!control.offsetWidth || control === document.activeElement) continue;
    const [cx, cy] = middle(control.getBoundingClientRect());
    const along = (cx - x) * wayX + (cy - y) * wayY, aside = Math.abs((cx - x) * wayY) + Math.abs((cy - y) * wayX);
    const cost = along + aside * ASIDE;
    if (along > 4 && cost < least) [best, least] = [control, cost];
  }
  return best;
}

// Arrow keys walk between a screen's controls, starting at its main one, and Escape goes back
export function listenKeys(escape) {
  addEventListener('keydown', event => {
    const screen = top();
    if (event.code === 'Escape' || event.code === 'KeyP') {
      if (!event.repeat) escape(event.code);
      return;
    }
    if (!screen || event.ctrlKey || event.metaKey || event.altKey) return;
    if (screen.key?.(event)) return event.preventDefault();
    const here = screen.root.contains(document.activeElement) ? document.activeElement : null;
    const way = WAYS[event.code], start = !here && /^(Enter|Space)$/.test(event.code);
    if (!way && !start) return;
    if (here?.matches('.slider') && way && way[0]) return;
    const main = [...screen.root.querySelectorAll('[data-main]')].find(control => control.offsetWidth);
    const to = here ? nearest(screen.root, here.getBoundingClientRect(), way) : main;
    event.preventDefault();
    if (!to || event.repeat && start) return;
    to.focus({ preventScroll: true });
    to.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    if (start) to.click();
  });
}
