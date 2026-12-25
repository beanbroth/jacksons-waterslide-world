// Files in web/models, written by tools/pack.sh
const PACKS = [
  'basics',
  'city',
  'stage',
  'seasons',
  'props',
];

// Every pack end to end, as Library::read in src/render/library.rs takes them
export async function models() {
  const packs = await Promise.all(PACKS.map(async name => {
    const url = new URL(`../models/${name}.bin`, import.meta.url);
    const response = await fetch(url);
    if (!response.ok) throw new Error(`${url} ${response.status}`);
    return new Uint8Array(await response.arrayBuffer());
  }));
  const all = new Uint8Array(packs.reduce((size, pack) => size + pack.length, 0));
  let at = 0;
  for (const pack of packs) {
    all.set(pack, at);
    at += pack.length;
  }
  return all;
}
