/**
 * The national map: every link of the federal network drawn by WebGL2 as quads, one per straight piece, coloured by a
 * texture with one texel per link. Close in, each 200 km tile's full shapes replace the thinned ones. Trains and
 * routes are drawn over the network as strokes with their own colours.
 */
import type { Network, Tile } from "./data";
import { verified, type ReliefIndex } from "../ride/relief";

/** The overview is already projected to map metres. Interpolate pixel centres
 * from one full-screen triangle; the map and the strokes use the same view. */
const BACK = `#version 300 es
precision highp float;
uniform vec4 frame;
out vec2 uv;
void main() {
  vec2 p = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.);
  gl_Position = vec4(p, 0., 1.);
  uv = frame.xy + p * frame.zw;
}`;
const SHADE = `#version 300 es
precision highp float;
in vec2 uv;
uniform sampler2D land;
uniform float strength;
out vec4 ink;
void main() {
  float value = texture(land, uv).r;
  float ok = float(all(greaterThanEqual(uv, vec2(0.))) && all(lessThanEqual(uv, vec2(1.))));
  vec3 base = vec3(.027, .035, .047);
  vec3 mountains = vec3(.155, .225, .232) * value + vec3(.16, .13, .08) * smoothstep(.48, .92, value);
  ink = vec4(base + mountains * ok * strength, 1.);
}`;

export function textureFrame({ x, y, scale }: View, width: number, height: number, p: ReliefIndex["overview"]) {
  return [(x - p.west) / p.width, (p.north - y) / p.height, width / (2 * scale * p.width), -height / (2 * scale * p.height)] as const;
}

const VERTEX = `#version 300 es
precision highp float;
precision highp int;
layout(location=0) in vec2 a0;
layout(location=1) in vec2 a1;
layout(location=2) in uint link;
layout(location=3) in vec4 tint;
uniform vec2 centre;
uniform float scale;
uniform vec2 size;
uniform int mode;
uniform highp usampler2D hidden;
uniform sampler2D style;
uniform float boost;
out vec4 colour;
out float across;
out float halfWidth;
const vec2 corner[6] = vec2[6](vec2(0,-1), vec2(1,-1), vec2(1,1), vec2(0,-1), vec2(1,1), vec2(0,1));
void main() {
  vec4 look;
  float width;
  if (mode == 2) {
    look = vec4(tint.rgb, 1.0);
    width = tint.a * 16.0;
  } else {
    ivec2 at = ivec2(int(link % 512u), int(link / 512u));
    look = texelFetch(style, at, 0);
    width = look.a * 16.0 * boost;
    if (mode == 0 && texelFetch(hidden, at, 0).r != 0u) width = 0.0;
    look.a = 1.0;
  }
  vec2 p0 = (a0 - centre) * scale, p1 = (a1 - centre) * scale;
  vec2 d = p1 - p0;
  float len = length(d);
  vec2 along = len > 0.0 ? d / len : vec2(1, 0);
  vec2 side = vec2(-along.y, along.x);
  vec2 c = corner[gl_VertexID];
  float w = width <= 0.0 ? 0.0 : max(width, 0.75) * 0.5 + 0.75;
  vec2 p = mix(p0, p1, c.x) + along * (c.x * 2.0 - 1.0) * w * 0.5 + side * c.y * w;
  gl_Position = vec4(p * 2.0 / size, 0, 1);
  colour = look;
  across = c.y * w;
  halfWidth = width <= 0.0 ? 0.0 : max(width, 0.75) * 0.5;
}`;
const FRAGMENT = `#version 300 es
precision highp float;
in vec4 colour;
in float across;
in float halfWidth;
out vec4 ink;
void main() {
  float edge = clamp(halfWidth + 0.5 - abs(across), 0.0, 1.0);
  float thin = min(halfWidth * 2.0, 1.0);
  ink = vec4(colour.rgb, colour.a * edge * thin);
  if (ink.a <= 0.0) discard;
}`;

interface Batch {
  vao: WebGLVertexArrayObject;
  buffer: WebGLBuffer;
  count: number;
}

