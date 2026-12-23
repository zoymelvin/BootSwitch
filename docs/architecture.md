# BootSwitch — Architecture & Folder Structure (`architecture.md`)

## 1. Repository Layout (Single-Crate Rust)

```text
bootswitch/
├── AGENTS.md                  # Optional symlink or copy of agent.md for OMP auto-load
├── agent.md                   # Primary AI agent operating manual
├── prd.md                     # Product requirements & MVP scope
├── tech_stack.md              # Locked toolchain & approved crates
├── architecture.md            # This file (structure & data flow)
├── database.md                # Local config.toml & UEFI state schema
├── api.md                     # Internal Rust trait & helper CLI contracts
├── design.md                  # Obsidian + Blue visual tokens & spacing
├── Cargo.toml                 # Single binary crate manifest
├── Cargo.lock
├── assets/                    # Phase 4: embedded fonts & app icon
│   ├── Inter-Regular.ttf
│   ├── Inter-SemiBold.ttf
│   ├── JetBrainsMono-Regular.ttf
│   └── bootswitch.svg
├── scripts/                   # Linux root helper & installer (NOT executed by AI)
│   ├── bootswitch-helper      # Root-owned POSIX sh whitelist executor
│   ├── install-helper.sh      # Installs helper + /etc/sudoers.d/bootswitch (visudo check)
│   └── uninstall-helper.sh    # Cleanly removes helper & sudoers rule
└── src/
    ├── main.rs                # Entry point, window options, launches BootSwitchApp
    ├── app.rs                 # eframe::App state machine, keyboard shortcuts, UI views
    ├── theme.rs               # Obsidian + Blue color constants, egui Visuals setup
    ├── icons.rs               # Crisp vector Painter helpers (CachyOS, Windows, gear, etc.)
    ├── uefi.rs                # Pure structs + efibootmgr parser + validation + unit tests
    ├── config.rs              # TOML load/save + defaults + unit tests
    ├── i18n.rs                # Lang { En, Id } + typed UI strings
    └── platform/
        ├── mod.rs             # PlatformBackend interface + cfg dispatch
        ├── linux.rs           # CachyOS implementation (efibootmgr + sudo -n helper)
        └── windows.rs         # Windows 11 scaffold (completed in Phase 5)
```

---

## 2. Module Responsibilities
| File | Responsibility | I/O Allowed? |
| :--- | :--- | :--- |
| `src/uefi.rs` | `BootEntry`, `BootState`, `parse_efibootmgr()`, `validate_boot_id()`, `is_boot_order_hijacked()` | **No (pure logic)** |
| `src/config.rs` | `AppConfig`, `load_config()`, `save_config()`, safe fallback on corrupt TOML | Local config file only |
| `src/i18n.rs` | `Lang` enum and all user-facing strings (`EN` default, `ID` toggle) | **No** |
| `src/theme.rs` | Exact hex tokens from `design.md` mapped into `egui::Color32` & `egui::Visuals` | **No** |
| `src/icons.rs` | Minimal vector shapes drawn with `egui::Painter` | **No** |
| `src/platform/linux.rs` | Runs unprivileged `efibootmgr` for reads and `sudo -n /usr/local/bin/bootswitch-helper` for writes | Subprocess only |
| `src/platform/windows.rs` | Stub returning descriptive error until Phase 5 (`bcdedit` output) | Subprocess (Phase 5) |
| `src/app.rs` | UI layout (`Full 620px`, `Compact 420px`, `Settings`, `Dry Run`), countdown state, banners | Calls `platform` & `config` |

---

## 3. Data Flow

```text
[App Startup]
   │
   ├──► config::load_config() ───────────► AppConfig (language, compact_mode, overrides)
   │
   └──► platform::read_state()
           │
           ▼ (unprivileged: /usr/bin/efibootmgr)
        uefi::parse_efibootmgr(stdout)
           │
           ▼
        BootState { current, next, order, entries, linux_id, windows_id }
           │
           ▼
        BootSwitchApp renders Obsidian + Blue UI
           │
           ├──► User clicks "Set BootNext only"
           │       └──► platform::set_boot_next(id) ──► sudo -n bootswitch-helper set-next <id>
           │                                             └──► refresh state & show armed banner
           │
           ├──► User clicks "Reset"
           │       └──► platform::clear_boot_next() ──► sudo -n bootswitch-helper clear-next
           │                                             └──► chattr -i + rm -f efivarfs BootNext
           │
           └──► User clicks "Restart to <Target>" (or countdown hits 0)
                   └──► platform::set_boot_next(id) ──► platform::reboot()
                                                         └──► systemctl reboot
```

---

## 4. Placement Rules for New Code
- Pure parsing/validation logic -> `src/uefi.rs` (always add unit tests).
- OS-specific CLI calls -> `src/platform/linux.rs` or `src/platform/windows.rs` (never leak `efibootmgr` or `bcdedit` commands into `src/app.rs`).
- New visible text -> `src/i18n.rs` (always add both `En` and `Id` translations).
- New color or spacing constant -> `src/theme.rs` (never hardcode random hex values inside `src/app.rs`).