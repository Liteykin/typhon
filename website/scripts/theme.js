// Runs before the page is drawn, so that it never shows the wrong colors first.

const root = document.documentElement;
const dark = matchMedia("(prefers-color-scheme: dark)");

try {
  if (localStorage.typhonTheme) root.dataset.theme = localStorage.typhonTheme;
} catch {
  // A browser that keeps nothing follows the system.
}

document.addEventListener("DOMContentLoaded", () => {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "light";
  button.title = "Light or dark";
  button.setAttribute("aria-label", "Dark colors");
  const isDark = () => root.dataset.theme ? root.dataset.theme === "dark" : dark.matches;
  const tell = () => button.setAttribute("aria-pressed", isDark());
  button.addEventListener("click", () => {
    const theme = isDark() ? "light" : "dark";
    root.dataset.theme = theme;
    try {
      localStorage.typhonTheme = theme;
    } catch {
      // It lasts until the page is left.
    }
    tell();
  });
  dark.addEventListener("change", tell);
  tell();
  document.querySelector("header nav").append(button);
});
