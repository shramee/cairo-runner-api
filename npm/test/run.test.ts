import { describe, expect, it } from "vitest";

import { init, run, runCairo, runCairoTests, test } from "../dist/index.js";

// Cairo compilation is substantial even in an optimized wasm build.
const RUN_TIMEOUT = 120_000;

describe("cairo runner wasm", () => {
  it("loads the wasm module", async () => {
    await expect(init()).resolves.toBeUndefined();
  }, RUN_TIMEOUT);

  it("runs a main function", async () => {
    const res = await run("fn main() -> felt252 {0x25}");
    expect(res.success).toBe(true);
    expect(res.message).toContain("Run completed successfully, returning");
  }, RUN_TIMEOUT);

  it("returns an error for empty code", async () => {
    const res = await run("");
    expect(res.success).toBe(false);
    expect(res.message).toContain("Function with suffix `::main` to run not found.");
  }, RUN_TIMEOUT);

  it("surfaces parser diagnostics", async () => {
    const code = "fn main() {} }";
    const res = await run(code);
    expect(res.success).toBe(false);
    expect(res.message).toContain("error[");
    expect(res.message).toContain(code);
  }, RUN_TIMEOUT);

  it("runs zero tests on a main-only file", async () => {
    const res = await test("fn main() -> felt252 {0x25}");
    expect(res.success).toBe(true);
    expect(res.message).toBe("running 0 tests");
  }, RUN_TIMEOUT);

  it("runs multiple tests", async () => {
    const code = `
      #[test]
      fn test_pass() {assert(true, 'should pass');}
      #[test]
      fn test_fail() {assert(false, 'should fail');}
    `;
    const res = await test(code);
    expect(res.success).toBe(true);
    expect(res.message).toContain("running 2 tests");
    expect(res.message).toContain("test lib::test_pass ... ok");
    expect(res.message).toContain("test lib::test_fail ... fail");
  }, RUN_TIMEOUT);

  it("runs tests via the runCairo test option", async () => {
    const code = `#[test] fn t() { assert(true, 'x'); }`;
    const res = await runCairo(code, { test: true });
    expect(res.message).toContain("test lib::t ... ok");
  }, RUN_TIMEOUT);

  it("keeps the runCairoTests compatibility export", async () => {
    const res = await runCairoTests(`#[test] fn t() { assert(true, 'x'); }`);
    expect(res.message).toContain("test lib::t ... ok");
  }, RUN_TIMEOUT);

  it("loads nested modules from the embedded corelib filesystem", async () => {
    const res = await run(`
      use core::num::traits::Pow;
      fn main() -> u8 { 2_u8.pow(3_usize) }
    `);
    expect(res.success).toBe(true);
    expect(res.message).toContain("8");
  }, RUN_TIMEOUT);

  it("surfaces a Cairo panic in the message", async () => {
    const res = await run(`fn main() { panic!("boom"); }`);
    expect(res.message).toContain("Run panicked with");
  }, RUN_TIMEOUT);
});
