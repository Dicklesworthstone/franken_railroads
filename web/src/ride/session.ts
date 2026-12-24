/** A single trip owns its loads, controls and renderer, starting before the 3D module is imported. */
export type Phase = "opening" | "showing" | "failed" | "closed";

/** Submit up to eight representative meshes at a time. Fallback rendering
 * may begin only once every compiler has restored the mesh it borrowed. */
export async function compileLayouts<M extends { frustumCulled: boolean }>(
  layouts: ReadonlyMap<string, M>, signal: AbortSignal, submit: (mesh: M) => Promise<unknown>,
) {
  const next = layouts.values();
  const compile = async () => {
    for (const mesh of next) {
      signal.throwIfAborted();
      const cull = mesh.frustumCulled;
      try {
        // The first chunk with this layout may lie behind the camera.
        mesh.frustumCulled = false;
        await submit(mesh);
      } finally {
        mesh.frustumCulled = cull;
      }
    }
  };
  // Promise.all would reject while siblings can still change the scene.
  const jobs = await Promise.allSettled(Array.from({ length: Math.min(8, layouts.size) }, compile));
  signal.throwIfAborted();
  for (const job of jobs) if (job.status === "rejected") throw job.reason;
}

/** A ride can look back over the approach, including when the engine has already arrived
 * and the rear is still clearing. Never extrapolate beyond the route loaded for this view. */
export function rideWindow(t: number, departure: number, mm: number, pace: number, ahead: number) {
  const head = Math.min(mm, Math.max(0, (t - departure) * pace));
  const first = departure + Math.max(0, head - 2_000_000) / pace;
  const last = Math.max(t, departure + Math.min(mm, head + ahead) / pace);
  return {
    first, last,
    time: (fraction: number) => first + (last - first) * Math.max(0, Math.min(1, fraction)),
    fraction: (at: number) => (at - first) / (last - first),
  };
}

/** Never pop the preceding page when the browser already traversed history. */
export function returnToMap(back: boolean, ownsEntry: boolean, wasPlaying: boolean,
  pop: () => void, play: (on: boolean) => void, focus: () => void) {
  if (!back && ownsEntry) pop();
  if (wasPlaying) play(true);
  focus();
}

export class RideSession {
  private readonly work = new AbortController();
  private readonly resources: (() => void)[] = [];
  readonly signal = this.work.signal;
  phase: Phase = "opening";
  constructor(
    private change: (phase: Phase, reason?: unknown) => void,
    private leave: (back: boolean) => void,
  ) {}

  /** Also disposes items obtained after cancellation (e.g. an adapter still initializing). */
  own(dispose: () => void) {
    if (this.signal.aborted) dispose();
    else this.resources.push(dispose);
  }
  private stop() {
    this.work.abort();
    // Stop requests and input first. Geometries and textures go before their renderer.
    while (this.resources.length) {
      try {
        this.resources.pop()!();
      } catch (reason) {
        console.error("3D view cleanup", reason);
      }
    }
  }
  async start(boot: (session: RideSession) => Promise<void>) {
    try {
      if (!this.signal.aborted) await boot(this);
    } catch (error) {
      this.fail(error);
    }
  }
  showing() {
    if (this.phase !== "opening") return;
    this.phase = "showing";
    this.change(this.phase);
  }
  /** A submitted frame may still be compiling. Keep the original trip clock
   * until its commands have finished and leave Escape/Back usable throughout. */
  async firstPicture(draw: Promise<unknown>, unlock: () => void) {
    try {
      await draw;
      if (this.phase !== "opening") return;
      this.showing();
      unlock();
    } catch (error) {
      this.fail(error);
    }
  }
  fail(reason: unknown) {
    if (this.signal.aborted) return;
    this.phase = "failed";
    this.stop();
    this.change(this.phase, reason);
  }
  close(back = false) {
    if (this.phase === "closed") return;
    this.phase = "closed";
    this.stop();
    this.change(this.phase);
    this.leave(back);
  }
}

/** Resolve the return control when the dialog closes. The map can disable
 * the original action while a trip is open. The browser owns the back stack. */
export class Boarding {
  private active?: RideSession;
  private returning = false;
  private next?: () => void;
  private serial = 0;

  constructor(private readonly dialog: HTMLDialogElement, private play: (on: boolean) => void) {
    this.clearOrphan();
    const historyChanged = () => {
      if (this.active && (location.hash !== "#ride" || history.state?.ride !== this.serial)) this.active.close(true);
      if (this.active) return;
      this.clearOrphan();
      this.returning = false;
      const next = this.next;
      this.next = undefined;
      next?.();
    };
    addEventListener("popstate", historyChanged);
    addEventListener("hashchange", historyChanged);
    dialog.addEventListener("cancel", (e) => {
      e.preventDefault();
      this.active?.close();
    });
    dialog.addEventListener("click", (e) => {
      if (e.target instanceof Element && e.target.closest('[data-r="close"]')) this.active?.close();
    });
  }

  private clearOrphan() {
    // A reload or Forward has no associated trip. It must not look like an open ride.
    if (location.hash === "#ride") history.replaceState(null, "", location.pathname + location.search);
  }

  board(
    returnTarget: () => HTMLElement,
    playing: boolean,
    title: string,
    boot: (session: RideSession, host: HTMLElement) => Promise<void>,
  ) {
    if (this.active) return;
    if (this.returning && location.hash === "#ride") {
      this.next = () => this.board(returnTarget, playing, title, boot);
      return;
    }
    const d = this.dialog;
    const host = document.createElement("div");
    const pending = (message: string, error = false) => {
      host.innerHTML = `<div class="rd ${error ? "rd-failed" : "rd-loading"}">
        <div class="rd-top"><strong class="rd-title"></strong><button type="button" class="rd-close" data-r="close" autofocus>Back to the map</button></div>
        <p class="rd-wait" role="status"></p></div>`;
      host.querySelector(".rd-title")!.textContent = title;
      host.querySelector(".rd-wait")!.textContent = message;
    };
    const session = new RideSession((phase, reason) => {
      d.dataset.state = phase;
      if (phase !== "failed") return;
      const why = reason instanceof Error ? reason.message : String(reason);
      pending(`Couldn't show this train. ${why} Return to the map to try again.`, true);
      host.querySelector("button")!.focus({ preventScroll: true });
    }, (back) => {
      if (this.active !== session) return;
      this.active = undefined;
      document.documentElement.classList.remove("nt-riding");
      d.close();
      d.hidden = true;
      d.replaceChildren();
      returnToMap(back, location.hash === "#ride" && history.state?.ride === this.serial, playing, () => {
        this.returning = true;
        history.back();
      }, this.play, () => {
        const target = returnTarget();
        if (document.activeElement !== target) target.focus({ preventScroll: true });
      });
    });
    this.active = session;
    this.play(false);
    pending("Opening the 3D view…");
    d.replaceChildren(host);
    d.setAttribute("aria-label", title);
    d.dataset.state = "opening";
    d.hidden = false;
    d.showModal();
    document.documentElement.classList.add("nt-riding");
    history.pushState({ ride: ++this.serial }, "", "#ride");
    void session.start((current) => boot(current, host));
  }
}
