# BootSwitch — Locked Tech Stack (`tech_stack.md`)

> Purpose: Prevent AI hallucination of outdated versions, bloated dependencies, or wrong GUI frameworks.

---

## 1. Core Toolchain
| Component | Locked Version / Choice | Notes |
| :--- | :--- | :--- |
| **Language** | Rust (`edition = "2021"` or `"2024"` compatible with `1.100.1`) | Single-crate binary named `bootswitch` |
| **Compiler** | `rustc 1.100.1` | Verified on CachyOS |
| **Package Manager** | `cargo 1.100.1` | Run `cargo add` to pin latest compatible patch versions |

---

## 2. Approved Dependencies (Minimal Set)
| Crate | Purpose | Required Features |
| :--- | :--- | :--- |
| `eframe` | Native desktop window + `egui` rendering loop (Wayland/X11 + Windows) | default (check `glow`/`wgpu` default in resolved version) |
| `serde` | Serialization/deserialization for `config.toml` | `["derive"]` |
| `toml` | Read & write human-readable `config.toml` | default |

### Optional (Phase 4 Polish Only)
| Crate | Purpose | Notes |
| :--- | :--- | :--- |
| `directories` (optional) | Resolve `$XDG_CONFIG_HOME` / Windows `%APPDATA%` | Can also be written in ~10 lines using `std::env::var_os` with zero extra crate |
| `winres` (Windows build-dep only, Phase 5) | Embed `.ico` and `requireAdministrator` UAC manifest in `.exe` | Strictly under `[target.'cfg(windows)'.build-dependencies]` |

---

## 3. Forbidden Libraries & Patterns
Do **NOT** add any of the following:
- **No** `tauri`, `wry`, `tao`, `electron`, `gtk`, `iced`, `slint`, `qt`, or webview frameworks.
- **No** `tokio` / `async-std` (this utility executes fast synchronous local commands; use `std::process::Command` and background `std::thread` only if needed).
- **No** `sqlx`, `rusqlite`, `diesel`, or any SQL database engine (see `database.md`).
- **No** `regex` crate (simple string slicing / `.split_once` / `.is_ascii_hexdigit()` is faster, smaller, and easier to audit).
- **No** `anyhow` / `thiserror` required unless truly helpful; simple typed `enum AppError` or `Result<T, String>` is preferred for a utility of this size.

---

## 4. OS System Tools (External Runtime Dependencies)

### CachyOS Linux (Verified)
- `/usr/bin/efibootmgr` (v18) — **Read** state (`efibootmgr`) and **set** `BootNext` (`efibootmgr -n <XXXX>`). **NEVER call `-N`.**
- `/usr/bin/chattr` & `/usr/bin/rm` — Called **only** inside `/usr/local/bin/bootswitch-helper` on the exact `BootNext` `efivarfs` path.
- `/usr/bin/systemctl` — Reboot via `/usr/bin/systemctl reboot`.
- `/usr/bin/sudo` — Non-interactive elevation via `sudo -n /usr/local/bin/bootswitch-helper <cmd>`.

### Windows 11 (Phase 5 — Pending Verification)
- `bcdedit.exe` — Read firmware entries (`bcdedit /enum firmware`), set `bootsequence`, delete `bootsequence`.
- `shutdown.exe` — Reboot via `shutdown /r /t 0`.