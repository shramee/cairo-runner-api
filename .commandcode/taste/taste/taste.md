# Taste
- Wants work broken into small, clear, atomic commits as changes are made, not one large commit at the end. Confidence: 0.9
- Treats a fully passing test suite as the completion bar for dependency upgrades / refactors — "all tests should pass" is a stated requirement. Confidence: 0.8
- Expects tests in every component of a multi-part deliverable — e.g., when adding a wasm crate with a JS wrapper, asked for tests in both the Rust crate and the npm package. Confidence: 0.7
- Wants new components to be publish-ready/deployable, not just locally working — e.g., an npm package ready for npm.org (verified via `npm pack --dry-run`), with build/test wiring in CI. Confidence: 0.7
- Prefers new frontends/components to mirror existing workspace patterns and preserve the established API surface — same shared types and message semantics as the existing api/lambda frontends, rather than novel interfaces. Confidence: 0.6
- Prefers upgrading dependencies to the latest available versions rather than incremental/minor bumps. Confidence: 0.8
- Expects dependency upgrades to be accompanied by whatever code changes are needed to keep the build and tests green (including vendored/companion artifacts like a matching corelib). Confidence: 0.7
- Expects rigorous step-by-step verification during incremental multi-stage development — each stage (wasm build, npm tests, full workspace tests) confirmed green as work progresses, not just one final test run; flags when a verification step was skipped or aborted. Confidence: 0.8
- For hand-rolled C-ABI wasm cdylibs, wants the module free of wasm-bindgen glue with zero imports — replaces transitive deps that inject bindgen imports (e.g., getrandom's `wasm_js` feature) with a custom backend backed by a single JS extern import. Confidence: 0.7
