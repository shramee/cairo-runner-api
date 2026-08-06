// Generates the JavaScript glue and final wasm artifact consumed by the npm package.
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const profile = process.env.WASM_PROFILE ?? "release";
const wasmPath = process.env.WASM_PATH
  ?? join(root, "target", "wasm32-unknown-unknown", profile, "cairo_runner_wasm.wasm");
const outDir = join(root, "npm", "dist");
const wasmBindgen = process.env.WASM_BINDGEN ?? "wasm-bindgen";

mkdirSync(outDir, { recursive: true });
execFileSync(wasmBindgen, [
  wasmPath,
  "--target", "web",
  "--out-dir", outDir,
  "--out-name", "cairo_runner_wasm",
], { stdio: "inherit" });
