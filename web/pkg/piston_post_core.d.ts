/* tslint:disable */
/* eslint-disable */

export class PostProcessor {
    free(): void;
    [Symbol.dispose](): void;
    axial_max(): number;
    axial_min(): number;
    bearing_force(frame: number): number;
    bore_mm(): number;
    conrod_angle(frame: number): number;
    conrod_mm(): number;
    crank_angle(frame: number): number;
    crank_pin_x(frame: number): number;
    crank_pin_y(frame: number): number;
    edges(): Uint32Array;
    eigen_magnitude(mode: number, phase: number): Float32Array;
    eigen_positions(mode: number, scale: number, phase: number): Float32Array;
    element_count(): number;
    export_csv(): string;
    export_vtk(frame: number, scale: number): string;
    field_values(frame: number, field: string): Float32Array;
    frame_count(): number;
    gas_pressure(frame: number): number;
    history_series(channel: string): Float32Array;
    load_csv(text: string): void;
    load_demo(): void;
    load_json(text: string): void;
    load_vtk(text: string): void;
    mag_max(): number;
    mag_min(): number;
    modal_amplitude(frame: number, mode: number): number;
    mode_count(): number;
    mode_frequency_hz(mode: number): number;
    mode_name(mode: number): string;
    name(): string;
    constructor();
    node_count(): number;
    peak_crown(frame: number): number;
    peak_disp_um(): number;
    peak_skirt(frame: number): number;
    peak_vm_mpa(): number;
    piston_pin_y(frame: number): number;
    positions(frame: number, scale: number): Float32Array;
    radial_max(): number;
    radial_min(): number;
    rest_positions(): Float32Array;
    rpm(): number;
    side_force(frame: number): number;
    stroke_mm(): number;
    triangles(): Uint32Array;
    vm_max(): number;
    vm_min(): number;
}

export function wasm_start(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_postprocessor_free: (a: number, b: number) => void;
    readonly postprocessor_axial_max: (a: number) => number;
    readonly postprocessor_axial_min: (a: number) => number;
    readonly postprocessor_bearing_force: (a: number, b: number) => number;
    readonly postprocessor_bore_mm: (a: number) => number;
    readonly postprocessor_conrod_angle: (a: number, b: number) => number;
    readonly postprocessor_conrod_mm: (a: number) => number;
    readonly postprocessor_crank_angle: (a: number, b: number) => number;
    readonly postprocessor_crank_pin_x: (a: number, b: number) => number;
    readonly postprocessor_crank_pin_y: (a: number, b: number) => number;
    readonly postprocessor_edges: (a: number) => [number, number];
    readonly postprocessor_eigen_magnitude: (a: number, b: number, c: number) => [number, number];
    readonly postprocessor_eigen_positions: (a: number, b: number, c: number, d: number) => [number, number];
    readonly postprocessor_element_count: (a: number) => number;
    readonly postprocessor_export_csv: (a: number) => [number, number];
    readonly postprocessor_export_vtk: (a: number, b: number, c: number) => [number, number];
    readonly postprocessor_field_values: (a: number, b: number, c: number, d: number) => [number, number];
    readonly postprocessor_frame_count: (a: number) => number;
    readonly postprocessor_gas_pressure: (a: number, b: number) => number;
    readonly postprocessor_history_series: (a: number, b: number, c: number) => [number, number];
    readonly postprocessor_load_csv: (a: number, b: number, c: number) => [number, number];
    readonly postprocessor_load_demo: (a: number) => void;
    readonly postprocessor_load_json: (a: number, b: number, c: number) => [number, number];
    readonly postprocessor_load_vtk: (a: number, b: number, c: number) => [number, number];
    readonly postprocessor_mag_max: (a: number) => number;
    readonly postprocessor_mag_min: (a: number) => number;
    readonly postprocessor_modal_amplitude: (a: number, b: number, c: number) => number;
    readonly postprocessor_mode_count: (a: number) => number;
    readonly postprocessor_mode_frequency_hz: (a: number, b: number) => number;
    readonly postprocessor_mode_name: (a: number, b: number) => [number, number];
    readonly postprocessor_name: (a: number) => [number, number];
    readonly postprocessor_new: () => number;
    readonly postprocessor_node_count: (a: number) => number;
    readonly postprocessor_peak_crown: (a: number, b: number) => number;
    readonly postprocessor_peak_disp_um: (a: number) => number;
    readonly postprocessor_peak_skirt: (a: number, b: number) => number;
    readonly postprocessor_peak_vm_mpa: (a: number) => number;
    readonly postprocessor_piston_pin_y: (a: number, b: number) => number;
    readonly postprocessor_positions: (a: number, b: number, c: number) => [number, number];
    readonly postprocessor_radial_max: (a: number) => number;
    readonly postprocessor_radial_min: (a: number) => number;
    readonly postprocessor_rest_positions: (a: number) => [number, number];
    readonly postprocessor_rpm: (a: number) => number;
    readonly postprocessor_side_force: (a: number, b: number) => number;
    readonly postprocessor_stroke_mm: (a: number) => number;
    readonly postprocessor_triangles: (a: number) => [number, number];
    readonly postprocessor_vm_max: (a: number) => number;
    readonly postprocessor_vm_min: (a: number) => number;
    readonly wasm_start: () => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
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
