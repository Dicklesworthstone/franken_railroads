/** The standalone edition reads these exact fragments once, during startup. */
export const trainViews = [
  "#motion", "#coupled", "#distributed", "#brakes", "#slide", "#suspension", "#crosslevel",
  "#separation", "#geared", "#axles", "#mojave", "#freight", "#sheet", "#work",
];
export const networkPath = "/simulator/";
export const trainPath = "/simulator/train/";

/** This only runs on the network page. In particular, #ride belongs to its map history. */
export function trainTarget({ pathname, search, hash }: Pick<Location, "pathname" | "hash" | "search">) {
  const map = pathname === networkPath || pathname === networkPath + "index.html" || pathname === networkPath.slice(0, -1);
  return map && trainViews.includes(hash) ? trainPath + search + hash : null;
}

/** Re-enter the original viewer on a new named view or a return to the default.
 * Reload retains this history entry. A fresh load has no hashchange to replay. */
export const viewerNavigation = `<script>(()=>{const initial=location.hash,views=${JSON.stringify(trainViews)};addEventListener("hashchange",()=>{const next=location.hash;if(next!==initial&&(!next||views.includes(next)))location.reload()})})()</script>`;
