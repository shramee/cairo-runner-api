# Cairo Runner WASM

A Cairo runner compiled to WebAssembly, usable from JavaScript (Node, browser,
Deno). It mirrors the `api` crate's `/run` and `/test` endpoints: send Cairo
source code, get back a JSON response with the run output or test results.

## Usage

```ts
import { init, run, test } from "cairo-runner-wasm";

await init();

const res = await run("fn main() -> felt252 { 0x25 }");
console.log(res.message);
// Run completed successfully, returning [37]

const tests = await test(`
  #[test]
  fn test_pass() { assert(true, 'should pass'); }
`);
console.log(tests.message);
// running 1 test
// test lib::test_pass ... ok
```

## API

- `init(options?): Promise<void>` — loads the bundled wasm (idempotent); a
  compiled module, bytes, file path, or URL can be supplied for custom hosts.
- `run(code: string): Promise<CairoRunResponse>` — direct equivalent of `/run`.
- `test(code: string): Promise<CairoRunResponse>` — direct equivalent of `/test`.
- `runCairo(code: string, options?: { test?: boolean }): Promise<CairoRunResponse>`
  and `runCairoTests(code)` — compatibility aliases.
- `CairoRunResponse` — `{ message: string, success: boolean }`.

## Building the wasm

Requires a Rust toolchain with the `wasm32-unknown-unknown` target:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.125 --locked
cargo build -p cairo-runner-wasm --target wasm32-unknown-unknown --release
pnpm build  # generates wasm-bindgen glue and compiles TypeScript into dist/
```

## Publishing

```sh
pnpm build
pnpm test
pnpm pack --dry-run   # verify the generated dist/ package
pnpm publish
```

The loader reads the packaged file in Node and uses `fetch` in browser hosts.
