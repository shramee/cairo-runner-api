# cairo-runner-wasm

A Cairo runner compiled to WebAssembly, exposed as exported functions for JS
hosts (Node, Deno, browser). It mirrors the `api` crate's `/run` and `/test`
endpoints: send Cairo source code as JSON, get back a JSON `CairoRunResponse`
(`{ message, success }`).

The TypeScript npm package that wraps this binary lives in [`../npm`](../npm).

## How it works

- `include_dir!` embeds the complete `corelib/` directory into the binary as a
  single recursive directory declaration; there is no generated per-file list
  to update when corelib changes.
- `src/corelib.rs` registers the embedded corelib as a `Directory::Virtual`
  `core` crate on a fresh `RootDatabase` — mirroring
  `cairo_lang_filesystem::db::init_dev_corelib`, but without any filesystem
  access (there is none on `wasm32-unknown-unknown`).
- `src/runner.rs` supplies the virtual-corelib database to the shared
  `cairo_runners` implementation used by the HTTP API.
- `src/lib.rs` uses wasm-bindgen to export JavaScript `run(code)` and
  `test(code)` functions. Generated glue owns string and memory transfer, so
  hosts never manipulate wasm pointers.

Each function accepts Cairo source as a JavaScript string and returns a
JSON-encoded `CairoRunResponse` (the same response type the API uses).

## Building

Requires the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.125 --locked
cargo build -p cairo-runner-wasm --target wasm32-unknown-unknown --release
```

The artifact is `target/wasm32-unknown-unknown/release/cairo_runner_wasm.wasm`.

## Testing

```sh
cargo test -p cairo-runner-wasm          # host-target unit tests
cargo build -p cairo-runner-wasm --target wasm32-unknown-unknown --release
```

The host tests exercise the same implementation as the exports, including main
execution, tests, errors, response serialization, and nested corelib modules.
