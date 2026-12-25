import { icon } from './icons.js';

export function el(tag, className, ...children) {
  const element = document.createElement(tag);
  if (className) element.className = className;
  element.append(...children.filter(child => child != null));
  return element;
}

export function button(className, act, ...children) {
  const element = el('button', 'btn ' + className, ...children);
  element.type = 'button';
  element.addEventListener('click', act);
  return element;
}

export function iconButton(className, name, label, act) {
  const element = button('icon-btn ' + className, act, icon(name));
  element.setAttribute('aria-label', label);
  return element;
}

// Drawn by tools/art.mjs
export function logo() {
  const element = el('img', 'logo in-pop');
  Object.assign(element, { src: 'art/logo.webp', alt: "Jackson's Waterslide World", width: 1080, height: 701, draggable: false });
  return element;
}

export const lights = () => el('div', 'lights');

export const star = className => el('i', 'star ' + (className ?? ''));

// Changes the text only when it differs, so a frame that changes nothing touches nothing
export function write(element, text) {
  if (element.shown === text) return false;
  element.shown = text;
  element.textContent = text;
  return true;
}
