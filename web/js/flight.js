import { calm, px, wake } from './feel.js';

// Ported from Car Hunters' coins: out in a burst, then ever harder towards where they are counted
const BURST = 260;
const FASTEST = 1500;
const CLIMB = 2600;
const STEER = 25;
const ARRIVE = 16;
const LONGEST = 1.1;
const SIZE = 26;

const spare = [];

// Flies one star from a place to another, in real pixels. `landed` runs as it arrives
export function fly(layer, from, to, landed, { wait = 0, burst = 1, size = SIZE } = {}) {
  if (calm.matches) return landed();
  const star = spare.pop() ?? Object.assign(document.createElement('i'), { className: 'star flier' });
  const turn = Math.random() * Math.PI * 2, unit = px();
  let { x, y } = from, vx = Math.cos(turn) * BURST * unit * burst, vy = Math.sin(turn) * BURST * unit * burst, age = 0, spin = Math.random() * 360;
  star.style.opacity = 0;
  star.style.width = size / 10 + 'rem';
  layer.append(star);
  wake(dt => {
    if ((wait -= dt) > 0) return false;
    age += dt;
    const dx = to.x - x, dy = to.y - y, far = Math.hypot(dx, dy) || 1;
    const speed = Math.min(BURST + CLIMB * age, FASTEST) * unit * Math.max(1, innerHeight / 700 / unit), pull = Math.min(STEER * age * dt, 1);
    vx += (dx / far * speed - vx) * pull;
    vy += (dy / far * speed - vy) * pull;
    const step = Math.hypot(vx, vy) * dt;
    if (age > LONGEST || far < ARRIVE * unit + step) {
      star.remove();
      spare.push(star);
      landed();
      return true;
    }
    x += vx * dt;
    y += vy * dt;
    spin += 400 * dt;
    const half = size * unit / 2;
    star.style.opacity = 1;
    star.style.transform = `translate(${(x - half).toFixed(1)}px, ${(y - half).toFixed(1)}px) rotate(${spin.toFixed(0)}deg)`;
    return false;
  });
}

export function middle(element) {
  const box = element.getBoundingClientRect();
  return { x: box.left + box.width / 2, y: box.top + box.height / 2 };
}
