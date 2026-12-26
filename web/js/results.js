import { play } from './audio.js';
import { button, el, star, write } from './dom.js';
import { EVENT, on } from './events.js';
import { confetti } from './confetti.js';
import { enter, kick, refuse, wake } from './feel.js';
import { fly, middle } from './flight.js';
import { level, push, race, show, where } from './flow.js';
import { icon } from './icons.js';
import { lights } from './lights.js';
import { easier, harder, problem } from './maths.js';
import { keep, save } from './save.js';
import { BLUE, GREEN, ORANGE, PINK, RED, YELLOW } from './sticker.js';
import { cover } from './wipe.js';
import { sticker } from './words.js';

const BONUS = [30, 20, 10];
// What a right answer wins when there is nothing to double
const LEAST = 5;
const PLACES = [['1ST!', YELLOW], ['2ND!', BLUE], ['3RD!', ORANGE], ['4TH', GREEN], ['5TH', PINK], ['6TH', RED]];
const PRAISE = ['AMAZING!', 'BRILLIANT!', 'YOU DID IT!', 'GENIUS!', 'SPOT ON!'];
const KIND = ['SO CLOSE!', 'GOOD TRY!', 'NEARLY!'];
const COUNT_SECONDS = 0.9;
const TICKS = 14;
const FLIERS = 12;

const pick = list => list[Math.floor(Math.random() * list.length)];

