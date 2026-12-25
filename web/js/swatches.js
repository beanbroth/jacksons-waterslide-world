export const SWATCHES = [
  0xffffff, 0xb9bec9, 0x26252d, 0x8a5a3c, 0xff4d47, 0xff8a2b, 0xffd23f, 0xa6e03a,
  0x2fc05c, 0x18c5b5, 0x4fc3ff, 0x2f6bff, 0x8b5cff, 0xff6fb5, 0xffd9b8,
];
export const SKINS = [
  0xffcf3f, 0xffe3cc, 0xf8c9a0, 0xe8ab7a, 0xc98553, 0xa0633a, 0x74452a, 0x4a2c1d,
  0xffffff, 0xff8f8a, 0xffa94d, 0x8fe36b, 0x4fd8c4, 0x6cc4ff, 0xb79bff, 0xff9fd0, 0x9aa3b2,
];

const SHADE = 0.7;

// '#rrggbb' to its number
export const hex = text => parseInt(text.slice(1), 16);

export function lip(color) {
  const [r, g, b] = [color >> 16, color >> 8 & 255, color & 255].map(c => Math.round(c * SHADE));
  return `rgb(${r} ${g} ${b})`;
}
