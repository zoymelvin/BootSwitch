# BootSwitch — Data & Persistence Schema (`database.md`)

> **Design Note:** BootSwitch is a lightweight local system utility. It does **NOT** use SQL/SQLite/PostgreSQL or any database server. Persistent state is limited to:
> 1. **One optional TOML config file** (`config.toml`)
> 2. **Volatile/hardware UEFI NVRAM variables** (managed by firmware)

---

## 1. User Configuration File (`config.toml`)
- **Linux path:** `$XDG_CONFIG_HOME/bootswitch/config.toml` (fallback: `~/.config/bootswitch/config.toml`)
- **Windows path (Phase 5):** `%APPDATA%\bootswitch\config.toml`

### Schema Definition
```toml
# BootSwitch user configuration (all fields optional; defaults apply if missing)

# UI language: "en" (default) or "id"
language = "en"

# Window mode: false = Full (620px), true = Compact (420px)
compact_mode = false

# Default primary button behavior: "direct" or "countdown"
default_action = "direct"

# Countdown duration in seconds when countdown mode is triggered
countdown_secs = 5

# Optional manual UEFI Boot ID overrides (4 ASCII hex digits, e.g. "0000")
# Leave commented / null to rely on auto-detection.
# windows_boot_id_override = "0000"
# linux_boot_id_override = "0004"
```

### Rust Struct Mapping (`src/config.rs`)
| Field | Rust Type | Default | Validation |
| :--- | :--- | :--- | :--- |
| `language` | `Lang` (`En` / `Id`) | `Lang::En` | Serde lowercase `"en"` / `"id"` |
| `compact_mode` | `bool` | `false` | Boolean |
| `default_action` | `DefaultAction` (`Direct` / `Countdown`) | `DefaultAction::Direct` | Serde lowercase `"direct"` / `"countdown"` |
| `countdown_secs` | `u8` | `5` | Clamp `1..=30` |
| `windows_boot_id_override` | `Option<String>` | `None` | Must satisfy `validate_boot_id()` if `Some` |
| `linux_boot_id_override` | `Option<String>` | `None` | Must satisfy `validate_boot_id()` if `Some` |

### Fault Tolerance Rules
- Missing file -> return `AppConfig::default()` silently (do not crash).
- Corrupt / unparseable TOML -> log warning to `stderr` and return `AppConfig::default()`.
- Save atomically (write temp file -> rename) or create parent directory via `std::fs::create_dir_all`.

---

## 2. UEFI NVRAM State Model (Read-Only View + Single-Shot Write)
| Variable | Access | Format | Verified Value (This Laptop) |
| :--- | :--- | :--- | :--- |
| `BootCurrent` | Read-only | 4-hex ID | `0004` |
| `BootOrder` | **READ-ONLY (NEVER WRITE)** | Comma-separated 4-hex IDs | `0004,0000,0005` |
| `BootNext` | Read / Set / Clear | 4-hex ID or absent | absent (empty) |
| `BootNext` efivarfs path | Clear target (Linux) | File | `/sys/firmware/efi/efivars/BootNext-8be4df61-93ca-11d2-aa0d-00e098032b8c` |