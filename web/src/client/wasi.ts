/**
 * The operating system under the engine: fifteen or so WASI calls over an in-memory file system.
 * One call to `run` is one command, started, finished and thrown away, as in a terminal.
 */
export type Files = Record<string, string | Uint8Array>;
export interface Run {
  code: number;
  out: string;
  err: string;
  /** Files the command wrote. */
  wrote: Record<string, Uint8Array>;
  /** Milliseconds from start to exit. */
  ms: number;
}

const BAD_FILE = 8;
const NO_ENTRY = 44;
const EXISTS = 20;
const NOT_DIR = 54;
const INVALID = 28;
const ROOT = 3;

class Exit {
  constructor(readonly code: number) {}
}

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const bytesOf = (v: string | Uint8Array) => (typeof v === "string" ? encoder.encode(v) : v);

export function run(module: WebAssembly.Module, args: string[], files: Files = {}): Run {
  const disk = new Map<string, Uint8Array>(Object.entries(files).map(([k, v]) => [k, bytesOf(v)]));
  const written = new Set<string>();
  const open = new Map<number, { path: string; at: number }>();
  const std: Uint8Array[][] = [[], [], []];
  const argv = ["frr", ...args].map((a) => encoder.encode(a + "\0"));
  let nextFd = ROOT + 1;
  let memory!: WebAssembly.Memory;
  const view = () => new DataView(memory.buffer);
  const u8 = (at: number, length: number) => new Uint8Array(memory.buffer, at, length);
  const pathAt = (at: number, length: number) => decoder.decode(u8(at, length)).replace(/^\.?\//, "");
  const stat = (at: number, type: number, size: number, inode: number) => {
    u8(at, 64).fill(0);
    view().setBigUint64(at + 8, BigInt(inode), true);
    view().setUint8(at + 16, type);
    view().setBigUint64(at + 24, 1n, true);
    view().setBigUint64(at + 32, BigInt(size), true);
  };
  const ids = new Map<string, number>();
  const inode = (path: string) => {
    if (!ids.has(path)) ids.set(path, ids.size + 2);
    return ids.get(path)!;
  };
  // Canonicalizing an input before writing a checkpoint walks the parents
  // one at a time. Only directories implied by this run's files exist.
  const directory = (path: string) => path === "" || path === "." ||
    [...disk.keys()].some((p) => p.startsWith(path.replace(/\/$/, "") + "/"));
  const spans = (iovs: number, count: number) =>
    Array.from({ length: count }, (_, i) => u8(view().getUint32(iovs + i * 8, true), view().getUint32(iovs + i * 8 + 4, true)));

  const wasi: Record<string, (...a: any[]) => number> = {
    args_sizes_get(count, size) {
      view().setUint32(count, argv.length, true);
      view().setUint32(size, argv.reduce((n, a) => n + a.length, 0), true);
      return 0;
    },
    args_get(list, buffer) {
      for (const [i, a] of argv.entries()) {
        view().setUint32(list + i * 4, buffer, true);
        u8(buffer, a.length).set(a);
        buffer += a.length;
      }
      return 0;
    },
    environ_sizes_get(count, size) {
      view().setUint32(count, 0, true);
      view().setUint32(size, 0, true);
      return 0;
    },
    environ_get: () => 0,
    fd_prestat_get(fd, at) {
      if (fd !== ROOT) return BAD_FILE;
      view().setUint32(at, 0, true);
      view().setUint32(at + 4, 1, true);
      return 0;
    },
    fd_prestat_dir_name(fd, at) {
      if (fd !== ROOT) return BAD_FILE;
      u8(at, 1)[0] = 46; // "."
      return 0;
    },
    fd_fdstat_get(fd, at) {
      if (fd > ROOT && !open.has(fd)) return BAD_FILE;
      u8(at, 24).fill(0);
      view().setUint8(at, fd < ROOT ? 2 : fd === ROOT ? 3 : 4);
      view().setBigUint64(at + 8, ~0n & 0xffffffffffffffffn, true);
      view().setBigUint64(at + 16, ~0n & 0xffffffffffffffffn, true);
      return 0;
    },
    fd_filestat_get(fd, at) {
      if (fd < ROOT) return stat(at, 2, 0, 1), 0;
      if (fd === ROOT) return stat(at, 3, 0, 1), 0;
      const f = open.get(fd);
      if (!f) return BAD_FILE;
      stat(at, 4, disk.get(f.path)!.length, inode(f.path));
      return 0;
    },
    path_filestat_get(_dir, _flags, at, length, out) {
      const path = pathAt(at, length);
      if (path === "" || path === ".") return stat(out, 3, 0, 1), 0;
      if (directory(path)) return stat(out, 3, 0, inode(path)), 0;
      const f = disk.get(path);
      if (!f) return NO_ENTRY;
      stat(out, 4, f.length, inode(path));
      return 0;
    },
    path_readlink(_dir, at, length) {
      const path = pathAt(at, length);
      return disk.has(path) || directory(path) ? INVALID : NO_ENTRY;
    },
    path_open(_dir, _look, at, length, flags, _rights, _inherit, _fdflags, out) {
      const path = pathAt(at, length);
      const [create, openDirectory, exclusive, truncate] = [flags & 1, flags & 2, flags & 4, flags & 8];
      if (openDirectory) return NOT_DIR;
      if (directory(path)) return INVALID;
      if (disk.has(path) && create && exclusive) return EXISTS;
      if (!disk.has(path)) {
        if (!create) return NO_ENTRY;
        disk.set(path, new Uint8Array());
        written.add(path);
      } else if (truncate) {
        disk.set(path, new Uint8Array());
        written.add(path);
      }
      open.set(nextFd, { path, at: 0 });
      view().setUint32(out, nextFd++, true);
      return 0;
    },
    fd_read(fd, iovs, count, out) {
      const f = open.get(fd);
      if (!f) return fd === 0 ? (view().setUint32(out, 0, true), 0) : BAD_FILE;
      const data = disk.get(f.path)!;
      let n = 0;
      for (const span of spans(iovs, count)) {
        const part = data.subarray(f.at, f.at + span.length);
        span.set(part);
        f.at += part.length;
        n += part.length;
        if (part.length < span.length) break;
      }
      view().setUint32(out, n, true);
      return 0;
    },
    fd_write(fd, iovs, count, out) {
      const parts = spans(iovs, count).map((s) => s.slice());
      const size = parts.reduce((n, p) => n + p.length, 0);
      const f = open.get(fd);
      if (f) {
        const old = disk.get(f.path)!;
        const next = new Uint8Array(Math.max(old.length, f.at + size));
        next.set(old);
        for (const p of parts) {
          next.set(p, f.at);
          f.at += p.length;
        }
        disk.set(f.path, next);
        written.add(f.path);
      } else if (fd === 1 || fd === 2) std[fd]!.push(...parts);
      else return BAD_FILE;
      view().setUint32(out, size, true);
      return 0;
    },
    fd_close: (fd) => (open.delete(fd) ? 0 : BAD_FILE),
    proc_exit(code) {
      throw new Exit(code);
    },
  };
  // Anything else the program asks for gets "not supported" and no more.
  const imports: Record<string, Record<string, Function>> = {};
  for (const i of WebAssembly.Module.imports(module)) (imports[i.module] ??= {})[i.name] = wasi[i.name] ?? (() => 58);

  const instance = new WebAssembly.Instance(module, imports as WebAssembly.Imports);
  memory = instance.exports.memory as WebAssembly.Memory;
  const started = performance.now();
  let code = 0;
  try {
    (instance.exports._start as () => void)();
  } catch (e) {
    if (e instanceof Exit) code = e.code;
    else if (e instanceof WebAssembly.RuntimeError) {
      code = 134;
      std[2]!.push(encoder.encode(String(e.message)));
    } else throw e;
  }
  const ms = performance.now() - started;
  const text = (parts: Uint8Array[]) => {
    const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
    let at = 0;
    for (const p of parts) all.set(p, at), (at += p.length);
    return decoder.decode(all);
  };
  return { code, out: text(std[1]!), err: text(std[2]!), wrote: Object.fromEntries([...written].map((p) => [p, disk.get(p)!])), ms };
}
