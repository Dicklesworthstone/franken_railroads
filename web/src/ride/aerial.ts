/** One draped texture stands in for the hundreds of separately fetched
 * photographs of the previous renderer. No absent tile gets an opaque pixel.
 * Coordinates in the mesh are relative to the ride's origin for precision. */
import * as T from "three/webgpu";
import { tileXY } from "./geo";
import { PHOTOS, type RideTiles } from "./tiles";
import type { Photo } from "./relief";
import type { Route } from "./route";
import type { Coverage } from "./profile";

const SIZE = 2048, LEVEL = 15, TILES = SIZE / 256;
export class Aerial {
  private canvas = new OffscreenCanvas(SIZE, SIZE);
  private pen = this.canvas.getContext("2d", { willReadFrequently: true })!;
  readonly texture = new T.CanvasTexture(this.canvas);
  private downloaded = new Map<string, Photo>();
  private attempted = new Set<string>();
  private revision = -1;
  private lastUpload = -Infinity;
  private x = Infinity;
  private y = Infinity;
  private pixels?: Uint8ClampedArray;
  private fresh = false;
  version = 0;

  constructor(private route: Route, private tiles: RideTiles) {
    this.texture.flipY = false;
    this.texture.colorSpace = T.SRGBColorSpace;
    this.texture.anisotropy = 4;
  }
  private key(z: number, x: number, y: number) { return `${z}/${x}/${y}`; }
  get applied() { return this.revision === this.route.relief.painted; }

  /** For the other routes, stream a few nearby public photographs only once
   * the ground is already on screen. A blocked service needn't hear from us
   * for every level at every distance. */
  private ask(u: number, v: number) {
    const { tiles } = this;
    const request = (z: number, x: number, y: number) => {
      const key = this.key(z, x, y);
      // At most one 3×3 patch and its overview in flight, even on a
      // fast scrub through the whole section. Prefer the latest centre.
      if (this.attempted.has(key) || tiles.signal.aborted || tiles.photos.count.pending >= 10) return;
      this.attempted.add(key);
      void tiles.photos.get(PHOTOS(z, x, y)).then((image) => {
        if (tiles.signal.aborted || !image) return;
        this.downloaded.set(key, { x, y, z, image });
        if (this.downloaded.size > 24) {
          const oldest = this.downloaded.keys().next().value!;
          this.downloaded.delete(oldest);
          // This successful tile can be restored from the shared bank.
          // Keep failures in attempted so they never loop on every frame.
          this.attempted.delete(oldest);
        }
        this.fresh = true;
      });
    };
    if (!this.downloaded.size && this.attempted.size > 1) return;
    const x = Math.floor(u), y = Math.floor(v);
    request(13, x >> 2, y >> 2);
    request(LEVEL, x, y);
    if (!this.downloaded.size) return;
    for (const dx of [-1, 0, 1]) for (const dy of [-1, 0, 1]) request(LEVEL, x + dx, y + dy);
  }

  /** Return true if the texture window moved. The high resolution photographs
   * lie on top of the coarser ones, using each image's actual grid location. */
  update(lon: number, lat: number, streaming: boolean) {
    const local = this.route.relief;
    const [u, v] = tileXY(lon, lat, LEVEL);
    const moved = Math.abs(u - this.x - TILES / 2) > 1.5 || Math.abs(v - this.y - TILES / 2) > 1.5;
    if (moved) {
      this.x = Math.round(u) - TILES / 2;
      this.y = Math.round(v) - TILES / 2;
    }
    const waiting = local.imagery.count.pending;
    if (streaming && !waiting && !this.containsLocal(u, v)) this.ask(u, v);
    if (!moved && !this.fresh && (this.revision === local.painted ||
      (waiting && this.pixels && performance.now() - this.lastUpload < 250))) return false;
    this.fresh = false;
    this.lastUpload = performance.now();
    this.revision = local.painted;
    this.pen.clearRect(0, 0, SIZE, SIZE);
    const photos = [...this.downloaded.values(), ...local.pictures.values()].sort((a, b) => a.z - b.z);
    for (const { x, y, z, image } of photos) {
      const scale = 1 << (LEVEL - z);
      this.pen.drawImage(image, (x * scale - this.x) * 256, (y * scale - this.y) * 256, scale * 256, scale * 256);
    }
    this.pixels = photos.length ? this.pen.getImageData(0, 0, SIZE, SIZE).data : undefined;
    this.texture.needsUpdate = true;
    this.version++;
    return moved;
  }
  /** Average reflected colour for the sky light, not an elevation or
   * measurement of the albedo. Ignore the unpainted part of the atlas. */
  colour() {
    let r = 0, g = 0, b = 0, n = 0;
    const a = this.pixels;
    if (!a) return null;
    for (let i = 0; i < a.length; i += 4 * 541) {
      if (!a[i + 3]) continue;
      r += a[i]!;
      g += a[i + 1]!;
      b += a[i + 2]!;
      n += 255;
    }
    return n ? new T.Color(r / n, g / n, b / n).convertSRGBToLinear() : null;
  }
  private containsLocal(u: number, v: number) {
    for (const photo of this.route.relief.pictures.values()) {
      const k = 1 << (LEVEL - photo.z);
      if (Math.floor(u / k) === photo.x && Math.floor(v / k) === photo.y) return true;
    }
    return false;
  }
  uv(u: number, v: number): [number, number] {
    return [(u * (1 << LEVEL) - this.x) / TILES, (v * (1 << LEVEL) - this.y) / TILES];
  }
  sample(lon: number, lat: number) {
    if (!this.pixels) return null;
    const [u, v] = this.uv(...tileXY(lon, lat, 0));
    if (!(u >= 0 && u < 1 && v >= 0 && v < 1)) return null;
    const at = (Math.floor(v * SIZE) * SIZE + Math.floor(u * SIZE)) * 4;
    return this.pixels[at + 3] ? [this.pixels[at]!, this.pixels[at + 1]!, this.pixels[at + 2]!] as const : null;
  }
  coverage(lon: number, lat: number): Coverage {
    // Only the actual pixel at the camera subject bears on this reading.
    if (this.sample(lon, lat)) return "available";
    return this.tiles.photos.count.pending || this.route.relief.imagery.count.pending ? "loading" : "unavailable";
  }
}
