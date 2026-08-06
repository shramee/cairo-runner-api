# Taste

## Packaging / npm publishing
- Wants npm packages to carry complete publish metadata: a `repository` field pointing to the GitHub repo, `CHANGELOG.md` included in the published `files` array, and the changelog linked from the README. Confidence: 0.6

## Coding style
- Prefers keeping published package output small — avoids duplicating large runtime blobs (e.g., base64-encoded wasm) into emitted `.d.ts` files; wants the `.d.ts` to just declare `string` instead of the literal value. Confidence: 0.8
