import { loadWasm, runWasm, testWasm } from "./loader.js";
import type { WasmSource } from "./loader.js";

export interface CairoRunRequest {
  code: string;
  test?: boolean;
}

export interface CairoRunResponse {
  message: string;
  success: boolean;
}

export interface RunOptions {
  /** If true, run `#[test]` functions instead of `main`. */
  test?: boolean;
}

export interface InitOptions {
  /** Override the bundled wasm with a compiled module, bytes, path, or URL. */
  wasm?: WasmSource;
}

let initPromise: Promise<void> | null = null;

/** Ensures the wasm module is loaded (idempotent). */
export async function init(options: InitOptions = {}): Promise<void> {
  if (!initPromise) initPromise = loadWasm(options.wasm);
  await initPromise;
}

/** Implements the API's `/run` endpoint as a direct JavaScript call. */
export async function run(code: string): Promise<CairoRunResponse> {
  return callCairo(code, false);
}

/** Implements the API's `/test` endpoint as a direct JavaScript call. */
export async function test(code: string): Promise<CairoRunResponse> {
  return callCairo(code, true);
}

/** Backward-compatible runner with the original options object. */
export async function runCairo(
  code: string,
  options: RunOptions = {},
): Promise<CairoRunResponse> {
  return options.test ? test(code) : run(code);
}

/** Backward-compatible test runner alias. */
export async function runCairoTests(code: string): Promise<CairoRunResponse> {
  return test(code);
}

async function callCairo(code: string, isTest: boolean): Promise<CairoRunResponse> {
  await init();
  return JSON.parse(isTest ? testWasm(code) : runWasm(code)) as CairoRunResponse;
}
