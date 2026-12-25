import { calm, px, wake } from './feel.js';

const COLORS = ['#ff4d47', '#ff7438', '#ffd84d', '#45c95a', '#2fb4ff', '#a76bff', '#ff6fb5', '#fff'];
const FALL = 620;
const AIR = 1.6;
const LONGEST = 3.5;

const canvas = document.getElementById('confetti'), pen = canvas.getContext('2d');
const live = [];

function step(dt) {
  dt = Math.min(dt, 0.05);
  pen.clearRect(0, 0, canvas.width, canvas.height);
  const unit = px();
  for (let i = live.length - 1; i >= 0; i--) {
    const p = live[i];
    p.age += dt;
    p.vx -= p.vx * AIR * dt;
    p.vy += (FALL * unit - p.vy * AIR) * dt;
    p.x += (p.vx + Math.sin(p.age * p.sway) * 40 * unit) * dt;
    p.y += p.vy * dt;
    if (p.y > canvas.height + 20 || p.age > LONGEST) {
      live[i] = live.at(-1);
      live.pop();
      continue;
    }
    pen.setTransform(Math.cos(p.turn), Math.sin(p.turn), -Math.sin(p.turn), Math.cos(p.turn), p.x, p.y);
    pen.fillStyle = p.color;
    const flat = Math.abs(Math.cos(p.age * p.spin));
    pen.fillRect(-p.size / 2, -p.size / 2 * flat, p.size, p.size * flat);
    pen.setTransform(1, 0, 0, 1, 0, 0);
  }
  canvas.hidden = !live.length;
  return !live.length;
}

// Throws paper from a point in real pixels, `angle` in turns with 0.75 straight up
export function confetti({ x, y }, count, { angle = 0.75, spread = 0.5, speed = 700, size = 10 } = {}) {
  if (calm.matches) return;
  if (!live.length) {
    canvas.width = innerWidth;
    canvas.height = innerHeight;
    canvas.hidden = false;
    wake(step);
  }
  const unit = px();
  for (let i = 0; i < count; i++) {
    const way = (angle + (Math.random() - 0.5) * spread) * Math.PI * 2, fast = speed * unit * (0.4 + Math.random() * 0.8);
    live.push({
      x, y, vx: Math.cos(way) * fast, vy: Math.sin(way) * fast, age: 0, turn: Math.random() * 7, spin: 4 + Math.random() * 8,
      sway: 2 + Math.random() * 3, size: size * unit * (0.7 + Math.random() * 0.6), color: COLORS[i % COLORS.length],
    });
  }
}
