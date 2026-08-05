# Taste

## Workflow
- Wants work broken into small, clear, atomic commits as changes are made, not one large commit at the end. Confidence: 0.9
- Treats a fully passing test suite as the completion bar for dependency upgrades / refactors — "all tests should pass" is a stated requirement. Confidence: 0.8

## Dependencies
- Prefers upgrading dependencies to the latest available versions rather than incremental/minor bumps. Confidence: 0.8
- Expects dependency upgrades to be accompanied by whatever code changes are needed to keep the build and tests green (including vendored/companion artifacts like a matching corelib). Confidence: 0.7