export interface View {
  x: number;
  y: number;
  /** Pixels per metre. */
  scale: number;
}

/** A side panel takes width from the map. A sheet takes height, even when
 * the same panel is almost as wide as the entire phone. Coordinates are
 * relative to the canvas, in CSS pixels. */
export function mapArea(width: number, height: number, top: number, bottom: number, left = 0, right = width) {
  // During a resize the controls can transiently occupy all the available space.
  const x0 = right - left > 24 ? left + 12 : 0, x1 = right - left > 24 ? right - 12 : width;
  const y0 = bottom - top > 16 ? top + 8 : 0, y1 = bottom - top > 16 ? bottom - 8 : height;
  return { width: x1 - x0, height: y1 - y0, cx: (x0 + x1) / 2, cy: (y0 + y1) / 2 };
}

export function fitCountry(width: number, height: number, area: ReturnType<typeof mapArea>, [x0, y0, x1, y1]: Network["lower48"]): View {
  const scale = Math.min(area.width * .97 / (x1 - x0), area.height * .97 / (y1 - y0));
  return { scale, x: (x0 + x1) / 2 - (area.cx - width / 2) / scale, y: (y0 + y1) / 2 + (area.cy - height / 2) / scale };
}

/** Keep the label and the physical length in agreement, even at street scale. */
export function mapScale(scale: number, pixels: number) {
  const limit = pixels / (1609.344 * scale);
  const power = 10 ** Math.floor(Math.log10(limit));
  const miles = Number(((limit >= power * 5 ? 5 : limit >= power * 2 ? 2 : 1) * power).toPrecision(1));
  return { miles, width: miles * 1609.344 * scale };
}

export class NationalMap {
  readonly gl: WebGL2RenderingContext;
  private program: WebGLProgram;
  private where: Record<string, WebGLUniformLocation>;
  private overview: Batch;
  private detail = new Map<string, Batch>();
  private strokes: Batch;
  private styleTex: WebGLTexture;
  private hiddenTex: WebGLTexture;
  private hiddenBits: Uint8Array;
  private rows: number;
  readonly view: View = { x: 0, y: 0, scale: 1 };
  width = 1;
  height = 1;
  private dpr = 1;
  private dirty = false;
  private backdrop?: () => void;

  async hills({ base, overview }: ReliefIndex) {
    const bytes = await verified({ url: `${base}/hills.png`, sha256: overview.sha256 }, new AbortController().signal);
    const image = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
    const gl = this.gl;
    const program = link(gl, BACK, SHADE), texture = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
    image.close();
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    const frame = gl.getUniformLocation(program, "frame"), strength = gl.getUniformLocation(program, "strength");
    this.backdrop = () => {
      gl.bindVertexArray(null);
      gl.useProgram(program);
      gl.uniform4f(frame, ...textureFrame(this.view, this.width, this.height, overview));
      gl.uniform1f(strength, Math.min(1, Math.max(.28, 1 / (this.view.scale * 200))));
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    };
    this.redraw();
  }
  /** Full shapes of the links whose tiles are loaded, in metres: link → [x, y, x, y, ...]. */
  readonly shapes = new Map<number, Int32Array>();
  /** Thinned shapes from the network file, in metres. Built once. */
  readonly starts: Uint32Array;
  readonly points: Float32Array;
  onDraw: (() => void) | null = null;

