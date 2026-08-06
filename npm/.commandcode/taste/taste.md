# Taste

## Preferences

- Prefers embedding WASM binaries as base64-encoded strings inside JS/TS source files rather than shipping/loading external `.wasm` files, to sidestep import and loading issues in non-Node (e.g., browser) environments. The generated TS module should live inside `src/` and be imported directly by the package, loading the wasm from an in-memory `data:` URL built from the base64 constant (no runtime asset fetch). Confidence: 0.95
- Expects the package version to be bumped whenever an npm library is updated. Confidence: 0.7
- Wants a CHANGELOG.md maintained in packages to track changes over time. Confidence: 0.9
- Prefers generating derived code (e.g., a TypeScript wrapper module for a binary asset) via a JS generator script that reads the source file programmatically, rather than having the agent read the file and hand-transcribe its contents into the output. The user restated this explicitly ("remember don't read wasm files"), treating it as a standing rule the agent should follow throughout the session. Confidence: 0.95
- When the environment lacks a required toolchain (e.g., cargo/rust), does not want the agent to explore Rust build internals, cargo artifacts, or search the filesystem for build tools beyond what the current task strictly needs. Instead, verify using files already at hand (e.g., existing dist artifacts or generated files) and finish the task. Stated explicitly as a rule. Confidence: 0.95
