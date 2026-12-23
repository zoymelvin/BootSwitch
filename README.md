# BootSwitch

UEFI Boot Manager — change the boot device for the next reboot only. Safe by design: uses `BootNext` / `bootsequence` without modifying `BootOrder` or `displayorder`.

---

## Why it is safe

- **Linux**: one-shot `efibootmgr -n` via a NOPASSWD sudoers rule; never touches `BootOrder`.
- **Windows**: one-shot `bcdedit /set fwbootmgr bootsequence` via UAC `requireAdministrator`; never modifies `BootOrder`.

---

## Features

- **EN/ID language toggle** (persisted in config)
- **Compact mode** (toggles UI density)
- **Embedded CachyOS logo** (`os-cachyos.png`)
- **`Set BootNext only`** — `bootswitch-helper set-next <4-hex-id>` (Linux) or `bootsequence` (Windows)
- **`Reset`** — clears the pending boot entry (`clear-next` / delete `bootsequence`)
- **Copy-only restore-order helper** — `install-desktop.sh` copies the helper + writes a sudoers rule

---

## Installation & usage

### CachyOS / Linux

```bash
# 1. Build the binary
cargo build --release

# 2. Install the helper + sudoers rule (run as regular user via sudo)
sh scripts/install-helper.sh

# 3. Install desktop entry
sh scripts/install-desktop.sh
```

**Usage**: Run `bootswitch` to open the GUI, or use the CLI helper:

```bash
# Set boot next (4 hex digits, e.g. CACY for CachyOS)
sudo bootswitch-helper set-next CACY

# Clear pending boot
sudo bootswitch-helper clear-next

# Reboot
sudo bootswitch-helper reboot
```

### Windows 11

1. Download `bootswitch.exe` from the [GitHub Releases](https://github.com/9router/BootSwitch/releases) page.
2. Run it portable, or copy to `C:\Program Files\BootSwitch\` and create a Start Menu shortcut.
3. On first run, UAC will prompt for elevation (requireAdministrator in the manifest).

**Usage**: Click "Set BootNext" in the UI, or run from an elevated PowerShell:

```powershell
# Set boot next (replace GUID with your target)
bootswitch.exe --set-boot-next GUID

# Clear pending boot
bootswitch.exe --reset-boot
```

---

## CLI flags (from `src/main.rs`)

| Flag | Description |
|---|---|
| `--compact` | Compact UI mode |
| `--mock` / `--mock-windows` / `--mock-next` / `--mock-hijacked` | Debug mock modes |

---

## Troubleshooting

- **Helper permission / re-install**: Run `sh scripts/uninstall-helper.sh` then `sh scripts/install-helper.sh` as root.
- **Windows UAC / SmartScreen**: If SmartScreen blocks the executable, right-click → "More info → Run anyway". First run always triggers UAC prompt.
- **GRUB menu showing on reboot into CachyOS**: Ensure the EFI file path is correct in your firmware; BootNext only affects the *next* reboot, not the default boot order.

---

*If `LICENSE` exists in the repo, it is referenced here. Otherwise, see the project repository for licensing terms.*