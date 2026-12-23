# BootSwitch — Product Requirements Document (`prd.md`)

## 1. Problem Statement
On a dual-boot laptop running **CachyOS Linux** and **Windows 11**, switching from one OS to the other requires rebooting, waiting for POST, and manually selecting the target OS inside GRUB. The user wants a fast, minimalist, native **full-Rust** desktop utility where clicking the other OS immediately sets a one-shot UEFI `BootNext` and reboots—**without ever altering GRUB or permanent `BootOrder`**.

## 2. Target User & Platform
- **User:** Single power user operating a dual-boot laptop (CachyOS Linux KDE Plasma + Windows 11).
- **Default Language:** English (`EN`), with live toggle to Indonesian (`ID`).
- **Elevation Model:**
  - CachyOS: `sudo -n` + root-owned `/usr/local/bin/bootswitch-helper` (`NOPASSWD`) for true 1-click switching without password prompts.
  - Windows 11 (Phase 5): UAC manifest (`requireAdministrator`).

---

## 3. Core Product Principles
1. **GRUB Safety First:** Every cold boot (power off -> power on) must still show GRUB normally. `BootNext` is cleared automatically by UEFI after a single boot.
2. **True Native Utility Feel:** Ultra-compact desktop window (`620px` Full / `420px` Compact), zero web-dashboard chrome, zero sidebar, zero AI-slop gradients/glows.
3. **1-Click Speed with Safety Valves:** Default click restarts immediately to the target OS, while secondary options (`Set BootNext only`, `5s countdown`, `Dry Run`) prevent accidental data loss.
4. **Zero Fragility:** Never rely on `efibootmgr -N` on Linux (known bug on v18 on this hardware). Always validate 4-hex Boot IDs before passing them to any privileged helper.

---

## 4. MVP Scope (v1.0 — CachyOS First)

### 4.1 Must-Have Features (In Scope)
| ID | Feature | Description |
| :--- | :--- | :--- |
| **F1** | Dual Equal OS Cards | Display **strictly 2 equal-size cards side-by-side**: `CachyOS` (left) and `Windows 11` (right). Show active green dot on current OS, steel-blue border + check badge on selected target OS, and `BootXXXX` ID metadata. |
| **F2** | Auto-Detect UEFI State | Read `/usr/bin/efibootmgr` (unprivileged) on startup to detect `BootCurrent`, `BootNext`, `BootOrder`, `linux_id` (`0004`), and `windows_id` (`0000`). |
| **F3** | Primary Split Button | Full-width `#2E5A88` split button labeled `Restart to <Target OS>` (with `↵` shortcut hint). Chevron opens secondary menu. |
| **F4** | Set `BootNext` Only | Arms UEFI `BootNext` for 1× next boot without rebooting now. Displays an inline banner with a **`Reset`** button. |
| **F5** | Reset `BootNext` | Clears `BootNext` using `efivarfs` (`chattr -i` + `rm -f` via helper) — never `efibootmgr -N`. |
| **F6** | Inline 5s Countdown | Optional countdown mode that animates a progress bar directly inside the split button. Clicking the button or pressing `Esc` cancels immediately. |
| **F7** | Dry Run Preview | View-only panel displaying exact shell commands that will execute, plus confirmation that `BootOrder` is untouched and `BootNext` auto-clears. Includes Copy button. |
| **F8** | `BootOrder` Hijack Warning | Passive amber banner shown **only** when `BootOrder[0]` is no longer CachyOS (e.g., after a Windows Update), with a **`Copy Fix`** button (`sudo efibootmgr -o 0004,0000`). |
| **F9** | Full & Compact Modes | Titlebar toggle switches cleanly between **Full (`620px`)** and **Compact (`420px`)** windows. |
| **F10** | Settings View | Compact inline view (same window frame) for: `EN | ID` language, default click action (`Restart Immediately` / `Countdown 5s`), manual Boot ID overrides, and active command preview + Copy. |
| **F11** | Keyboard Navigation | `ArrowLeft` / `ArrowRight` / `Tab` toggles target OS, `Enter` executes primary action, `Esc` cancels countdown or closes Settings/Dry Run. |
| **F12** | Root Helper + Sudoers Installer | Strict POSIX helper (`scripts/bootswitch-helper`) with `install-helper.sh` and `uninstall-helper.sh` validated by `visudo -cf`. |

### 4.2 Deferred Features (v2 / Out of Scope for v1)
- **System Tray / StatusNotifierItem** (deferred until v1 window + boot flow are battle-tested).
- **Windows 11 backend implementation** (`Phase 5`, waiting on `bcdedit /enum firmware` output).
- **Theme switcher inside app** (v1 locks **Obsidian + Blue** as the single clean theme; OLED Mono / Native Blue are optional v2).
- **Extra boot cards** (NO GRUB card, NO UEFI/BIOS Setup card inside the main selector).
- **Global hotkey daemon / auto-update / telemetry**.

---

## 5. Non-Goals & Constraints
- No Electron, Tauri, WebView, HTML/JS runtime, or browser engine.
- No network access, no background daemons, no telemetry.
- No automatic execution of `efibootmgr -o` (even in the hijack warning banner, the app only offers **`Copy Fix`** for the user to inspect and run manually).

---

## 6. Acceptance Criteria for v1 Release
1. `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` all pass.
2. App opens on CachyOS KDE Plasma showing `CachyOS` (`Boot0004`, Active) on the left and `Windows 11` (`Boot0000`, Selected) on the right.
3. Clicking **`Set BootNext only`** writes `BootNext: 0000` (verified via `efibootmgr`), and clicking **`Reset`** completely removes `BootNext` without error.
4. Clicking **`Restart to Windows 11`** reboots straight into Windows 11 in one click without showing GRUB.
5. Shutting down and cold-booting the laptop still displays GRUB normally with `BootOrder: 0004,0000,0005`.