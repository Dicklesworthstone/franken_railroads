/** Tab lists: one panel shown at a time, arrow keys to move. Without scripts every panel stays visible. */
export function mountTabs(root: HTMLElement) {
  const buttons = [...root.querySelectorAll<HTMLButtonElement>(':scope > [role="tablist"] > [role="tab"]')];
  const panels = [...root.querySelectorAll<HTMLElement>(":scope > .tab-panels > [role='tabpanel']")];
  const list = buttons[0]!.parentElement!;
  function pick(id: string, focus = false) {
    for (const b of buttons) {
      const on = b.dataset.tab === id;
      b.setAttribute("aria-selected", String(on));
      b.tabIndex = on ? 0 : -1;
      if (!on) continue;
      if (focus) b.focus({ preventScroll: true });
      // Keeps the chosen tab in view where the list scrolls sideways, without moving the page.
      const left = b.offsetLeft - list.offsetLeft;
      if (left < list.scrollLeft || left + b.offsetWidth > list.scrollLeft + list.clientWidth) list.scrollTo({ left: left - 16, behavior: "smooth" });
    }
    for (const p of panels) p.hidden = p.dataset.panel !== id;
    root.dispatchEvent(new CustomEvent("pick", { detail: id }));
  }
  list.addEventListener("click", (e) => {
    const b = (e.target as Element).closest<HTMLButtonElement>("[role=tab]");
    if (b) pick(b.dataset.tab!);
  });
  list.addEventListener("keydown", (e) => {
    const i = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const to = { ArrowRight: i + 1, ArrowDown: i + 1, ArrowLeft: i - 1, ArrowUp: i - 1, Home: 0, End: buttons.length - 1 }[(e as KeyboardEvent).key];
    if (i < 0 || to === undefined) return;
    e.preventDefault();
    pick(buttons[(to + buttons.length) % buttons.length]!.dataset.tab!, true);
  });
  pick(buttons[0]!.dataset.tab!);
}
