import { icon } from './icons.js';

// el('div', 'row wide', child, 'text', ...)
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

export const star = className => el('i', 'star ' + (className ?? ''));

// Changes the text only when it differs, so a frame that changes nothing touches nothing
export function write(element, text) {
  if (element.shown === text) return false;
  element.shown = text;
  element.textContent = text;
  return true;
}
