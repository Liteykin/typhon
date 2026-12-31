// What moves on the page: only while it can be seen, and only for people who want that.

export const still = matchMedia("(prefers-reduced-motion: reduce)");

const moving = new Set();
let last = 0;

function frame(now) {
  // After a pause, such as another tab in front, things go on where they were.
  const passed = Math.min((now - last) / 1000, 0.05);
  last = now;
  for (const each of moving) if (!each(passed)) moving.delete(each);
  if (moving.size) requestAnimationFrame(frame);
}

/** Calls `step` with the seconds since the last frame, until it returns false. */
export function move(step) {
  if (!moving.size) {
    last = performance.now();
    requestAnimationFrame(frame);
  }
  moving.add(step);
}

/** Tells `changed` whether the element is on the screen, whenever that changes. */
export function watch(element, changed, margin = "0px") {
  new IntersectionObserver((entries) => changed(entries.at(-1).isIntersecting), { rootMargin: margin }).observe(element);
}

/** Calls `changed` when the page goes from one set of colors to the other. */
export function onColors(changed) {
  new MutationObserver(changed).observe(document.documentElement, { attributeFilter: ["data-theme"] });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", changed);
}

/** Goes from `value` a part of the way to `goal`, equally fast at any number of frames. */
export function near(value, goal, speed, passed) {
  return goal + (value - goal) * Math.exp(-speed * passed);
}

export function eased(part) {
  return part < 0.5 ? 4 * part ** 3 : 1 - (2 - 2 * part) ** 3 / 2;
}
