# Changelog

All notable changes to the `cairo-runner` npm package.

## [0.3.1] - 2026-08-06

### Changed

- Tweak release.

## [0.3.0] - 2026-08-06

### Changed
- Prevented webpack and other browser bundlers from resolving the optional
  Node-only `node:fs/promises` import.
- Removed wasm-bindgen's unused `.wasm` URL fallback so bundlers use only the
  embedded base64 module.
- Compilation responses now include parser diagnostics instead of returning an
  empty message for syntax-only failures.

## [0.2.1] - 2026-08-06

### Changed

- smaller package size with overwritten d.ts const

## [0.2.0] - 2026-08-06

### Changed

- Wasm binary is now embedded as base64 inside the JS bundle and loaded from an
  in-memory `data:` URL — the package no longer ships a separate `.wasm` file.
- Build order updated so wasm embedding runs before TypeScript compilation.

### Added

- `src/generated/` directory produced by `scripts/build-wasm.mjs` containing the
  base64-encoded wasm module (generated at build time, gitignored).

## [0.1.0] - 2026-08-06

### Added

- Initial release: Cairo runner compiled to WebAssembly with JS bindings for
  browser, Node, and Deno.
- `init()` / `run()` / `test()` API.
