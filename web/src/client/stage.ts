/** Starts the 3D stage once the page has settled. Without WebGL the picture and its finding stay as printed. */
declare const __STAGE__: { line: string; ground: string; worker: string; tiles: string; kits: string; source: string };

const idle = () =>
  new Promise<void>((next) => {
    const wait = () => ("requestIdleCallback" in window ? requestIdleCallback(() => next(), { timeout: 1500 }) : setTimeout(next, 200));
    if (document.readyState === "complete") wait();
    else addEventListener("load", wait, { once: true });
  });

export default function mount(root: HTMLElement) {
  const wait = root.querySelector<HTMLElement>("[data-wait] span")!;
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const drop = (text: string) => {
    root.classList.add("flat");
    wait.textContent = text;
  };
  if (!document.createElement("canvas").getContext("webgl2") || !("DecompressionStream" in window)) {
    drop("The live version needs WebGL 2");
    return;
  }
  void (async () => {
    try {
      await idle();
      const { start } = await import("../stage/app");
      const { line, ground, worker, tiles, kits, source } = __STAGE__;
      await start(root, { line, ground, worker, tiles: tiles.split(" "), kits, source }, still);
    } catch (error) {
      console.error("The 3D stage did not start", error);
      drop("The 3D view didn’t load. Reloading usually brings it back.");
    }
  })();
}
