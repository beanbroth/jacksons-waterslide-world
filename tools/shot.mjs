// Plays the game in a headless browser over the DevTools protocol, with the real GPU and no window
import { spawn, spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { serve } from './serve.mjs';

const USAGE = `node tools/shot.mjs [options] <step>...

Steps run in order:
  title | wardrobe            open that screen
  race[:level]                start a level
  wait:2.5                    let the game run, in seconds
  skip:20                     step the game quickly through 20 seconds without drawing every frame
  shot:name                   save shots/name.png
  keys:ArrowLeft:1.5          hold a key for that many seconds
  tap:0.5:0.8                 tap at a share of the screen
  eval:<js>                   run JavaScript in the page and print the answer. The game is window.game.app
  fps:3                       measure frame times over that many seconds
  cost:3                      count draws, triangles, uploads and the milliseconds of work in a frame, over that many seconds

Options:
  --intro (stay on the loading screen as a player does, instead of going to the title)
  --size=1280x720   --dpr=1   --touch   --throttle=4 (CPU slowdown)   --url=http://...
  --free (draw as fast as it can. Without it, frames come once a second while the PC's screen is off. Frames pile up
          on the graphics chip, so a change of canvas size then freezes for seconds, which no player sees)`;

const args = process.argv.slice(2);
const options = Object.fromEntries(args.filter(a => a.startsWith('--')).map(a => a.slice(2).split(/=(.*)/s)));
const steps = args.filter(a => !a.startsWith('--'));
if (!steps.length) {
  console.log(USAGE);
  process.exit(0);
}

const BROWSERS = [
  process.env.BROWSER,
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  '/usr/bin/google-chrome',
];
const browser = BROWSERS.find(path => path && existsSync(path));
if (!browser) throw new Error('No Chrome or Edge found. Set BROWSER to its path');

const [width, height] = (options.size ?? '1280x720').split('x').map(Number);
const dpr = Number(options.dpr ?? 1);
const sleep = seconds => new Promise(resolve => setTimeout(resolve, seconds * 1000));
const server = options.url ? null : await serve(0);
const url = options.url ?? `http://127.0.0.1:${server.address().port}/`;
const profile = await mkdtemp(join(tmpdir(), 'waterslide-'));
const child = spawn(browser, [
  '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--no-first-run', '--mute-audio',
  '--use-angle=d3d11', '--enable-gpu', '--ignore-gpu-blocklist', '--disable-background-timer-throttling',
  '--disable-features=CalculateNativeWinOcclusion', '--disable-renderer-backgrounding',
  '--autoplay-policy=no-user-gesture-required', `--window-size=${width * dpr + 80},${height * dpr + 200}`, ...'free' in options ? ['--disable-gpu-vsync', '--disable-frame-rate-limit'] : [], 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'], windowsHide: true });

const endpoint = await new Promise((resolve, reject) => {
  let text = '';
  child.stderr.on('data', data => {
    text += data;
    const found = text.match(/ws:\/\/\S+/);
    if (found) resolve(found[0]);
  });
  child.on('exit', () => reject(new Error('The browser closed at once\n' + text)));
  setTimeout(() => reject(new Error('The browser never opened its port\n' + text)), 20_000).unref();
});

const socket = new WebSocket(endpoint);
await new Promise(resolve => socket.addEventListener('open', resolve, { once: true }));
const waiting = new Map();
let id = 0, session, failed = false;
const send = (method, params = {}) => new Promise((resolve, reject) => {
  const late = setTimeout(() => reject(new Error(`${method} got no answer in 30 s`)), 30_000);
  waiting.set(++id, { late, resolve, reject });
  socket.send(JSON.stringify({ id, method, params, sessionId: session }));
});
socket.addEventListener('message', ({ data }) => {
  const m = JSON.parse(data);
  if (m.id) {
    const { late, resolve, reject } = waiting.get(m.id);
    clearTimeout(late);
    waiting.delete(m.id);
    m.error ? reject(new Error(m.error.message)) : resolve(m.result);
  } else if (m.method === 'Runtime.exceptionThrown') {
    failed = true;
    console.log('EXCEPTION', m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
  } else if (m.method === 'Runtime.consoleAPICalled') {
    if (m.params.type === 'error') failed = true;
    console.log(`[${m.params.type}]`, m.params.args.map(a => a.value ?? a.description).join(' '));
  } else if (m.method === 'Network.responseReceived' && m.params.response.status >= 400) {
    failed = true;
    console.log(m.params.response.status, m.params.response.url);
  }
});

async function run(code) {
  const { result, exceptionDetails } = await send('Runtime.evaluate', { expression: code, awaitPromise: true, returnByValue: true });
  if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
  return result.value;
}

async function press(key, seconds) {
  const code = { key, code: key.length === 1 ? 'Key' + key.toUpperCase() : key };
  // Without its text and number, Enter presses no button
  if (key === 'Enter') Object.assign(code, { text: '\r', windowsVirtualKeyCode: 13 });
  await send('Input.dispatchKeyEvent', { type: 'keyDown', ...code });
  await sleep(seconds);
  await send('Input.dispatchKeyEvent', { type: 'keyUp', ...code });
}

async function tap(x, y) {
  const at = { x: x * width, y: y * height };
  if ('touch' in options) {
    await send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [at] });
    await send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  } else {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...at });
    await send('Input.dispatchMouseEvent', { type: 'mousePressed', ...at, button: 'left', clickCount: 1 });
    await send('Input.dispatchMouseEvent', { type: 'mouseReleased', ...at, button: 'left', clickCount: 1 });
  }
}

