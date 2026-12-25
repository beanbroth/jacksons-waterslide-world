// Run by hand: node tools/maths-test.mjs
import assert from 'node:assert/strict';
import { KINDS, easier, harder, problem } from '../web/js/maths.js';

const EACH = 3000;
const RULES = {
  easy: { most: 20, signs: /^[\d +−]+$/ },
  medium: { most: 100, signs: /^[\d +−×]+$/ },
  hard: { most: 144, signs: /^[\d +−×÷()]+$/ },
};
const worked = text => Function(`return ${text.replaceAll('−', '-').replaceAll('×', '*').replaceAll('÷', '/')}`)();

for (const kind of KINDS)
  for (let step = 0; step <= 9; step++) {
    const seen = new Set(), places = [0, 0, 0, 0];
    for (let i = 0; i < EACH; i++) {
      const p = problem(kind, step), at = `${kind} ${step}: ${p.text} ${p.options}`;
      seen.add(p.text);
      assert.equal(worked(p.text), p.answer, at);
      assert.equal(p.options.length, 4, at);
      assert.equal(new Set(p.options).size, 4, at);
      assert.equal(p.options.filter(o => o === p.answer).length, 1, at);
      assert(p.options.every(o => Number.isInteger(o) && o >= 0), at);
      assert(p.answer >= 0 && p.answer <= RULES[kind].most, at);
      assert(p.text.match(/\d+/g).every(n => Number(n) <= RULES[kind].most), at);
      assert.match(p.text, RULES[kind].signs, at);
      assert(p.options.every(o => Math.abs(o - p.answer) <= Math.max(24, p.answer * 3)), at);
      assert(p.why.includes(String(p.answer)) || p.why.includes('with a 0'), at);
      for (const sum of p.why.matchAll(/([\d+×−÷ ]+) = (\d+)/g)) assert.equal(worked(sum[1]), Number(sum[2]), `${at} ${p.why}`);
      if (kind === 'easy') assert(p.count.have + (p.count.more ?? 0) <= 20 && (p.count.less ?? 0) <= p.count.have, at);
      places[p.options.indexOf(p.answer)]++;
    }
    assert(places.every(n => n > EACH * 0.2), `${kind} ${step}: the answer sits at ${places}`);
    console.log(kind, step, `${seen.size} different`, [...seen].slice(0, 6).join('   '));
  }
assert.equal(harder(9), 9);
assert.equal(easier(1), 0);
console.log('OK');
