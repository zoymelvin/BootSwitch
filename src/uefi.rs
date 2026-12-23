use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootEntry {
    pub id: String,
    pub label: String,
    pub description: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootState {
    pub current: Option<String>,
    pub next: Option<String>,
    pub timeout_secs: Option<u8>,
    pub order: Vec<String>,
    pub entries: HashMap<String, BootEntry>,
    pub linux_id: Option<String>,
    pub windows_id: Option<String>,
}

pub fn validate_boot_id(id: &str) -> bool {
    id.len() == 4 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn parse_efibootmgr(output: &str) -> Result<BootState, String> {
    let mut current = None;
    let mut next = None;
    let mut timeout_secs = None;
    let mut order = Vec::new();
    let mut entries = HashMap::new();
    let mut linux_id = None;
    let mut windows_id = None;

    for raw in output.lines() {
        let line = raw.trim_end();

        if let Some(v) = line.strip_prefix("BootCurrent:") {
            current = v.split_whitespace().next().map(str::to_string);
        } else if let Some(v) = line.strip_prefix("BootNext:") {
            next = v.split_whitespace().next().map(str::to_string);
        } else if let Some(v) = line.strip_prefix("Timeout:") {
            timeout_secs = v
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<u8>().ok());
        } else if let Some(v) = line.strip_prefix("BootOrder:") {
            order = v
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        } else if let Some(rest) = line.strip_prefix("Boot") {
            if rest.len() < 5 {
                continue;
            }
            let id = &rest[..4];
            if !validate_boot_id(id) {
                continue;
            }
            let sep = rest.as_bytes()[4];
            if sep != b'*' && !sep.is_ascii_whitespace() {
                continue;
            }
            let is_active = sep == b'*';
            let body = rest[5..].trim_start();
            let label_end = find_device_path(body).unwrap_or(body.len());
            let label = body[..label_end].trim().to_string();
            let description = body.to_string();

            let haystack = body.to_lowercase();
            if linux_id.is_none()
                && (haystack.contains("cachyos") || haystack.contains("grubx64.efi"))
            {
                linux_id = Some(id.to_string());
            }
            if windows_id.is_none()
                && (haystack.contains("windows boot manager") || haystack.contains("bootmgfw.efi"))
            {
                windows_id = Some(id.to_string());
            }

            entries.insert(
                id.to_string(),
                BootEntry {
                    id: id.to_string(),
                    label,
                    description,
                    is_active,
                },
            );
        }
    }

    Ok(BootState {
        current,
        next,
        timeout_secs,
        order,
        entries,
        linux_id,
        windows_id,
    })
}

fn find_device_path(s: &str) -> Option<usize> {
    let lower = s.to_ascii_lowercase();
    ["hd(", "pciroot(", "fv("]
        .iter()
        .filter_map(|needle| lower.find(needle))
        .min()
}

pub fn is_boot_order_hijacked(state: &BootState) -> bool {
    match (state.order.first(), &state.linux_id) {
        (Some(first), Some(linux_id)) => first != linux_id,
        _ => false,
    }
}

pub fn build_restore_order_cmd(state: &BootState) -> String {
    let mut restored = Vec::new();
    if let Some(linux_id) = &state.linux_id {
        restored.push(linux_id.clone());
    }
    for id in &state.order {
        if Some(id) == state.linux_id.as_ref() || Some(id) == state.windows_id.as_ref() {
            continue;
        }
        restored.push(id.clone());
    }
    if let Some(windows_id) = &state.windows_id {
        restored.push(windows_id.clone());
    }
    if restored.is_empty() {
        restored = state.order.clone();
    }
    format!("sudo efibootmgr -o {}", restored.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP_OUTPUT: &str = "BootCurrent: 0004\n\
Timeout: 1 seconds\n\
BootOrder: 0004,0000,0005\n\
Boot0000* Windows Boot Manager\tHD(1,GPT,fe8aaebc-28d1-4831-9082-8d391d01a7f6,0x1000,0x100000)/\\EFI\\MICROSOFT\\BOOT\\BOOTMGFW.EFI57494e444f5753000100000088000000780000004200430044004f0042004a004500430054003d007b00390064006500610038003600320063002d0035006300640064002d0034006500370030002d0061006300630031002d006600330032006200330034003400640034003700390035007d000000653e0100000010000000040000007fff0400\n\
Boot0004* cachyos\tHD(1,GPT,fe8aaebc-28d1-4831-9082-8d391d01a7f6,0x1000,0x100000)/\\EFI\\CACHYOS\\GRUBX64.EFI\n\
Boot0005* UEFI OS\tHD(1,GPT,fe8aaebc-28d1-4831-9082-8d391d01a7f6,0x1000,0x100000)/\\EFI\\BOOT\\BOOTX64.EFI0000424f";

    fn assert_clean_laptop_state(state: &BootState) {
        assert_eq!(state.current.as_deref(), Some("0004"));
        assert_eq!(state.timeout_secs, Some(1));
        assert_eq!(state.order, vec!["0004", "0000", "0005"]);
        assert_eq!(state.linux_id.as_deref(), Some("0004"));
        assert_eq!(state.windows_id.as_deref(), Some("0000"));

        let windows = state.entries.get("0000").expect("Boot0000 present");
        assert_eq!(windows.label, "Windows Boot Manager");
        let linux = state.entries.get("0004").expect("Boot0004 present");
        assert_eq!(linux.label, "cachyos");
        let uefi_os = state.entries.get("0005").expect("Boot0005 present");
        assert_eq!(uefi_os.label, "UEFI OS");
    }

    #[test]
    fn test_parse_laptop_output() {
        let state = parse_efibootmgr(LAPTOP_OUTPUT).unwrap();
        assert_eq!(state.next, None);
        assert_clean_laptop_state(&state);
    }

    #[test]
    fn test_parse_laptop_output_with_boot_next() {
        let with_next = format!("BootNext: 0000\n{LAPTOP_OUTPUT}");
        let state = parse_efibootmgr(&with_next).unwrap();
        assert_eq!(state.next.as_deref(), Some("0000"));
        assert_clean_laptop_state(&state);
    }

    #[test]
    fn test_parse_case_insensitive_device_path() {
        let output = "BootCurrent: 0001\nBootOrder: 0001\nBoot0001* My Linux\thd(1,gpt,x)/\\efi\\grubx64.efi\nBoot0002* Win\tPcIrOoT(1)/\\efi\\bootmgfw.efi";
        let state = parse_efibootmgr(output).unwrap();
        assert_eq!(state.entries["0001"].label, "My Linux");
        assert_eq!(state.entries["0002"].label, "Win");
        assert_eq!(state.linux_id.as_deref(), Some("0001"));
        assert_eq!(state.windows_id.as_deref(), Some("0002"));
    }

    #[test]
    fn test_validate_boot_id() {
        assert!(validate_boot_id("0000"));
        assert!(validate_boot_id("0a1F"));
        assert!(!validate_boot_id("000"));
        assert!(!validate_boot_id("00001"));
        assert!(!validate_boot_id("0000 -o"));
        assert!(!validate_boot_id(""));
        assert!(!validate_boot_id("00 0"));
        assert!(!validate_boot_id("gggg"));
    }

    #[test]
    fn test_is_boot_order_hijacked() {
        let linux_first = parse_efibootmgr(LAPTOP_OUTPUT).unwrap();
        assert!(!is_boot_order_hijacked(&linux_first));

        let hijacked = parse_efibootmgr(
            &LAPTOP_OUTPUT.replace("BootOrder: 0004,0000,0005", "BootOrder: 0000,0004,0005"),
        )
        .unwrap();
        assert!(is_boot_order_hijacked(&hijacked));
    }

    #[test]
    fn test_build_restore_order_cmd() {
        let hijacked = parse_efibootmgr(
            &LAPTOP_OUTPUT.replace("BootOrder: 0004,0000,0005", "BootOrder: 0000,0004,0005"),
        )
        .unwrap();
        assert_eq!(
            build_restore_order_cmd(&hijacked),
            "sudo efibootmgr -o 0004,0005,0000"
        );
    }
}
