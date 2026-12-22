/** The two hashes near the top of the page: one recorded from the native program, one made here. */
import { command } from "./engine";
import { sha, whenSeen } from "./util";

export default function mount(root: HTMLElement) {
  const got = root.querySelector<HTMLElement>("[data-got]")!;
  whenSeen(root, async () => {
    got.textContent = "running";
    try {
      const hash = await sha((await command(["run-physical", "--card", "shortline/v1", "--seed", "7"])).out);
      got.textContent = hash.slice(0, 32);
      root.dataset.twin = hash === root.dataset.want ? "same" : "differs";
    } catch (error) {
      console.error(error);
      got.textContent = "didn’t load";
    }
  });
}
