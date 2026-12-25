// One problem at a time, its difficulty a kind and a step from 0 to 9 that creeps up inside it
export const KINDS = ['easy', 'medium', 'hard'];
const LAST = 9;
const STAY = 0.7;

export const harder = step => Math.min(LAST, step + 1);
export const easier = step => Math.max(0, step - 2);

const add = (a, b) => ({ text: `${a} + ${b}`, answer: a + b, near: [Math.abs(a - b)] });
const take = (a, b) => ({ text: `${a} − ${b}`, answer: a - b, near: [a + b] });

const small = {
  add: (a, b) => ({ ...add(a, b), count: { have: a, more: b }, why: `${a} and ${b} more makes ${a + b}` }),
  take: (a, b) => ({ ...take(a, b), count: { have: a, less: b }, why: `${a} take away ${b} leaves ${a - b}` }),
};

// Through the tens, the way it is taught
function bigAdd(a, b) {
  const tens = b - b % 10, ones = b % 10;
  const over = a % 10 + ones > 10 && !tens ? 10 - a % 10 : 0;
  const why = tens && ones ? `${a} + ${tens} = ${a + tens}, then ${a + tens} + ${ones} = ${a + b}`
    : over ? `${a} + ${over} = ${a + over}, then ${a + over} + ${b - over} = ${a + b}` : `${a} + ${b} = ${a + b}`;
  return { ...add(a, b), near: [a + b + 10, a + b - 10], why };
}

function bigTake(a, b) {
  const tens = b - b % 10, ones = b % 10;
  const under = !tens && ones > a % 10 ? a % 10 : 0;
  const why = tens && ones ? `${a} − ${tens} = ${a - tens}, then ${a - tens} − ${ones} = ${a - b}`
    : under ? `${a} − ${under} = ${a - under}, then ${a - under} − ${b - under} = ${a - b}` : `${a} − ${b} = ${a - b}`;
  return { ...take(a, b), near: [a - b + 10, a - b - 10], why };
}

function times(a, b) {
  const lots = `${a} lots of ${b}: ${Array(a).fill(b).join(' + ')} = ${a * b}`;
  const split = `5 × ${b} = ${5 * b} and ${a - 5} × ${b} = ${(a - 5) * b}, so ${a * b}`;
  const why = a <= 5 ? lots : a === 10 ? `10 lots of ${b} is ${b} with a 0 on the end` : split;
  return { text: `${a} × ${b}`, answer: a * b, near: [(a + 1) * b, (a - 1) * b, a * (b + 1), a * (b - 1), a + b], why };
}

function share(a, b) {
  return { text: `${a * b} ÷ ${b}`, answer: a, near: [a + 2, a - 2, b], why: `${a} × ${b} = ${a * b}, so ${a * b} ÷ ${b} = ${a}` };
}

function twice(kind, a, b, c) {
  const first = a * b, sum = a + b;
  if (kind === 0) return { text: `${a} × ${b} + ${c}`, answer: first + c, near: [a * (b + c), first - c, first, first + c + a], why: `${a} × ${b} = ${first}, then ${first} + ${c} = ${first + c}` };
  if (kind === 1) return { text: `${a} × ${b} − ${c}`, answer: first - c, near: [first + c, first, first - c - a], why: `${a} × ${b} = ${first}, then ${first} − ${c} = ${first - c}` };
  return { text: `(${a} + ${b}) × ${c}`, answer: sum * c, near: [a + b * c, sum + c, sum * c + c], why: `${a} + ${b} = ${sum}, then ${sum} × ${c} = ${sum * c}` };
}

function tiers(whole) {
  const pick = list => list[whole(0, list.length - 1)];
  return {
    easy: [
      [0, () => { const sum = whole(2, 10), a = whole(1, sum - 1); return small.add(a, sum - a); }],
      [3, () => { const a = whole(3, 10); return small.take(a, whole(1, a - 1)); }],
      [5, () => { const a = whole(3, 10); return small.add(a, whole(Math.max(2, 11 - a), 10)); }],
      [8, () => { const a = whole(11, 20); return small.take(a, whole(2, 10)); }],
    ],
    medium: [
      [0, () => bigAdd(whole(11, 89), whole(2, 9))],
      [2, () => times(whole(2, 10), pick([2, 5, 10]))],
      [4, () => bigTake(whole(21, 99), whole(2, 9))],
      [6, () => times(whole(2, 10), pick([3, 4]))],
      [7, () => { const a = whole(12, 77); return bigAdd(a, whole(11, 99 - a)); }],
      [8, () => { const a = whole(35, 99); return bigTake(a, whole(11, a - 10)); }],
    ],
    hard: [
      [0, () => times(whole(3, 9), whole(3, 9))],
      [2, () => share(whole(3, 10), whole(3, 9))],
      [4, () => times(whole(6, 12), whole(6, 12))],
      [5, () => share(whole(5, 12), whole(4, 12))],
      [6, () => twice(0, whole(3, 9), whole(3, 9), whole(2, 12))],
      [7, () => twice(1, whole(3, 9), whole(4, 9), whole(2, 11))],
      [8, () => twice(2, whole(2, 9), whole(2, 9), whole(3, 6))],
    ],
  };
}

function choices({ answer, near }, random, whole) {
  const nearby = [answer + 1, answer - 1, answer + 2, answer - 2, ...answer >= 20 ? [answer + 10, answer - 10] : [answer + 3]];
  const pool = [...near.filter(() => random() < 0.6), ...nearby.sort(() => random() - 0.5)];
  const options = [answer];
  for (const value of pool) if (options.length < 4 && value >= 0 && !options.includes(value)) options.push(value);
  for (let value = answer + 3; options.length < 4; value++) if (!options.includes(value)) options.push(value);
  for (let i = options.length - 1; i > 0; i--) {
    const j = whole(0, i);
    [options[i], options[j]] = [options[j], options[i]];
  }
  return options;
}

// { text, answer, options, why, count }, with `count` things to point at when the numbers are small
export function problem(kind, step, random = Math.random) {
  const whole = (low, high) => low + Math.floor(random() * (high - low + 1));
  const open = tiers(whole)[kind].filter(([from]) => from <= step);
  const [, make] = open[random() < STAY ? open.length - 1 : whole(0, open.length - 1)];
  const made = make();
  return { ...made, options: choices(made, random, whole) };
}
