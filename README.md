<div align="center">
  <img src="BootSwitch.png" width="88" height="88" alt="BootSwitch Logo" />

  <h1>BootSwitch</h1>

  <p>
    <strong>Minimal one-shot UEFI dual-boot switcher for CachyOS &amp; Windows 11.</strong><br />
    Switch OS for the next reboot only—never touches <code>BootOrder</code> or <code>displayorder</code>.
  </p>

  <p>
    <a href="https://github.com/zoymelvin/BootSwitch/releases/latest">
      <img src="https://img.shields.io/github/v/release/zoymelvin/BootSwitch?style=flat-square&color=2563EB&label=Release" alt="Latest Release" />
    </a>
    <a href="https://github.com/zoymelvin/BootSwitch/actions">
      <img src="https://img.shields.io/github/actions/workflow/status/zoymelvin/BootSwitch/build.yml?style=flat-square&label=Windows%20Build" alt="Windows Build" />
    </a>
    <img src="https://img.shields.io/badge/Platform-CachyOS%20%7C%20Windows%2011-1E293B?style=flat-square" alt="Platform" />
    <img src="https://img.shields.io/badge/UEFI-BootNext%20Safe-10B981?style=flat-square" alt="UEFI BootNext Safe" />
  </p>

  <p>
    <a href="#features">Features</a> &middot;
    <a href="#safe-by-design">Safe by Design</a> &middot;
    <a href="#installation">Installation</a> &middot;
    <a href="#cli-flags">CLI Flags</a> &middot;
    <a href="#troubleshooting">Troubleshooting</a>
  </p>
</div>

<br />

<div align="center">
  <img src="assets/screenshots/preview-linux.png" width="680" alt="BootSwitch GUI Preview" />
  <br />
  <sub><em>Clean dark UI running on CachyOS (KDE Plasma / Wayland) — EN/ID toggle, compact layout, and embedded OS icons.</em></sub>
</div>

---

## Features

| Feature | Details |
| --- | --- |
| **One-shot switching** | Sets UEFI `BootNext` (Linux) or `bootsequence` (Windows) and reboots cleanly. |
| **Set BootNext only** | Stage the next OS via the split-button menu without rebooting immediately. |
| **Instant reset** | Clear a pending `BootNext` / `bootsequence` entry from the status banner. |
| **Restore-order helper** | Detects hijacked boot order and provides a copy-only recovery command—never runs it automatically. |
| **Clean native UI** | Dark minimalist layout with **EN / ID** toggle, **Compact Mode**, and embedded CachyOS &amp; Windows 11 icons. |

---

## Safe by Design

| Platform | Mechanism | Privilege Model | Default Boot Order |
| --- | --- | --- | --- |
| **CachyOS / Linux** | `efibootmgr -n <id>` via `/usr/local/bin/bootswitch-helper` | Strictly scoped `NOPASSWD` sudoers rule | **Never modified** (`BootOrder`) |
| **Windows 11** | `bcdedit /set "{fwbootmgr}" bootsequence "{guid}"` | UAC manifest (`requireAdministrator`) | **Never modified** (`displayorder`) |

---

## Installation

### CachyOS / Linux

```bash
# 1. Build release binary
cargo build --release

# 2. Install privileged helper & sudoers rule (validates via visudo)
sh scripts/install-helper.sh

# 3. Install desktop entry & application icon
sh scripts/install-desktop.sh
```

Launch **BootSwitch** from your application menu, or run `bootswitch` from a terminal.

### Windows 11

1. Download **`bootswitch.exe`** from [GitHub Releases](https://github.com/zoymelvin/BootSwitch/releases/latest).
2. Run it directly as a portable executable, **or** install it into `C:\Program Files\BootSwitch\` with a Start Menu shortcut (via PowerShell as Administrator):

```powershell
$src = "$env:USERPROFILE\Downloads\bootswitch.exe"
$dir = "$env:ProgramFiles\BootSwitch"
$dst = "$dir\bootswitch.exe"
$lnk = "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\BootSwitch.lnk"

New-Item -ItemType Directory -Path $dir -Force | Out-Null
Copy-Item -Path $src -Destination$dst -Force -ErrorAction Stop
Unblock-File -Path $dst

$ws = New-Object -ComObject WScript.Shell
$s = $ws.CreateShortcut($lnk)
$s.TargetPath =$dst
$s.WorkingDirectory =$dir
$s.IconLocation = "$dst,0"
$s.Description = "Dual-boot switcher for Windows and CachyOS"
$s.Save()
```

3. Approve the UAC elevation prompt on launch.

> **Note:** BootSwitch for Windows is GUI-first (no headless CLI switches yet).

---

## CLI Flags

GUI launch options supported by `bootswitch`:

| Flag | Description |
| --- | --- |
| `--compact` | Start in compact window layout |
| `--mock` | Preview Linux state with mock UEFI entries |
| `--mock-windows` | Preview Windows state with mock UEFI entries |
| `--mock-next` | Preview state with a pending `BootNext` entry |
| `--mock-hijacked` | Preview boot-order hijacked warning state |

Direct Linux helper usage (requires 4-digit hex boot IDs from `efibootmgr`, e.g., `0000` or `0004`):

```bash
sudo /usr/local/bin/bootswitch-helper set-next 0000
sudo /usr/local/bin/bootswitch-helper clear-next
```

---

## Troubleshooting

<details>
<summary><strong>Helper permission error on Linux</strong></summary>
<br />
Re-run the installer from the repository root (as your normal user with <code>sudo</code> access):

```bash
sh scripts/install-helper.sh
```
</details>

<details>
<summary><strong>Windows SmartScreen warning ("Windows protected your PC")</strong></summary>
<br />
Click <strong>More info → Run anyway</strong>, or run <code>Unblock-File "C:\Program Files\BootSwitch\bootswitch.exe"</code> in PowerShell as Administrator.
</details>

<details>
<summary><strong>GRUB menu still appears when rebooting into CachyOS</strong></summary>
<br />
This is expected when your CachyOS UEFI entry points to <code>GRUBX64.EFI</code>. <code>bootsequence</code> hands control from Windows directly to GRUB, which still displays its menu based on <code>GRUB_TIMEOUT</code> in <code>/etc/default/grub</code>.
</details>

<details>
<summary><strong>App doesn't appear in Windows Search after copying to Program Files</strong></summary>
<br />
Confirm the Start Menu shortcut exists in <code>shell:Common Programs</code> and verify the Windows Search service (<code>WSearch</code>) is running.
</details>

---

<div align="center">
  <sub>Built with Rust &amp; egui &middot; <a href="https://github.com/zoymelvin/BootSwitch/releases">Releases</a> &middot; <a href="https://github.com/zoymelvin/BootSwitch/issues">Issues</a></sub>
</div>
