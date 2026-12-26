const FOLDER = new URL('../audio/', import.meta.url);
const RATE = 44100;
const CHANNELS = 24;
const LOADERS = 4;
const OPEN = 20000;
const SPREAD = 0.04;
const VOICES = 3;

// clips: name1.mp3 up to name3.mp3, or name.mp3 without it. files: names of their own instead. spread: random pitch either way. voices: most at once
const SOUNDS = {
  hover: { volume: 0.35, voices: 2 },
  click: { volume: 0.8 },
  pop: { volume: 0.6, clips: 3 },
  tick: { volume: 0.5, spread: 0, voices: 4 },
  buy: { volume: 0.9, spread: 0 },
  refused: { volume: 0.7, spread: 0, voices: 1 },
  right: { volume: 1, spread: 0 },
  wrong: { volume: 0.8, spread: 0 },
  cheer: { volume: 0.9, clips: 2, voices: 2 },
  count: { volume: 0.9, spread: 0 },
  go: { volume: 1, spread: 0 },
  star: { volume: 0.6, clips: 2, spread: 0, voices: 6 },
  bump: { volume: 1, clips: 3, spread: 0.08 },
  dodge: { volume: 0.7, clips: 3, spread: 0.08 },
  boost: { volume: 0.9, voices: 2 },
  fly: { volume: 0.9, voices: 2 },
  woah: { volume: 0.7, voices: 1 },
  land: { volume: 0.9, clips: 3, spread: 0.08, voices: 2 },
  splash: { volume: 0.7, clips: 2, spread: 0.1 },
  plunge: { volume: 1, voices: 2 },
  wood: { volume: 0.9, clips: 3, spread: 0.1 },
  plastic: { volume: 0.7, clips: 2, spread: 0.1 },
  ball: { volume: 0.8, spread: 0.15 },
  boing: { volume: 0.8, spread: 0.15 },
  squeak: { volume: 0.7, clips: 3, spread: 0.1 },
  pins: { volume: 0.9, clips: 2, spread: 0.08 },
  balloon: { volume: 0.8, clips: 3, spread: 0.12, voices: 4 },
  present: { volume: 0.8 },
  ahead: { volume: 0.6, spread: 0, voices: 1 },
  behind: { volume: 0.5, spread: 0, voices: 1 },
  // Cartoon hurt voices, a falling whistle and birds round the head. Silent until files are named here
  ouch: { volume: 0.9, files: [], spread: 0.18 },
  groan: { volume: 0.8, files: [], spread: 0.15 },
  whistle: { volume: 0.7, files: [], spread: 0, voices: 1 },
  daze: { volume: 0.6, files: [], spread: 0, voices: 1 },
  fanfare: { volume: 1, spread: 0, voices: 1 },
};
// Seconds round each loop. Its file runs on past both ends by LEAD, as browsers trim an mp3's padding differently
const FLOWS = { water: 6, wind: 5.9, crowd: 6 };
const TUNES = { menu: 32, race: 51.2 };
const TUNE_VOLUME = { menu: 0.7, race: 0.6 };
const LEAD = 0.1;

const clips = new Map();
const buffers = new Map();
const last = new Map();
const flows = new Map();
const channels = [];
const levels = { music: 0.7, sounds: 1 };
let ctx, musicBus, soundBus, muffler, airGain, duckGain;
let ran = false, wanted, tune;

const loudness = level => level * level;
const aim = (param, value, seconds, at = ctx.currentTime) => param.setTargetAtTime(value, at, seconds);

function chain(...nodes) {
  nodes.reduce((from, to) => from.connect(to));
}

function build() {
  ctx = new AudioContext({ latencyHint: 'interactive' });
  ctx.addEventListener('statechange', () => { ran ||= ctx.state === 'running'; });
  const squash = new DynamicsCompressorNode(ctx, { threshold: -12, knee: 10, ratio: 4, attack: 0.004, release: 0.2 });
  musicBus = new GainNode(ctx, { gain: loudness(levels.music) });
  soundBus = new GainNode(ctx, { gain: loudness(levels.sounds) });
  muffler = new BiquadFilterNode(ctx, { type: 'lowpass', frequency: OPEN });
  airGain = new GainNode(ctx);
  duckGain = new GainNode(ctx);
  chain(muffler, airGain, duckGain, musicBus, squash, ctx.destination);
  soundBus.connect(squash);
  turn();
}

