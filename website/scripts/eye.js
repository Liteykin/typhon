// The eye. All pictures of it come from `eye.svg`, which `eye.py` has printed.

import { Coil } from "./coil.js";
import { eased, move, near, onColors, still, watch } from "./motion.js";

const TURNS = 64;
const STEPS = 160;
const SIZE = 1000;
const BY_DAY = 0.046, AT_NIGHT = 0.07; // half the width of the pupil

/** How thick the line is at each step. The file has its outer edge first, and then the inner one on the way back. */
function widths(text) {
  const moves = text.match(/ d="([^"]+)"/)[1].match(/-?\d+/g).map(Number);
  const count = moves.length / 4, far = [];
  let x = 0, y = 0;
  for (let i = 0; i < 2 * count; i++) {
    x += moves[2 * i];
    y += moves[2 * i + 1];
    const angle = Math.PI - 2 * Math.PI * (i < count ? i : 2 * count - 1 - i) / STEPS;
    far.push(x * Math.cos(angle) + y * Math.sin(angle));
  }
  return Float32Array.from({ length: count }, (_, i) => (far[i] - far[2 * count - 1 - i]) * TURNS / SIZE);
}

let line;

/** Puts the living eye in the place of the picture, and returns it. */
export async function open(figure) {
  line ??= fetch(figure.querySelector("img").src).then((answer) => answer.text()).then(widths);
  const found = await line, canvas = document.createElement("canvas");
  const eye = new Eye(canvas, found);
  const { alt } = figure.querySelector("img");
  if (alt) {
    canvas.setAttribute("role", "img");
    canvas.setAttribute("aria-label", alt);
  }
  figure.append(canvas);
  figure.classList.add("alive");
  // If the browser takes the graphics away, the picture comes back.
  canvas.addEventListener("webglcontextlost", () => {
    figure.classList.remove("alive");
    canvas.remove();
  });
  return eye;
}

class Eye extends Coil {
  constructor(canvas, line) {
    super(canvas, line, TURNS);
    this.goal = [0, 0];
    this.wind = 0; // how fast the storm turns
    this.rest = 0; // seconds until the storm has calmed down
    this.pupil = this.wide = AT_NIGHT;
    this.seen = false;
    watch(canvas, (seen) => {
      this.seen = seen;
      if (seen) this.wake();
    });
    addEventListener("resize", () => this.wake(0));
    onColors(() => this.wake());
    if (!still.matches) {
      addEventListener("pointermove", (event) => this.look(event.clientX, event.clientY), { passive: true });
      addEventListener("scroll", () => this.wake(), { passive: true });
    }
  }

  look(x, y) {
    if (!this.seen) return;
    const box = this.canvas.getBoundingClientRect(), half = box.width / 2;
    const dx = (x - box.left - half) / half, dy = (y - box.top - half) / half;
    const far = Math.hypot(dx, dy), reach = 0.06 * Math.min(far / 0.9, 1) / Math.max(far, 0.001);
    this.goal = [dx * reach, dy * reach];
    // Something close gets its full attention.
    this.near = Math.max(1 - far / 0.45, 0);
    this.wake();
  }

  wake(seconds = 9) {
    this.rest = Math.max(this.rest, seconds);
    if (this.awake) return;
    this.awake = true;
    move((passed) => this.awake = this.live(passed));
  }

  live(passed) {
    const dark = getComputedStyle(this.canvas).getPropertyValue("--night").trim() === "1";
    const wide = (dark ? AT_NIGHT : BY_DAY) + 0.03 * (this.near ?? 0);
    const calm = still.matches;
    this.rest -= passed;
    this.wind = near(this.wind, this.rest > 2 && !calm ? 0.09 : 0, 0.8, passed);
    this.spin += this.wind * passed;
    this.pupil = calm ? wide : near(this.pupil, wide, 5, passed);
    this.gaze = this.gaze.map((value, i) => near(value, this.goal[i], 7, passed));
    if (this.winding) this.winding(passed);
    this.draw();
    return this.seen && (this.rest > 0 || !!this.winding);
  }

  /** The line comes in from its end and winds up, until it arrives in the middle. */
  windUp(seconds) {
    let time = 0;
    this.drawn = [TURNS, TURNS];
    this.winding = (passed) => {
      time += passed;
      const part = Math.min(time / seconds, 1);
      this.drawn = [TURNS * (1 - eased(part)), TURNS + 1];
      if (part === 1) this.winding = null;
    };
    this.wake();
  }

  /** The line grows from the middle, as fast as the program computed it, also where the browser drops frames. */
  replay(seconds, tell) {
    const start = performance.now();
    this.winding = () => {
      const part = Math.min((performance.now() - start) / 1000 / seconds, 1);
      this.drawn = [0, part === 1 ? TURNS + 1 : TURNS * part];
      tell(part);
      if (part === 1) this.winding = null;
    };
    this.wake();
  }
}