// Counts what the game asks of WebGL, on top of what the page asks of the browser
const COUNT = `(() => {
  const count = window.count = { draws: 0, triangles: 0, bytes: 0, game: 0, frames: 0 };
  const watch = (holder, name, tell) => {
    const old = holder[name];
    holder[name] = function (...args) { const from = performance.now(), out = old.apply(this, args); tell(args, performance.now() - from); return out; };
  };
  const draw = (name, triangles) => watch(WebGL2RenderingContext.prototype, name, args => { count.draws++; count.triangles += triangles(args); });
  draw('drawElementsInstanced', a => a[1] / 3 * a[4]);
  draw('drawArraysInstanced', a => (a[2] - 2) * a[3]);
  draw('drawArrays', a => a[2] / 3);
  watch(WebGL2RenderingContext.prototype, 'bufferData', a => { count.bytes += a[1].byteLength ?? a[1]; });
  watch(Object.getPrototypeOf(game.app), 'frame', (_, took) => { count.game += took; count.frames++; });
})()`;

async function work() {
  const { metrics } = await send('Performance.getMetrics');
  return metrics.find(m => m.name === 'TaskDuration').value * 1000;
}

const ACTIONS = {
  title: () => run('game.show("title")'),
  wardrobe: () => run('game.show("wardrobe")'),
  race: level => run(`game.race(${Number(level || 1)})`),
  wait: seconds => sleep(Number(seconds)),
  skip: seconds => run(`game.skip(${Number(seconds)})`),
  keys: (key, seconds) => press(key, Number(seconds ?? 0.1)),
  tap: (x, y) => tap(Number(x), Number(y)),
  async shot(name) {
    const { data } = await send('Page.captureScreenshot', { format: 'png' });
    await mkdir('shots', { recursive: true });
    await writeFile(`shots/${name}.png`, Buffer.from(data, 'base64'));
    console.log(`shots/${name}.png`);
  },
  async eval(...code) {
    console.log(JSON.stringify(await run(code.join(':'))));
  },
  async fps(seconds) {
    console.log(await run(`new Promise(done => {
      const times = []; let last = performance.now(); const end = last + ${Number(seconds) * 1000};
      requestAnimationFrame(function tick(now) {
        times.push(now - last); last = now;
        if (now < end) return requestAnimationFrame(tick);
        times.sort((a, b) => a - b);
        const at = share => times[Math.floor(times.length * share)].toFixed(1);
        done('frames ' + times.length + ', ms median ' + at(0.5) + ', 95% ' + at(0.95) + ', worst ' + times.at(-1).toFixed(1));
      });
    })`));
  },
  async cost(seconds) {
    if (!(await run('!!window.count'))) await run(COUNT);
    await send('Performance.enable');
    await run('Object.keys(count).forEach(k => { count[k] = 0; })');
    const before = await work();
    await sleep(Number(seconds));
    const c = await run('({ ...count })'), each = n => n / c.frames;
    console.log(`a frame: ${each(c.draws).toFixed(1)} draws, ${Math.round(each(c.triangles))} triangles, ${(each(c.bytes) / 1024).toFixed(1)} KB uploaded, `
      + `${each(c.game).toFixed(2)} ms in the game, ${(each((await work()) - before)).toFixed(2)} ms on the main thread, ${c.frames} frames`);
  },
};

try {
  const { targetInfos } = await send('Target.getTargets');
  const target = targetInfos.find(t => t.type === 'page');
  session = (await send('Target.attachToTarget', { targetId: target.targetId, flatten: true })).sessionId;
  await Promise.all([send('Page.enable'), send('Runtime.enable'), send('Network.enable')]);
  // A headless page calls itself hidden after some 20 seconds, which pauses the race
  await send('Emulation.setFocusEmulationEnabled', { enabled: true });
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: dpr, mobile: 'touch' in options });
  if ('touch' in options) await send('Emulation.setTouchEmulationEnabled', { enabled: true });
  if (options.throttle) await send('Emulation.setCPUThrottlingRate', { rate: Number(options.throttle) });
  await send('Page.navigate', { url });
  for (let i = 0; !(await run('!!window.game?.ready').catch(() => false)); i++) {
    if (i > (options.url ? 120 : 40)) throw new Error('The game never became ready: ' + await run('document.readyState + " " + location.href + " " + document.body?.innerText'));
    await sleep(0.2);
  }
  if (!('intro' in options)) await run('game.show("title")');
  for (const step of steps) {
    const [name, ...rest] = step.split(':');
    if (!ACTIONS[name]) throw new Error(`Unknown step ${step}`);
    await ACTIONS[name](...rest);
  }
} catch (error) {
  failed = true;
  console.log(String(error.message ?? error));
} finally {
  session = undefined;
  await Promise.race([send('Browser.close').catch(() => {}), sleep(2)]);
  // Windows leaves the browser's own children running when only the parent is killed
  if (process.platform === 'win32') spawnSync('taskkill', ['/pid', String(child.pid), '/t', '/f'], { stdio: 'ignore' });
  else child.kill();
  server?.close();
  await sleep(0.3);
  await rm(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 }).catch(() => {});
}
process.exit(failed ? 1 : 0);