  constructor(
    readonly canvas: HTMLCanvasElement,
    readonly net: Network,
  ) {
    const gl = canvas.getContext("webgl2", { antialias: true, alpha: false, powerPreference: "high-performance" });
    if (!gl) throw Error("This browser has no WebGL2.");
    this.gl = gl;
    this.program = link(gl, VERTEX, FRAGMENT);
    this.where = Object.fromEntries(
      ["centre", "scale", "size", "mode", "hidden", "style", "boost"].map((n) => [n, gl.getUniformLocation(this.program, n)!]),
    );
    this.rows = Math.ceil(net.links / 512);
    this.styleTex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, this.styleTex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, 512, this.rows);
    this.hiddenTex = gl.createTexture()!;
    this.hiddenBits = new Uint8Array(512 * this.rows);
    gl.bindTexture(gl.TEXTURE_2D, this.hiddenTex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.R8UI, 512, this.rows);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 512, this.rows, gl.RED_INTEGER, gl.UNSIGNED_BYTE, this.hiddenBits);
    for (const t of [this.styleTex, this.hiddenTex]) {
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    }
    // Each link's thinned shape: its a node, its own bends, its b node.
    const { a, b, xy: nodes, istart, inner, unit } = net;
    const starts = new Uint32Array(net.links + 1);
    for (let i = 0; i < net.links; i++) starts[i + 1] = starts[i]! + 2 + istart[i + 1]! - istart[i]!;
    const points = new Float32Array(starts[net.links]! * 2);
    for (let i = 0; i < net.links; i++) {
      let k = starts[i]! * 2;
      points[k++] = nodes[a[i]! * 2]! * unit;
      points[k++] = nodes[a[i]! * 2 + 1]! * unit;
      for (let j = istart[i]!; j < istart[i + 1]!; j++) {
        points[k++] = inner[j * 2]! * unit;
        points[k++] = inner[j * 2 + 1]! * unit;
      }
      points[k++] = nodes[b[i]! * 2]! * unit;
      points[k++] = nodes[b[i]! * 2 + 1]! * unit;
    }
    this.starts = starts;
    this.points = points;
    // Main lines are drawn last, so they sit on top of yards, sidings and spurs.
    const order = Array.from({ length: net.links }, (_, i) => i).sort((p, q) => RANK[net.net[p]!]! - RANK[net.net[q]!]! || p - q);
    this.overview = this.segments(order.map((i) => [i, points.subarray(starts[i]! * 2, starts[i + 1]! * 2)] as const));
    this.strokes = this.batch(new Float32Array(0), 0, true);
    this.resize();
  }

  /** Quads for a set of polylines: x0 y0 x1 y1 and the link number, five words each. */
  private segments(lines: (readonly [number, ArrayLike<number>])[]) {
    let n = 0;
    for (const [, p] of lines) n += Math.max(0, p.length / 2 - 1);
    const data = new ArrayBuffer(n * 20);
    const f = new Float32Array(data), u = new Uint32Array(data);
    let k = 0;
    for (const [link, p] of lines)
      for (let j = 0; j + 3 < p.length; j += 2) {
        f[k] = p[j]!;
        f[k + 1] = p[j + 1]!;
        f[k + 2] = p[j + 2]!;
        f[k + 3] = p[j + 3]!;
        u[k + 4] = link;
        k += 5;
      }
    return this.batch(f, n, false);
  }

  private batch(f: Float32Array, count: number, tinted: boolean): Batch {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, f, tinted ? gl.DYNAMIC_DRAW : gl.STATIC_DRAW);
    const stride = tinted ? 32 : 20;
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, stride, 0);
    gl.vertexAttribDivisor(0, 1);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 2, gl.FLOAT, false, stride, 8);
    gl.vertexAttribDivisor(1, 1);
    if (tinted) {
      gl.enableVertexAttribArray(3);
      gl.vertexAttribPointer(3, 4, gl.FLOAT, false, stride, 16);
      gl.vertexAttribDivisor(3, 1);
      gl.disableVertexAttribArray(2);
      gl.vertexAttribI4ui(2, 0, 0, 0, 0);
    } else {
      gl.enableVertexAttribArray(2);
      gl.vertexAttribIPointer(2, 1, gl.UNSIGNED_INT, stride, 16);
      gl.vertexAttribDivisor(2, 1);
      gl.disableVertexAttribArray(3);
    }
    gl.bindVertexArray(null);
    return { vao, buffer, count };
  }

  /** Colours and widths, one per link: r, g, b and the width in sixteenths of a pixel. */
  setStyle(rgba: Uint8Array) {
    const gl = this.gl;
    const full = new Uint8Array(512 * this.rows * 4);
    full.set(rgba.subarray(0, Math.min(rgba.length, full.length)));
    gl.bindTexture(gl.TEXTURE_2D, this.styleTex);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 512, this.rows, gl.RGBA, gl.UNSIGNED_BYTE, full);
    this.redraw();
  }

  /** Strokes over the network: x0 y0 x1 y1 r g b width, in metres, 0 to 1 and pixels/16. */
  setStrokes(data: Float32Array, count: number) {
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.strokes.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data.subarray(0, count * 8), gl.DYNAMIC_DRAW);
    this.strokes.count = count;
    this.redraw();
  }

  addTile(key: string, t: Tile) {
    const lines: [number, Int32Array][] = [];
    for (let i = 0; i < t.links.length; i++) {
      const p = t.points.subarray(t.starts[i]! * 2, t.starts[i + 1]! * 2);
      this.shapes.set(t.links[i]!, p);
      lines.push([t.links[i]!, p]);
      this.hiddenBits[t.links[i]!] = 1;
    }
    this.detail.set(key, this.segments(lines));
    const gl = this.gl;
    gl.bindTexture(gl.TEXTURE_2D, this.hiddenTex);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 512, this.rows, gl.RED_INTEGER, gl.UNSIGNED_BYTE, this.hiddenBits);
    this.redraw();
  }

  /** The shape of a link in metres: the full one if its tile is here, else the thinned one. */
  shape(link: number): ArrayLike<number> {
    return this.shapes.get(link) ?? this.points.subarray(this.starts[link]! * 2, this.starts[link + 1]! * 2);
  }

  resize() {
    const r = this.canvas.getBoundingClientRect();
    const dpr = Math.min(devicePixelRatio || 1, 2);
    const w = Math.max(1, Math.round(r.width)), h = Math.max(1, Math.round(r.height));
    if (w === this.width && h === this.height && dpr === this.dpr) return;
    this.width = w;
    this.height = h;
    this.dpr = dpr;
    this.canvas.width = Math.round(w * dpr);
    this.canvas.height = Math.round(h * dpr);
    this.redraw();
  }

  redraw() {
    if (this.dirty) return;
    this.dirty = true;
    requestAnimationFrame(() => this.draw());
  }

  /** Screen position, in CSS pixels from the top left, of a map point. */
  toScreen(x: number, y: number): [number, number] {
    return [(x - this.view.x) * this.view.scale + this.width / 2, this.height / 2 - (y - this.view.y) * this.view.scale];
  }
  toMap(sx: number, sy: number): [number, number] {
    return [this.view.x + (sx - this.width / 2) / this.view.scale, this.view.y - (sy - this.height / 2) / this.view.scale];
  }

  draw() {
    this.dirty = false;
    const gl = this.gl;
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0.027, 0.035, 0.047, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    this.backdrop?.();
    gl.enable(gl.BLEND);
    gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(this.program);
    const u = this.where;
    // Positions go to the GPU relative to the centre, so float32 keeps a quarter metre at any zoom.
    gl.uniform2f(u.centre!, this.view.x, this.view.y);
    gl.uniform1f(u.scale!, this.view.scale);
    gl.uniform2f(u.size!, this.width, this.height);
    // Lines thicken as the map comes in, up to three times their width at street scale.
    gl.uniform1f(u.boost!, Math.min(3, Math.max(1, Math.log2(this.view.scale * 2000) * 0.55)));
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.styleTex);
    gl.uniform1i(u.style!, 0);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.hiddenTex);
    gl.uniform1i(u.hidden!, 1);
    const run = (b: Batch, mode: number) => {
      if (!b.count) return;
      gl.uniform1i(u.mode!, mode);
      gl.bindVertexArray(b.vao);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, b.count);
    };
    run(this.overview, 0);
    for (const d of this.detail.values()) run(d, 1);
    run(this.strokes, 2);
    gl.bindVertexArray(null);
    this.onDraw?.();
  }

  /** The link nearest a screen point, within `reach` CSS pixels, from the shapes now drawn. */
  pick(sx: number, sy: number, reach = 7, keep: (link: number) => boolean = () => true): number {
    const [mx, my] = this.toMap(sx, sy);
    const r = reach / this.view.scale;
    this.index ??= grid(this);
    const { cell, at, list } = this.index;
    let best = -1, bestD = r * r;
    const x0 = Math.floor((mx - r) / cell), x1 = Math.floor((mx + r) / cell), y0 = Math.floor((my - r) / cell), y1 = Math.floor((my + r) / cell);
    const seen = new Set<number>();
    for (let gx = x0; gx <= x1; gx++)
      for (let gy = y0; gy <= y1; gy++) {
        const k = key(gx, gy), span = at.get(k);
        if (!span) continue;
        for (let j = span[0]; j < span[1]; j++) {
          const link = list[j]!;
          if (seen.has(link) || !keep(link)) continue;
          seen.add(link);
          const p = this.shape(link);
          for (let q = 0; q + 3 < p.length; q += 2) {
            const d = toSegment(mx, my, p[q]!, p[q + 1]!, p[q + 2]!, p[q + 3]!);
            if (d < bestD) (bestD = d), (best = link);
          }
        }
      }
    return best;
  }
  private index: ReturnType<typeof grid> | null = null;
  indexLinks() {
    this.index ??= grid(this);
  }
}