// iOS counts only the end of a touch as the player's leave to play sound, and drops the context after a phone call
function wake() {
  if (document.hidden || navigator.userActivation?.isActive === false) return;
  if (!ctx) build();
  if (ctx.state !== 'running') ctx.resume().catch(() => {});
}
for (const gesture of ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown'])
  addEventListener(gesture, wake, { capture: true, passive: true });

document.addEventListener('visibilitychange', () => {
  if (ctx) (document.hidden ? ctx.suspend() : ctx.resume()).catch(() => {});
});

// Where the sound starts, past any silence the decoder left in front
function onset(buffer) {
  const data = buffer.getChannelData(0);
  const end = Math.min(data.length, RATE * 0.1);
  for (let i = 0; i < end; i++) if (Math.abs(data[i]) > 0.004) return i / RATE;
  return 0;
}

export async function load() {
  // An offline context decodes before the player's first touch, when a live one would be refused
  const decoder = new OfflineAudioContext(1, 1, RATE);
  const files = [{ name: 'menu', file: 'menu' }];
  for (const [name, { clips: count = 0, files: own }] of Object.entries(SOUNDS)) {
    clips.set(name, []);
    const all = own ?? (count ? Array.from({ length: count }, (_, i) => name + (i + 1)) : [name]);
    for (const file of all) files.push({ name, file });
  }
  for (const name of [...Object.keys(FLOWS), 'race']) files.push({ name, file: name });

  const work = async () => {
    for (let next = files.shift(); next; next = files.shift()) {
      try {
        const response = await fetch(new URL(next.file + '.mp3', FOLDER));
        if (!response.ok) throw new Error(response.status);
        const buffer = await decoder.decodeAudioData(await response.arrayBuffer());
        if (SOUNDS[next.name]) clips.get(next.name).push({ buffer, from: onset(buffer) });
        else buffers.set(next.name, buffer);
        if (next.name === wanted) turn();
      } catch (error) {
        console.warn(`No sound ${next.file}: ${error.message}`);
      }
    }
  };
  await Promise.all(Array.from({ length: LOADERS }, work));
}

function ended() {
  if (this.channel.source === this) this.channel.source = null;
}

function channel(name, voices) {
  let mine = 0, eldest = null, free = null, first = channels[0];
  for (const c of channels) {
    if (!c.source) free = c;
    else if (c.name === name) {
      mine++;
      if (!eldest || c.since < eldest.since) eldest = c;
    }
    if (c.since < first.since) first = c;
  }
  if (mine >= voices) return eldest;
  if (free) return free;
  if (channels.length >= CHANNELS) return first;
  const made = { gain: new GainNode(ctx), pan: new StereoPannerNode(ctx), source: null, name, since: 0 };
  chain(made.gain, made.pan, soundBus);
  channels.push(made);
  return made;
}

// x: where on screen, 0 to 1. wait: seconds before it starts
export function play(name, { volume = 1, pitch = 1, x = 0.5, wait = 0 } = {}) {
  const choice = clips.get(name);
  if (!choice?.length || !ctx || document.hidden || (ran && ctx.state !== 'running')) return;
  const { volume: level, spread = SPREAD, voices = VOICES } = SOUNDS[name];
  const again = last.get(name) ?? 0;
  const pick = choice.length > 1 ? (again + 1 + Math.floor(Math.random() * (choice.length - 1))) % choice.length : 0;
  last.set(name, pick);

  const c = channel(name, voices);
  if (c.source) c.source.stop();
  const source = new AudioBufferSourceNode(ctx, { buffer: choice[pick].buffer });
  source.playbackRate.value = pitch * (1 + (Math.random() * 2 - 1) * spread);
  c.gain.gain.value = volume * level;
  c.pan.pan.value = Math.max(-0.7, Math.min(0.7, (x - 0.5) * 1.4));
  c.source = source;
  c.name = name;
  c.since = ctx.currentTime;
  source.channel = c;
  source.onended = ended;
  source.connect(c.gain);
  source.start(ctx.currentTime + wait, choice[pick].from);
}

function round(name, seconds, into) {
  const source = new AudioBufferSourceNode(ctx, { buffer: buffers.get(name), loop: true, loopStart: LEAD, loopEnd: LEAD + seconds });
  source.connect(into);
  source.start(ctx.currentTime, LEAD);
  return source;
}

function turn() {
  if (!ctx || tune?.name === wanted) return;
  if (tune) {
    aim(tune.gain.gain, 0, 0.15);
    tune.source.stop(ctx.currentTime + 1);
    tune = null;
  }
  if (!buffers.has(wanted) || !TUNES[wanted]) return;
  const gain = new GainNode(ctx, { gain: 0 });
  gain.connect(muffler);
  aim(gain.gain, TUNE_VOLUME[wanted], 0.05);
  tune = { name: wanted, gain, source: round(wanted, TUNES[wanted], gain) };
}

export function music(name) {
  wanted = name;
  turn();
}

export function volumes(music, sounds) {
  levels.music = music;
  levels.sounds = sounds;
  if (!ctx) return;
  aim(musicBus.gain, loudness(music), 0.03);
  aim(soundBus.gain, loudness(sounds), 0.03);
}

export function duck(level, seconds) {
  if (!ctx) return;
  duckGain.gain.cancelScheduledValues(ctx.currentTime);
  aim(duckGain.gain, level, 0.05);
  aim(duckGain.gain, 1, 0.5, ctx.currentTime + seconds);
}

export function muffle(on) {
  if (!ctx) return;
  aim(muffler.frequency, on ? 500 : OPEN, on ? 0.18 : 0.08);
  aim(airGain.gain, on ? 0.7 : 1, on ? 0.2 : 0.08);
}

// Steers an endless sound. It starts when first heard and stops once silent for a second
export function flow(name, volume, rate, cutoff, pan) {
  if (!ctx) return;
  let f = flows.get(name);
  if (!f) {
    f = { gain: new GainNode(ctx, { gain: 0 }), filter: new BiquadFilterNode(ctx, { type: 'lowpass' }), pan: new StereoPannerNode(ctx), source: null, heard: 0 };
    chain(f.filter, f.gain, f.pan, soundBus);
    flows.set(name, f);
  }
  if (volume > 0) f.heard = ctx.currentTime;
  if (!f.source) {
    if (volume <= 0 || !buffers.has(name)) return;
    f.source = round(name, FLOWS[name], f.filter);
  } else if (ctx.currentTime - f.heard > 1) {
    f.source.stop();
    f.source = null;
    return;
  }
  aim(f.gain.gain, volume, 0.1);
  aim(f.source.playbackRate, rate, 0.15);
  aim(f.filter.frequency, cutoff, 0.1);
  aim(f.pan.pan, pan, 0.15);
}
