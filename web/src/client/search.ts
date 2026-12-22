/** The search box: questions, figures, 3D experiments and README sections. Opens with / or Ctrl K. */
type Row = [text: string, group: string, href: string];

export function mountSearch() {
  const dialog = document.querySelector<HTMLDialogElement>("#find");
  if (!dialog) return;
  const rows = JSON.parse(document.querySelector("#find-rows")!.textContent!) as Row[];
  const input = dialog.querySelector("input")!, list = dialog.querySelector("ul")!, none = dialog.querySelector<HTMLElement>(".find-none")!;
  let at = 0;
  const links = () => [...list.querySelectorAll("a")];
  const mark = () => {
    links().forEach((a, i) => a.classList.toggle("on", i === at));
    links()[at]?.scrollIntoView({ block: "nearest" });
  };
  function render() {
    // Word endings are dropped so that "brake" finds "braking".
    const words = input.value.toLowerCase().split(/\s+/).filter(Boolean).map((w) => (w.length > 4 ? w.replace(/(ing|es|ed|e|s)$/, "") : w));
    const hits = rows
      .map((row) => ({ row, text: `${row[0]} ${row[1]}`.toLowerCase() }))
      .filter(({ text }) => words.every((w) => text.includes(w)))
      .slice(0, words.length ? 40 : 14);
    list.replaceChildren(
      ...hits.map(({ row: [text, group, href] }) => {
        const li = document.createElement("li"), a = document.createElement("a"), b = document.createElement("b"), small = document.createElement("small");
        a.href = href;
        b.textContent = text;
        small.textContent = group;
        a.append(b, small);
        li.append(a);
        return li;
      }),
    );
    none.hidden = hits.length > 0;
    at = 0;
    mark();
  }
  const open = () => {
    if (dialog.open) return;
    input.value = "";
    render();
    dialog.showModal();
    input.focus();
  };
  for (const b of document.querySelectorAll("[data-find]")) b.addEventListener("click", open);
  addEventListener("keydown", (e) => {
    const typing = (e.target as Element).closest?.("input:not([type=range]),textarea,select,[contenteditable]");
    if ((e.key === "/" && !typing && !e.metaKey && !e.ctrlKey && !e.altKey) || (e.key.toLowerCase() === "k" && (e.metaKey || e.ctrlKey))) {
      e.preventDefault();
      open();
    }
  });
  input.addEventListener("input", render);
  input.addEventListener("keydown", (e) => {
    const n = links().length;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      at = n ? (at + (e.key === "ArrowDown" ? 1 : n - 1)) % n : 0;
      mark();
    } else if (e.key === "Enter") {
      e.preventDefault();
      links()[at]?.click();
    } else if (e.key === "Escape") {
      // A search field would only clear itself on the first press.
      e.preventDefault();
      dialog.close();
    }
  });
  list.addEventListener("click", (e) => {
    if ((e.target as Element).closest("a")) dialog.close();
  });
  // A click on the backdrop lands on the dialog itself.
  dialog.addEventListener("click", (e) => {
    if (e.target === dialog) dialog.close();
  });
}
