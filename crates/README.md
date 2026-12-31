# crates

Pure Rust library crates — the product's substance. Everything testable lives
here; the app shells under `packages/` only consume these crates.

- [`eye-core/`](eye-core) — visual-acuity chart generation and scoring

## The rule

No filesystem, no clock, no threads, no UI imports in anything under `crates/`.
Data and pure functions in, deterministic results out. The purity boundary is
the testing strategy: if it can't be unit-tested without side effects, it
doesn't belong here.
