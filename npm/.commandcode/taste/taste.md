# Taste

## Coding style
- Prefers keeping published package output small — avoids duplicating large runtime blobs (e.g., base64-encoded wasm) into emitted `.d.ts` files; wants the `.d.ts` to just declare `string` instead of the literal value. Confidence: 0.8