export function results(air) {
  const banner = el('div', 'banner');
  const won = el('b'), bonus = el('b'), sum = el('b'), bonusName = el('span');
  const rows = [
    el('div', 'tally', el('span', '', 'STARS'), won),
    el('div', 'tally', bonusName, bonus),
    el('div', 'tally total', el('span', '', 'TOTAL'), star(), sum),
  ];
  const heading = el('h2', 'big gold'), sumText = el('div', 'sum'), dots = el('div', 'dots'), word = el('div', 'big'), why = el('p', 'why');
  const answers = [1, 2, 3, 4].map(number => {
    const text = el('span');
    const b = button('answer', () => answer(number - 1), el('kbd', '', String(number)), text);
    b.text = text;
    return b;
  });
  answers[0].dataset.main = '';
  const go = act => () => { play('click'); cover(act); };
  const next = button('play primary snowy', go(() => race(level() + 1)), 'NEXT SLIDE');
  next.dataset.main = '';
  const after = el('div', 'after', next,
    el('div', 'row pair', button('menu', go(() => race(level())), icon('restart'), 'REPLAY'), button('menu', go(() => show('title')), icon('home'), 'HOME')));
  const quiz = el('div', 'quiz', heading, sumText, dots, el('div', 'lower', el('div', 'answers', ...answers), el('div', 'said', word, why, after)));
  const work = el('div', 'panel work snowy', quiz);
  const root = el('section', 'screen wash results', lights(),
    el('div', 'board', el('div', 'side', banner, el('div', 'panel tallies snowy in-bottom', ...rows)), work),
    el('div', 'purse', el('div', 'chip in-top', star(), el('span'))));
  const bank = root.querySelector('.purse .chip'), banked = bank.lastChild;

  let run = 0, quick = false, asked = null, total = 0;

  const wait = seconds => new Promise(done => {
    const mine = run;
    wake(dt => {
      seconds -= quick ? dt * 8 : dt;
      if (seconds > 0 && mine === run) return false;
      if (mine === run) done();
      return true;
    });
  });

  async function countUp(element, from, to, before = '') {
    for (let i = 1, shown = from; i <= TICKS; i++) {
      const now = Math.round(from + (to - from) * i / TICKS);
      if (now !== shown) {
        shown = now;
        element.textContent = before + now;
        kick(element, 0.35);
        play('tick', { pitch: 1 + i / TICKS });
      }
      await wait(COUNT_SECONDS / TICKS);
    }
  }

  function ask() {
    asked = problem(save.maths, save.skill[save.maths]);
    heading.textContent = total ? 'DOUBLE YOUR STARS!' : `WIN ${LEAST} STARS!`;
    sumText.textContent = `${asked.text} = ?`;
    dots.replaceChildren(...drawDots(asked.count));
    dots.hidden = !asked.count;
    answers.forEach((b, i) => {
      b.text.textContent = asked.options[i];
      b.className = 'btn answer';
      b.disabled = false;
    });
    after.classList.add('unseen');
    work.classList.remove('unseen');
    enter(work, 'in-bottom');
    answers.forEach((b, i) => enter(b, 'in-pop', 0.3 + i * 0.07));
    play('pop');
    if (document.documentElement.classList.contains('keys')) answers[0].focus();
  }

  async function answer(i) {
    if (!asked) return;
    const { options, answer: right, text } = asked, correct = options[i] === right, mine = run;
    save.skill[save.maths] = (correct ? harder : easier)(save.skill[save.maths]);
    const prize = correct ? Math.max(total, LEAST) : 0;
    save.stars += prize;
    keep();
    const reason = asked.why;
    asked = null;
    answers.forEach((b, n) => {
      b.disabled = true;
      b.classList.add(options[n] === right ? 'right' : n === i ? 'wrong' : 'other');
    });
    sumText.textContent = `${text} = ${right}`;
    kick(sumText);
    const chosen = answers[i];
    if (correct) {
      play('right');
      kick(chosen, 1.6);
      confetti(middle(chosen), 70, { spread: 1, speed: 620 });
      await wait(0.35);
      const from = middle(chosen), to = middle(rows[2].querySelector('.star'));
      for (let n = 0; n < FLIERS; n++) fly(air, from, to, () => kick(sum, 0.3), { wait: n * 0.05, burst: 1.6 });
      await wait(0.5);
      play('cheer');
      confetti({ x: 0, y: innerHeight * 0.7 }, 60, { angle: 0.86, spread: 0.14, speed: 1300, size: 12 });
      confetti({ x: innerWidth, y: innerHeight * 0.7 }, 60, { angle: 0.64, spread: 0.14, speed: 1300, size: 12 });
      write(banked, String(save.stars));
      kick(bank);
      await countUp(sum, total, total + prize);
      kick(sum, 1.4);
      word.textContent = pick(PRAISE);
      why.textContent = `${total ? 'Double stars' : 'Prize'}! You won ${total + prize}.`;
    } else {
      play('wrong');
      refuse(chosen);
      await wait(0.45);
      kick(answers[options.indexOf(right)], 1.2);
      word.textContent = pick(KIND);
      why.textContent = `${reason}. ${total ? 'You keep all your stars!' : 'Try again next time!'}`;
      for (const dot of dots.querySelectorAll('i:not(.gone)')) {
        kick(dot, 1.5);
        play('tick', { pitch: 1.2 });
        await wait(0.07);
      }
      await wait(0.5);
    }
    if (mine !== run) return;
    word.className = 'big ' + (correct ? 'gold' : '');
    quiz.classList.add('told');
    enter(word);
    enter(why, 'in-pop', 0.06);
    await wait(0.45);
    after.classList.remove('unseen');
    for (const [n, b] of [...after.querySelectorAll('.btn')].entries()) enter(b, 'in-pop', n * 0.06);
    if (document.documentElement.classList.contains('keys')) next.focus();
  }

  async function open({ place, stars }) {
    run++;
    quick = false;
    asked = null;
    const extra = BONUS[place - 1] ?? 0, [text, paint] = PLACES[place - 1] ?? PLACES[5];
    total = stars + extra;
    write(banked, String(save.stars));
    save.stars += total;
    save.level = Math.max(save.level, level() + 1);
    save.best[level() - 1] = Math.min(save.best[level() - 1] || place, place);
    keep();

    const art = sticker(text, 104, paint);
    banner.replaceChildren(art);
    enter(banner, 'in-pop', 0.1);
    won.textContent = sum.textContent = '0';
    bonusName.textContent = `${text.replace('!', '')} PLACE`;
    bonus.textContent = `+${extra}`;
    rows[1].hidden = !extra;
    rows[1].classList.add('unseen');
    work.classList.add('unseen');
    // What is told shows even in a panel that is unseen
    quiz.classList.remove('told');
    await wait(0.35);
    const party = place <= 3 ? 90 : 40;
    confetti({ x: innerWidth * 0.1, y: innerHeight * 0.75 }, party, { angle: 0.82, spread: 0.16, speed: 1200, size: 12 });
    confetti({ x: innerWidth * 0.9, y: innerHeight * 0.75 }, party, { angle: 0.68, spread: 0.16, speed: 1200, size: 12 });
    await wait(0.5);
    if (stars) await countUp(won, 0, stars);
    if (extra) {
      rows[1].classList.remove('unseen');
      enter(rows[1]);
      play('pop');
      await wait(0.35);
    }
    if (total) await countUp(sum, 0, total);
    kick(sum, 1.3);
    write(banked, String(save.stars));
    kick(bank);
    await wait(0.35);
    quick = false;
    ask();
  }

  root.addEventListener('pointerdown', () => { if (work.matches('.unseen')) quick = true; });
  on(EVENT.Finish, ({ a, b }) => { if (where() === 'race') push('results', { place: a, stars: b }); });

  return {
    root, open,
    close() {
      run++;
      asked = null;
    },
    key(event) {
      const number = event.code.match(/^(?:Digit|Numpad)([1-4])$/)?.[1];
      if (!number || !asked || event.repeat) return false;
      answers[number - 1].click();
      return true;
    },
  };
}

// Tens frames: rows of five, what is added in blue, what is taken away crossed out
function drawDots(count) {
  if (!count) return [];
  const { have, more = 0, less = 0 } = count;
  const frame = (number, className, from = number) => {
    const root = el('div', 'frame ' + className, ...Array.from({ length: number }, (_, i) => el('i', i >= from ? 'gone' : '')));
    root.style.setProperty('--across', Math.min(number, 5));
    return root;
  };
  if (more) return [frame(have, ''), frame(more, 'more')];
  const left = have - less, first = Math.min(have, 10);
  return [frame(first, '', left), ...have > 10 ? [frame(have - 10, '', left - 10)] : []];
}
