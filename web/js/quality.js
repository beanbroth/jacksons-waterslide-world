const MOST_PIXELS = 2;

// Real pixels drawn per CSS pixel
export function ratio() {
  return Math.min(devicePixelRatio || 1, MOST_PIXELS);
}

// Called every frame with its length in seconds. True when `ratio` has changed and the canvas needs fitting again
export function measure(_dt) {
  return false;
}
