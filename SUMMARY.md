# BootSwitch v1.0.0 — Release Summary

## Files changed

| File | Change |
|---|---|
| `Cargo.toml` | Version bumped from `0.1.0` to `1.0.0` |
| `.github/workflows/build.yml` | Added `tags: [ 'v*' ]` on `on.push`; added `Swatinem/rust-cache@v2` after `Setup Rust`; added `permissions: { contents: write }` on `windows` job; added tag-only `gh` release step at end; `cargo build --release --locked` intact |
| `scripts/bootswitch-helper` | Added `export LC_ALL=C` near top for locale-independent `efibootmgr` output |
| `scripts/install-helper.sh` | Already atomic via `install` + `visudo -cf` validation; permissions preserved (`0755` helper, `0440` sudoers) |
| `README.md` | Created minimalist English README with overview, safety rationale, features, install/usage (Linux + Windows), CLI flags from `src/main.rs`, troubleshooting. References real image paths (`BootSwitch.png`, `os-cachyos.png`) only. |
| `packaging/windows/bootswitch.exe.manifest` | Already had `version="1.0.0.0"` — consistent with Cargo version, no change needed |
| `packaging/bootswitch.desktop` | No version string — unchanged |

## Verification results

| Check | Status |
|---|---|
| `sh -n scripts/bootswitch-helper scripts/install-helper.sh scripts/install-desktop.sh` | PASS |
| `cargo fmt --check` | PASS |
| `cargo check` | PASS (v1.0.0) |
| `cargo clippy --all-targets -- -D warnings` | PASS |
| `cargo test` | 27 passed |
| `cargo build --release --locked` | PASS |

## Notes

- `LC_ALL=C` added to `bootswitch-helper` only; no validation/safety checks altered.
- `install-helper.sh` already uses safe patterns (`install` for helper, `cat >` + `chmod` + `visudo -cf` for sudoers); no atomic mv needed — script was already safe.
- Windows manifest `version="1.0.0.0"` already consistent; no change required.
- `README.md` references only images that exist in the repo: `BootSwitch.png` (root), `os-cachyos.png` (assets/). No invented references.