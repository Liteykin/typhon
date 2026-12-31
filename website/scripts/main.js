import { show } from "./bytes.js";
import { open } from "./eye.js";
import { drawLines } from "./lines.js";
import { still, watch } from "./motion.js";

async function hero(figure) {
  const eye = await open(figure);
  if (!still.matches) eye.windUp(1.8);
}

async function race(both) {
  const figures = [...both.querySelectorAll("figure")], replay = document.querySelector(".replay");
  const eyes = await Promise.all(figures.map((figure) => open(figure.querySelector(".eye"))));
  const start = () => figures.forEach((figure, i) => {
    const seconds = Number(figure.dataset.seconds), time = figure.querySelector(".time");
    eyes[i].replay(seconds, (part) => time.textContent = (seconds * part).toFixed(2));
  });
  replay.hidden = false;
  replay.querySelector("button").addEventListener("click", start);
  if (still.matches) return;
  let started = false;
  watch(figures[1].querySelector(".eye"), (seen) => {
    if (seen && !started) start();
    started ||= seen;
  }, "-30%");
}

async function copying(command) {
  const button = command.querySelector("button"), line = command.querySelector("code");
  button.hidden = false;
  button.addEventListener("click", async () => {
    await navigator.clipboard.writeText(line.textContent);
    button.textContent = "Copied";
    setTimeout(() => button.textContent = "Copy", 2000);
  });
}

// The page for wrong addresses has only the first of these.
const PARTS = { ".hero .eye": hero, ".race": race, ".bytes": show, ".command": copying };

drawLines();
for (const [place, start] of Object.entries(PARTS)) {
  // If something is missing in this browser, the pictures of the page stay as they are.
  for (const found of document.querySelectorAll(place)) start(found).catch(console.warn);
}
