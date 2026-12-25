import { FONT, flat } from './sticker.js';

const font = new FontFace(FONT.replaceAll('"', ''), 'url(../fonts/display.woff2)');
const ready = font.load().then(() => self.fonts.add(font));

self.onmessage = async ({ data: { words, scale } }) => {
  await ready;
  for (const word of words) {
    const bitmap = flat(...word, scale).transferToImageBitmap();
    self.postMessage({ word, scale, bitmap }, [bitmap]);
  }
};
