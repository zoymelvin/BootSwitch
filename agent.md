# BootSwitch — AI Agent & Harness Operating Manual (`agent.md`)

> **READ THIS FILE FIRST.** This document is the single source of truth for any AI coding agent (OMP, Cursor, Claude Code, Gemini, etc.) working inside the `bootswitch` repository.

---

## 1. Project Identity
- **Name:** `bootswitch` (display name: **BootSwitch**)
- **Purpose:** Lightweight, full-Rust native dual-boot OS switcher (`eframe` / `egui`) for **CachyOS Linux** <-> **Windows 11** using **one-shot UEFI `BootNext`**.
- **Core Guarantee:** **GRUB and permanent UEFI `BootOrder` MUST NEVER be modified.** Cold boots always return to GRUB normally.

---

## 2. Mandatory Reading Order (Before Making Any Edit)
Before generating, editing, or refactoring code, read these documents in order:
1. `agent.md` — Rules, safety constraints, verification commands (this file).
2. `prd.md` — Scope, MVP features, non-goals, and acceptance criteria.
3. `tech_stack.md` — Locked Rust toolchain, crates, and forbidden libraries.
4. `architecture.md` — Exact folder layout, module responsibilities, and data flow.
5. `database.md` — Local persistence schema (`config.toml`) and UEFI variable state model.
6. `api.md` — Internal `PlatformBackend` Rust trait contract & `bootswitch-helper` CLI contract.
7. `design.md` — **Obsidian + Blue** color tokens, fonts, layout dimensions, and anti-"AI slop" rules.

---

## 3. Verified Target Machine Facts
Do NOT guess or overwrite these facts:
- **Host OS (primary dev):** CachyOS Linux (KDE Plasma, Fish shell)
- **Toolchain:** `rustc 1.100.1`, `cargo 1.100.1`
- **UEFI Tool:** `/usr/bin/efibootmgr` version `18`
- **Verified `efibootmgr` output:**
  - `BootCurrent: 0004` (`cachyos`, `\EFI\CACHYOS\GRUBX64.EFI`)
  - `Boot0000* Windows Boot Manager` (`\EFI\MICROSOFT\BOOT\BOOTMGFW.EFI` + trailing hex metadata)
  - `Boot0005* UEFI OS` (`\EFI\BOOT\BOOTX64.EFI`)
  - `BootOrder: 0004,0000,0005`
  - `Timeout: 1 seconds`
  - Shared EFI System Partition (ESP) GUID: `fe8aaebc-28d1-4831-9082-8d391d01a7f6`
- **Pending Data:** `bcdedit /enum firmware` output from Windows 11 (required only for Phase 5).

---

## 4. Non-Negotiable Safety & Tooling Rules
1. **NEVER modify `BootOrder`:**
   - Forbidden on Linux: `efibootmgr -o`, `efibootmgr -O`, `efibootmgr -b ... -B`, `efibootmgr -c`.
   - Forbidden on Windows: `bcdedit /set {fwbootmgr} displayorder`.
2. **NEVER call `efibootmgr -N` to clear `BootNext`:**
   - On this machine (`efibootmgr` v18), `efibootmgr -N` fails with `Boot entry 0001 does not exist` and **leaves `BootNext` armed**.
   - Clear `BootNext` on Linux strictly via `efivarfs`: run `chattr -i` then `rm -f` on the exact file:
     `/sys/firmware/efi/efivars/BootNext-8be4df61-93ca-11d2-aa0d-00e098032b8c`
3. **Privilege Elevation (Linux):**
   - Always use **`sudo -n /usr/local/bin/bootswitch-helper ...`** (non-interactive `-n` so the GUI never hangs waiting for a password on stdin).
   - Never whitelist raw `rm`, `chattr`, or `sh` in `/etc/sudoers.d/`. Only whitelist the strict helper binary with exact argument patterns.
4. **Windows Isolation:**
   - Isolate Windows code inside `src/platform/windows.rs` behind `#[cfg(target_os = "windows")]` (keep pure parsers unit-testable without Windows APIs). Linux builds MUST always stay green.
5. **No Autonomous System Mutations by Agent:**
   - During coding sessions, **DO NOT** run `sudo`, install `/usr/local/bin/bootswitch-helper`, write to `/etc/sudoers.d/`, touch `/sys/firmware/efi/efivars/`, call `efibootmgr -n`, or trigger `systemctl reboot`.

---

## 5. Standard Commands (Run & Verify)

```sh
# Format check
cargo fmt --check

# Type & borrow check
cargo check

# Strict lint check (must pass with zero warnings)
cargo clippy --all-targets -- -D warnings

# Unit tests (UEFI parser, config round-trip, validation)
cargo test

# Shell script syntax check (when scripts exist)
sh -n scripts/bootswitch-helper scripts/install-helper.sh scripts/uninstall-helper.sh

# Release binary build
cargo build --release
```

---

## 6. Agent Working Style & Definition of Done
- Keep changes minimal and strictly scoped to the requested phase.
- Single-crate Rust binary (`bootswitch`) — **do NOT split into a Cargo workspace**.
- Follow `design.md` literally: true-neutral matte grayscale surfaces (`R=G=B`), solid steel blue `#2E5A88`, zero gradients, zero neon glows, **strictly 2 equal-size OS cards side-by-side** (CachyOS left, Windows 11 right).
- Never report a task complete unless `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` all succeed.