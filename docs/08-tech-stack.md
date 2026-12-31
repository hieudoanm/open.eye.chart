# Tech stack

| layer | choice | rationale |
| --- | --- | --- |
| core logic | Rust, pure `eye-core` crate | testable sizing math with zero dependencies |
| UI | Rune + rune-kit, git-pinned | fleet standard; crisp vector rendering, no webview |
| packaging | `scripts/package-app.sh` → DMG + ad-hoc signature | matches open.midi.visualiser |
| toolchain | ovm (`hieudoanm/open.version.manager@master`) | fleet-standard installer |
| CI | GitHub Actions, ovm-based, path-filtered | workflows dormant until code lands |

## Dependency policy

- Rust edition 2024; crates.io versions pinned exactly (`=`).
- `eye-core` stays dependency-free unless a measurement genuinely needs one.
- Prefer versions published more than 7 days ago.
