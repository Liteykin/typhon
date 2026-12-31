// Runs before the page is drawn, so that it never shows the wrong colors first. Without it, the buttons stay hidden.

const root = document.documentElement;
let kept = {};
try {
  kept = localStorage;
} catch {
  // This browser keeps nothing, so the choice lasts until the page is left.
}
if (kept.typhonTheme) root.dataset.theme = kept.typhonTheme;

document.addEventListener("DOMContentLoaded", () => {
  for (const button of document.querySelectorAll("button")) button.hidden = false;

  document.querySelector(".theme").addEventListener("click", () => {
    const now = root.dataset.theme ?? (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light");
    root.dataset.theme = kept.typhonTheme = now === "dark" ? "light" : "dark";
  });

  for (const button of document.querySelectorAll(".copy")) {
    button.addEventListener("click", async () => {
      await navigator.clipboard.writeText(button.nextElementSibling.textContent);
      button.textContent = "Copied";
      setTimeout(() => button.textContent = "Copy", 2000);
    });
  }
});