/** Draw order by network class: yards, sidings and spurs first, main lines last. */
const RANK: Record<number, number> = {};
"AFIMORSTXY".split("").forEach((c, i) => (RANK[i] = { Y: 0, I: 1, S: 2, X: 3, T: 4, F: 5, R: 6, A: 7, O: 8, M: 9 }[c]!));
RANK[255] = 0;

const key = (gx: number, gy: number) => gx * 100_003 + gy;
/** The links touching each 4 km square, from their thinned shapes widened by the 60 m they were thinned to. */
function grid(m: NationalMap) {
  const cell = 4000, pad = 80;
  const boxes = new Int32Array(m.net.links * 4);
  const count = new Map<number, number>();
  for (let i = 0; i < m.net.links; i++) {
    const p = m.points.subarray(m.starts[i]! * 2, m.starts[i + 1]! * 2);
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    for (let j = 0; j < p.length; j += 2) {
      x0 = Math.min(x0, p[j]!);
      x1 = Math.max(x1, p[j]!);
      y0 = Math.min(y0, p[j + 1]!);
      y1 = Math.max(y1, p[j + 1]!);
    }
    const b = [Math.floor((x0 - pad) / cell), Math.floor((y0 - pad) / cell), Math.floor((x1 + pad) / cell), Math.floor((y1 + pad) / cell)];
    boxes.set(b, i * 4);
    for (let gx = b[0]!; gx <= b[2]!; gx++) for (let gy = b[1]!; gy <= b[3]!; gy++) count.set(key(gx, gy), (count.get(key(gx, gy)) ?? 0) + 1);
  }
  // Counting sort: each square's links sit together in `list`, from at[k][0] to at[k][1].
  const at = new Map<number, [number, number]>();
  let total = 0;
  for (const [k, n] of count) {
    at.set(k, [total, total]);
    total += n;
  }
  const list = new Uint32Array(total);
  for (let i = 0; i < m.net.links; i++)
    for (let gx = boxes[i * 4]!; gx <= boxes[i * 4 + 2]!; gx++)
      for (let gy = boxes[i * 4 + 1]!; gy <= boxes[i * 4 + 3]!; gy++) {
        const span = at.get(key(gx, gy))!;
        list[span[1]++] = i;
      }
  return { cell, at, list };
}

function toSegment(px: number, py: number, ax: number, ay: number, bx: number, by: number) {
  const dx = bx - ax, dy = by - ay;
  const l2 = dx * dx + dy * dy;
  const t = l2 ? Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / l2)) : 0;
  const x = ax + t * dx - px, y = ay + t * dy - py;
  return x * x + y * y;
}

function link(gl: WebGL2RenderingContext, vs: string, fs: string) {
  const make = (type: number, src: string) => {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(s) ?? "A shader didn't compile.");
    return s;
  };
  const p = gl.createProgram()!;
  gl.attachShader(p, make(gl.VERTEX_SHADER, vs));
  gl.attachShader(p, make(gl.FRAGMENT_SHADER, fs));
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(p) ?? "The map's shaders didn't link.");
  return p;
}
