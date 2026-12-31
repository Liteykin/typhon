// A whole program, byte for byte. The file comes compressed, exactly as `typhon build` has made it.

import { Coil } from "./coil.js";
import { eased, move, still, watch } from "./motion.js";

const TURNS = 44;
// The parts of the file in their order. The page says where each of them begins.
const KINDS = [
  "the header, which says how to load the rest",
  "machine code",
  "calls of the system’s library, constants and tables",
  "empty",
  "addresses that are filled in at the start",
  "empty",
  "names, and a signature that macOS asks for",
];

export async function show(figure) {
  const answer = await fetch("hello.gz");
  const file = answer.body.pipeThrough(new DecompressionStream("gzip"));
  const bytes = new Uint8Array(await new Response(file).arrayBuffer());
  const canvas = figure.querySelector("canvas"), told = figure.querySelector(".told");
  const coil = new Coil(canvas, Float32Array.from(bytes, (byte) => byte / 255), TURNS, { eye: false });
  const turn = (byte) => TURNS * Math.sqrt(byte / bytes.length);
  const parts = figure.dataset.parts.split(" ").map(Number);
  coil.lit = parts.slice(1, 3).map(turn);
  figure.classList.add("alive");
  canvas.addEventListener("webglcontextlost", () => figure.classList.remove("alive"));

  let seen = false, wound = still.matches;
  if (!wound) coil.drawn = [TURNS, TURNS];
  const draw = () => {
    if (seen) coil.draw();
    return false;
  };
  const again = () => move(draw);
  addEventListener("resize", again);
  // The page fades from one set of colors to the other.
  document.documentElement.addEventListener("transitionrun", () => {
    const end = performance.now() + 800;
    move(() => draw() || (seen && performance.now() < end));
  });
  watch(figure, (now) => {
    seen = now;
    if (!seen) return;
    if (wound) return again();
    wound = true;
    let time = 0;
    move((passed) => {
      time += passed;
      const part = Math.min(time / 2.4, 1);
      coil.drawn = [TURNS * (1 - eased(part)), TURNS + 1];
      draw();
      return part < 1;
    });
  }, "-25%");

  canvas.addEventListener("pointermove", (event) => {
    const box = canvas.getBoundingClientRect(), half = box.width / 2;
    const x = (event.clientX - box.left - half) / half, y = (event.clientY - box.top - half) / half;
    const byte = Math.floor(Math.hypot(x, y) ** 2 * bytes.length);
    if (byte >= bytes.length) return told.replaceChildren();
    const kind = KINDS[parts.findLastIndex((start) => start <= byte)];
    const hex = [...bytes.subarray(byte, byte + 8)].map((each) => each.toString(16).padStart(2, "0")).join(" ");
    const code = document.createElement("code");
    code.textContent = hex;
    told.replaceChildren(`Byte ${byte.toLocaleString("en")}: ${kind}`, code);
  });
  canvas.addEventListener("pointerleave", () => told.replaceChildren());
}
