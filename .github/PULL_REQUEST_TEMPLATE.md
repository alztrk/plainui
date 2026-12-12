## What changed

<!-- What changed and why. Especially explain dependency pins, lint
policy and CI changes. Keep the change scoped. -->

## Verification

<!-- Exact commands you ran and their results, per platform:

- [ ] cargo fmt --all --check
- [ ] cargo clippy --locked --all-targets --all-features (no new warnings)
- [ ] cargo check --locked --all-targets
- [ ] cargo test --locked

Platforms verified: Windows / macOS / Linux (say which, and whether
each is verified or unverified). Runtime behaviour that was not
exercised must be listed as owner-to-verify.

## Rules acknowledged

- [ ] Original work only (no copied code, palettes, themes or APIs)
- [ ] No placeholder/stub code; no new dependencies without justification
- [ ] No `unsafe` added (or narrowly justified in the diff)
- [ ] Documentation updated in the same change where behaviour changed
- [ ] No remotes, releases or crates.io publication created
