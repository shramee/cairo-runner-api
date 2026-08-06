import initGenerated, {
  run as generatedRun,
  test as generatedTest,
} from "./cairo_runner_wasm.js";
import { WASM_BASE64 } from "./generated/cairo_runner_wasm_bg.js";

type WasmBytesSource = BufferSource | URL | string;
export type WasmSource = WebAssembly.Module | WasmBytesSource;

let loaded = false;

function defaultWasmUrl(): URL {
  return new URL(`data:application/wasm;base64,${WASM_BASE64}`);
}

async function readWasm(source: WasmBytesSource): Promise<BufferSource> {
  if (source instanceof ArrayBuffer || ArrayBuffer.isView(source)) return source;

  const location = source instanceof URL ? source : new URL(source, import.meta.url);
  if (location.protocol === "file:" && typeof process !== "undefined" && process.versions?.node) {
    // Keep this optional Node-only dependency opaque to browser bundlers. A
    // literal `node:` import is resolved by webpack even though this branch can
    // never run in the browser, causing an UnhandledSchemeError.
    const nodeFsPromises = "node:fs/promises";
    const { readFile } = await import(/* webpackIgnore: true */ nodeFsPromises);
    return (await readFile(location)) as Uint8Array<ArrayBuffer>;
  }

  const response = await fetch(location);
  if (!response.ok) {
    throw new Error(`Unable to load Cairo wasm: ${response.status} ${response.statusText}`);
  }
  return response.arrayBuffer();
}

/** Loads the wasm-bindgen module from the package or a caller-provided source. */
export async function loadWasm(source: WasmSource = defaultWasmUrl()): Promise<void> {
  if (loaded) return;
  const module = source instanceof WebAssembly.Module
    ? source
    : await WebAssembly.compile(await readWasm(source));
  await initGenerated({ module_or_path: module });
  loaded = true;
}

export function runWasm(code: string): string {
  if (!loaded) throw new Error("Wasm not loaded yet — call init() first");
  return generatedRun(code);
}

export function testWasm(code: string): string {
  if (!loaded) throw new Error("Wasm not loaded yet — call init() first");
  return generatedTest(code);
}
