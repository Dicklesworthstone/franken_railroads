/* tslint:disable */
/* eslint-disable */

export class GearPair {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Five numbers for each pair in contact: x, y, newtons, how far through its engagement it is, and
     * the pinion's tooth.
     */
    contacts(angle: number, torque_nm: number): Float64Array;
    /**
     * `sizes` is module, pressure angle in degrees, both profile shifts, face width and free play.
     */
    constructor(pinion_teeth: number, wheel_teeth: number, sizes: Float64Array);
    /**
     * Closed outline, x and y in turn, with a tooth centred on angle 0.
     */
    outline(wheel: boolean, flank: number, fillet: number): Float64Array;
    /**
     * Stress in one gear's teeth for one newton per metre of face at `places` along the flank.
     * `cells` counts them across a tooth, up its fillet, up its flank and down through the rim.
     * Only the places from `from` up to `to` are solved, so that threads can share them out.
     */
    stress(wheel: boolean, cells: Uint32Array, inner_m: number, places: number, from: number, to: number): ToothStress;
    readonly centers_m: number;
    readonly contact_ratio: number;
}

export class ToothStress {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    readonly columns: number;
    readonly floor: number;
    readonly nodes: Float64Array;
    readonly rows: number;
    readonly stress: Float32Array;
    readonly unbalanced: number;
}

/**
 * Newtons on every roller of one row. `row` is pitch diameter, roller diameter, roller length,
 * cone angle in degrees, clearance and load rating.
 */
export function roller_loads(rollers: number, row: Float64Array, radial_n: number): Float64Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_gearpair_free: (a: number, b: number) => void;
    readonly __wbg_toothstress_free: (a: number, b: number) => void;
    readonly gearpair_centers_m: (a: number) => number;
    readonly gearpair_contact_ratio: (a: number) => number;
    readonly gearpair_contacts: (a: number, b: number, c: number) => [number, number];
    readonly gearpair_new: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly gearpair_outline: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly gearpair_stress: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number, number];
    readonly roller_loads: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly toothstress_columns: (a: number) => number;
    readonly toothstress_floor: (a: number) => number;
    readonly toothstress_nodes: (a: number) => [number, number];
    readonly toothstress_rows: (a: number) => number;
    readonly toothstress_stress: (a: number) => [number, number];
    readonly toothstress_unbalanced: (a: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
