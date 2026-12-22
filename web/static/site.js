const $ = (selector, root = document) => root.querySelector(selector);

/* The bar under the header, and a signal lamp in the mark that clears as the page is read. */
const bar = $(".progress i");
const mark = $(".top .mark");
let queued = 0;
function scrolled() {
  queued = 0;
  document.body.classList.toggle("scrolled", scrollY > 24);
  const room = document.documentElement.scrollHeight - innerHeight;
  const read = room > 0 ? Math.min(1, scrollY / room) : 0;
  bar.style.transform = `scaleX(${read})`;
  mark.style.setProperty("--lamp", read > 0.96 ? "#7ee8c7" : read > 0.5 ? "#ffc861" : "#ff7a3d");
}
addEventListener("scroll", () => (queued ||= requestAnimationFrame(scrolled)), { passive: true });
scrolled();

const menu = $(".menu");
addEventListener("click", (event) => {
  if (menu.open && (!menu.contains(event.target) || event.target.closest("a"))) menu.open = false;
});
addEventListener("keydown", (event) => {
  if (event.key !== "Escape" || !menu.open) return;
  menu.open = false;
  $("summary", menu).focus();
});

for (const button of document.querySelectorAll("[data-copy]")) {
  button.addEventListener("click", async () => {
    let done = "Copied";
    try {
      await navigator.clipboard.writeText($(button.dataset.copy).innerText);
    } catch {
      getSelection().selectAllChildren($(button.dataset.copy));
      done = "Selected";
    }
    button.textContent = done;
    setTimeout(() => (button.textContent = "Copy"), 1800);
  });
}
