/* @ts-self-types="./piston_post_core.d.ts" */

export class PostProcessor {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        PostProcessorFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_postprocessor_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    axial_max() {
        const ret = wasm.postprocessor_axial_max(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    axial_min() {
        const ret = wasm.postprocessor_axial_min(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    bearing_force(frame) {
        const ret = wasm.postprocessor_bearing_force(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @returns {number}
     */
    bore_mm() {
        const ret = wasm.postprocessor_bore_mm(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    conrod_angle(frame) {
        const ret = wasm.postprocessor_conrod_angle(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @returns {number}
     */
    conrod_mm() {
        const ret = wasm.postprocessor_conrod_mm(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    crank_angle(frame) {
        const ret = wasm.postprocessor_crank_angle(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    crank_pin_x(frame) {
        const ret = wasm.postprocessor_crank_pin_x(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    crank_pin_y(frame) {
        const ret = wasm.postprocessor_crank_pin_y(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @returns {Uint32Array}
     */
    edges() {
        const ret = wasm.postprocessor_edges(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} mode
     * @param {number} phase
     * @returns {Float32Array}
     */
    eigen_magnitude(mode, phase) {
        const ret = wasm.postprocessor_eigen_magnitude(this.__wbg_ptr, mode, phase);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} mode
     * @param {number} scale
     * @param {number} phase
     * @returns {Float32Array}
     */
    eigen_positions(mode, scale, phase) {
        const ret = wasm.postprocessor_eigen_positions(this.__wbg_ptr, mode, scale, phase);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    element_count() {
        const ret = wasm.postprocessor_element_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {string}
     */
    export_csv() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.postprocessor_export_csv(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @param {number} frame
     * @param {number} scale
     * @returns {string}
     */
    export_vtk(frame, scale) {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.postprocessor_export_vtk(this.__wbg_ptr, frame, scale);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @param {number} frame
     * @param {string} field
     * @returns {Float32Array}
     */
    field_values(frame, field) {
        const val2 = +frame;
        const ptr0 = passStringToWasm0(field, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.postprocessor_field_values(this.__wbg_ptr, val2, ptr0, len0);
        var v3 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v3;
    }
    /**
     * @returns {number}
     */
    frame_count() {
        const ret = wasm.postprocessor_frame_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    gas_pressure(frame) {
        const ret = wasm.postprocessor_gas_pressure(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @param {string} channel
     * @returns {Float32Array}
     */
    history_series(channel) {
        const ptr0 = passStringToWasm0(channel, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.postprocessor_history_series(this.__wbg_ptr, ptr0, len0);
        var v2 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v2;
    }
    /**
     * @param {string} text
     */
    load_csv(text) {
        const ptr0 = passStringToWasm0(text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.postprocessor_load_csv(this.__wbg_ptr, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    load_demo() {
        wasm.postprocessor_load_demo(this.__wbg_ptr);
    }
    /**
     * @param {string} text
     */
    load_json(text) {
        const ptr0 = passStringToWasm0(text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.postprocessor_load_json(this.__wbg_ptr, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * @param {string} text
     */
    load_vtk(text) {
        const ptr0 = passStringToWasm0(text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.postprocessor_load_vtk(this.__wbg_ptr, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * @returns {number}
     */
    mag_max() {
        const ret = wasm.postprocessor_mag_max(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    mag_min() {
        const ret = wasm.postprocessor_mag_min(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} frame
     * @param {number} mode
     * @returns {number}
     */
    modal_amplitude(frame, mode) {
        const ret = wasm.postprocessor_modal_amplitude(this.__wbg_ptr, frame, mode);
        return ret;
    }
    /**
     * @returns {number}
     */
    mode_count() {
        const ret = wasm.postprocessor_mode_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} mode
     * @returns {number}
     */
    mode_frequency_hz(mode) {
        const ret = wasm.postprocessor_mode_frequency_hz(this.__wbg_ptr, mode);
        return ret;
    }
    /**
     * @param {number} mode
     * @returns {string}
     */
    mode_name(mode) {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.postprocessor_mode_name(this.__wbg_ptr, mode);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @returns {string}
     */
    name() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.postprocessor_name(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    constructor() {
        const ret = wasm.postprocessor_new();
        this.__wbg_ptr = ret;
        PostProcessorFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @returns {number}
     */
    node_count() {
        const ret = wasm.postprocessor_node_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    peak_crown(frame) {
        const ret = wasm.postprocessor_peak_crown(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @returns {number}
     */
    peak_disp_um() {
        const ret = wasm.postprocessor_peak_disp_um(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    peak_skirt(frame) {
        const ret = wasm.postprocessor_peak_skirt(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @returns {number}
     */
    peak_vm_mpa() {
        const ret = wasm.postprocessor_peak_vm_mpa(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    piston_pin_y(frame) {
        const ret = wasm.postprocessor_piston_pin_y(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @param {number} frame
     * @param {number} scale
     * @returns {Float32Array}
     */
    positions(frame, scale) {
        const ret = wasm.postprocessor_positions(this.__wbg_ptr, frame, scale);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    radial_max() {
        const ret = wasm.postprocessor_radial_max(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    radial_min() {
        const ret = wasm.postprocessor_radial_min(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {Float32Array}
     */
    rest_positions() {
        const ret = wasm.postprocessor_rest_positions(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    rpm() {
        const ret = wasm.postprocessor_rpm(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} frame
     * @returns {number}
     */
    side_force(frame) {
        const ret = wasm.postprocessor_side_force(this.__wbg_ptr, frame);
        return ret;
    }
    /**
     * @returns {number}
     */
    stroke_mm() {
        const ret = wasm.postprocessor_stroke_mm(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {Uint32Array}
     */
    triangles() {
        const ret = wasm.postprocessor_triangles(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    vm_max() {
        const ret = wasm.postprocessor_vm_max(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    vm_min() {
        const ret = wasm.postprocessor_vm_min(this.__wbg_ptr);
        return ret;
    }
}
if (Symbol.dispose) PostProcessor.prototype[Symbol.dispose] = PostProcessor.prototype.free;

export function wasm_start() {
    wasm.wasm_start();
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg___wbindgen_throw_4c88d8bf264fd984: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg_error_757e9472f8410341: function(arg0, arg1) {
            let deferred0_0;
            let deferred0_1;
            try {
                deferred0_0 = arg0;
                deferred0_1 = arg1;
                console.error(getStringFromWasm0(arg0, arg1));
            } finally {
                wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);
            }
        },
        __wbg_new_bb74001155cb8ca8: function() {
            const ret = new Error();
            return ret;
        },
        __wbg_stack_575c4e0918581b9c: function(arg0, arg1) {
            const ret = arg1.stack;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbindgen_generic_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./piston_post_core_bg.js": import0,
    };
}

const PostProcessorFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_postprocessor_free(ptr, 1));

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayU32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

let cachedFloat32ArrayMemory0 = null;
function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint32ArrayMemory0 = null;
function getUint32ArrayMemory0() {
    if (cachedUint32ArrayMemory0 === null || cachedUint32ArrayMemory0.byteLength === 0) {
        cachedUint32ArrayMemory0 = new Uint32Array(wasm.memory.buffer);
    }
    return cachedUint32ArrayMemory0;
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedFloat32ArrayMemory0 = null;
    cachedUint32ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('piston_post_core_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
