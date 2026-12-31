# packages/apps

Application shells. Product logic — chart generation, scoring, randomisation —
never lives here; it belongs to the pure crates under `crates/` and is only
consumed by these shells.

- [`cross/`](cross/) — cross-platform shells (one codebase, macOS + Windows + Linux)
