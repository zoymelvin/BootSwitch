# BootSwitch — Visual Design System (`design.md`)

> **Locked Aesthetic:** **Obsidian + Blue** — True-neutral matte grayscale surfaces (`R=G=B`, zero blue tint on backgrounds/cards), solid steel blue accent `#2E5A88`, flat desktop utility geometry, zero gradients, zero neon glows, zero "AI slop".

---

## 1. Exact Color Palette (`src/theme.rs`)

| Token | Hex | RGB | Usage |
| :--- | :--- | :--- | :--- |
| `BG_WINDOW` | `#111111` | `(17, 17, 17)` | Main application window fill |
| `BG_CHROME` | `#0E0E0E` | `(14, 14, 14)` | Titlebar & thin bottom status footer |
| `BORDER_WINDOW` | `#262626` | `(38, 38, 38)` | Outer window 1px border |
| `BORDER_DIVIDER` | `#222222` | `(34, 34, 34)` | Hairline horizontal dividers & subtle badges |
| `BG_CARD` | `#161616` | `(22, 22, 22)` | Default unselected OS card |
| `BG_CARD_ACTIVE` | `#131313` | `(19, 19, 19)` | Currently running OS card |
| `BG_CARD_HOVER` | `#1B1B1B` | `(27, 27, 27)` | Card hover state |
| `BG_CARD_SELECTED` | `#1A1A1A` | `(26, 26, 26)` | Selected boot target OS card (pure neutral!) |
| `BORDER_CARD` | `#242424` | `(36, 36, 36)` | Default card 1px border |
| `BORDER_CARD_SELECTED` | `#4E76A1` | `(78, 118, 161)` | Selected target OS card border |
| `BTN_BG` | `#2E5A88` | `(46, 90, 136)` | Primary split button solid fill |
| `BTN_HOVER` | `#37689B` | `(55, 104, 155)` | Primary split button hover fill |
| `BTN_FG` | `#F5F7FA` | `(245, 247, 250)` | Primary split button label |
| `BADGE_CHECK_BG` | `#3B6C9E` | `(59, 108, 158)` | Small top-right check badge on selected card |
| `ACCENT_TEXT` | `#7AA2CC` | `(122, 162, 204)` | Subtle target / armed `BootNext` text |
| `DOT_ACTIVE` | `#439E6A` | `(67, 158, 106)` | 6px active OS status dot (no glow) |
| `TEXT_PRIMARY` | `#F2F2F2` | `(242, 242, 242)` | Headings, active labels, selected OS title |
| `TEXT_SECONDARY` | `#9A9A9A` | `(154, 154, 154)` | Unselected labels, footer status |
| `TEXT_MUTED` | `#666666` | `(102, 102, 102)` | Boot IDs, keyboard hints, inactive icons |
| `WARN_BG` | `#1A1610` | `(26, 22, 16)` | `BootOrder` hijack banner background |
| `WARN_BORDER` | `#4A3920` | `(74, 57, 32)` | `BootOrder` hijack banner border |
| `WARN_TEXT` | `#D4A359` | `(212, 163, 89)` | `BootOrder` hijack banner text |

---

## 2. Typography
- **UI Sans:** `Inter` (Regular `400`, SemiBold `600`) — embed TTFs in Phase 4.
- **Monospace:** `JetBrains Mono` (Regular `400`) — used strictly for Boot IDs (`Boot0000`, `Boot0004`), shell command previews, `UEFI` pill, `↵` hint, and `NOPASSWD`/`Admin` badge.
- **Scale:**
  - Titlebar name: `13px` SemiBold
  - OS Card title: `14px` SemiBold
  - Primary split button: `13px` Medium
  - Body / Settings labels: `12px` Regular
  - Footer / Boot IDs / badges: `11px` (monospace badges `10px`)

---

## 3. Window Geometry & Spacing
| Mode | Window Width | Card Grid | Card Height | Card Gap | Body Padding |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Full** | `620px` | 2 equal columns (`1fr 1fr`) | `148px` | `14px` | `18px` |
| **Compact** | `420px` | 2 equal columns (`1fr 1fr`) | `120px` | `10px` | `14px` |

- **Titlebar height:** `40px`
- **Primary split button height:** `42px` (chevron section `40px` wide, `1px` vertical separator)
- **Status footer height:** `30px`
- **Corner radii:** Window `10px`, OS Cards `8px`, Split Button `6px`, Small buttons/badges/inputs `4px`.

---

## 4. Layout Rules (Strict)
1. **Strictly 2 equal-size OS cards side-by-side:** **CachyOS** on the left, **Windows 11** on the right.
2. **NO** sidebar, **NO** dashboard cards, **NO** extra GRUB/BIOS cards in the main selector.
3. **NO** gradients, **NO** drop-shadow glows on cards/buttons, **NO** blue tint on `#111111`/`#161616`/`#1A1A1A` surfaces.
4. Keep the bottom footer to a **single clean line**: left = `UEFI Ready • GRUB Safe • BootNext: Empty`, right = `NOPASSWD` (or `Admin`) badge.