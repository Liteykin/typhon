// Lines and bars are drawn when they come into view. The text around them stands still and can be read at once.

import { still, watch } from "./motion.js";

export function drawLines() {
  if (still.matches) return;
  for (const figure of document.querySelectorAll(".message, .cost tr, .speed tr")) {
    figure.classList.add("waiting");
    watch(figure, (seen) => {
      if (seen) figure.classList.remove("waiting");
    }, "0px 0px -4%");
  }
}
