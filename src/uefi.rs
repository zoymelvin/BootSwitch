use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootEntry {
    pub id: String,
    pub label: String,
    pub description: String,
    pub path: String,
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

pub fn validate_windows_identifier(id: &str) -> bool {
    if id.eq_ignore_ascii_case("{bootmgr}") {
        return true;
    }
    let bytes = id.as_bytes();
    if bytes.len() != 38 || bytes[0] != b'{' || bytes[37] != b'}' {
        return false;
    }
    for (i, &b) in bytes[1..37].iter().enumerate() {
        let is_dash = matches!(i, 8 | 13 | 18 | 23);
        if is_dash {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

pub fn short_boot_id(id: &str) -> String {
    if validate_boot_id(id) {
        return format!("Boot{id}");
    }
    if id.eq_ignore_ascii_case("{bootmgr}") {
        return id.to_string();
    }
    if validate_windows_identifier(id) {
        return format!("{{{}…{}}}", &id[1..5], &id[33..37]);
    }
    id.to_string()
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
                    path: String::new(),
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
    is_boot_order_hijacked_for(state, cfg!(target_os = "windows"))
}

pub fn is_boot_order_hijacked_for(state: &BootState, windows: bool) -> bool {
    match (state.order.first(), &state.linux_id) {
        (Some(first), Some(linux_id)) => {
            if windows {
                !first.eq_ignore_ascii_case(linux_id)
            } else {
                first != linux_id
            }
        }
        _ => false,
    }
}

pub fn parse_bcdedit_firmware(output: &str) -> Result<BootState, String> {
    let mut state = BootState {
        current: None,
        next: None,
        timeout_secs: None,
        order: Vec::new(),
        entries: HashMap::new(),
        linux_id: None,
        windows_id: None,
    };

    let mut block: Vec<&str> = Vec::new();
    let mut blocks: Vec<Vec<&str>> = Vec::new();
    for raw in output.lines() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            if !block.is_empty() {
                blocks.push(std::mem::take(&mut block));
            }
        } else {
            block.push(line);
        }
    }
    if !block.is_empty() {
        blocks.push(block);
    }

    for lines in blocks {
        let mut identifier = String::new();
        let mut description = String::new();
        let mut path = String::new();
        let mut displayorder = String::new();
        let mut bootsequence = String::new();
        let mut timeout_raw = String::new();
        let mut current_key: Option<&str> = None;

        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if idx == 0 || trimmed.chars().all(|c| c == '-') {
                continue;
            }
            if line.starts_with(' ') || line.starts_with('\t') {
                match current_key {
                    Some("displayorder") => {
                        displayorder.push(' ');
                        displayorder.push_str(trimmed);
                    }
                    Some("bootsequence") if bootsequence.is_empty() => {
                        bootsequence.push_str(trimmed);
                    }
                    _ => {}
                }
                continue;
            }
            let mut parts = trimmed.splitn(2, char::is_whitespace);
            let key = parts.next().unwrap_or("");
            let value = parts.next().unwrap_or("").trim();
            let key_lower = key.to_ascii_lowercase();
            current_key = match key_lower.as_str() {
                "identifier" => Some("identifier"),
                "description" => Some("description"),
                "path" => Some("path"),
                "displayorder" => Some("displayorder"),
                "bootsequence" => Some("bootsequence"),
                "timeout" => Some("timeout"),
                _ => None,
            };
            match key_lower.as_str() {
                "identifier" => identifier = value.to_string(),
                "description" => description = value.to_string(),
                "path" => path = value.to_string(),
                "displayorder" => displayorder = value.to_string(),
                "bootsequence" => bootsequence = value.to_string(),
                "timeout" => timeout_raw = value.to_string(),
                _ => {}
            }
        }

        if identifier.eq_ignore_ascii_case("{fwbootmgr}") {
            state.order = braced_tokens(&displayorder);
            state.next = braced_tokens(&bootsequence).into_iter().next();
            state.timeout_secs = timeout_raw
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u32>().ok())
                .and_then(|v| u8::try_from(v).ok());
            continue;
        }

        if identifier.is_empty() {
            continue;
        }

        let haystack_label = description.to_ascii_lowercase();
        let haystack_path = path.to_ascii_lowercase();
        if state.linux_id.is_none()
            && (haystack_label.contains("cachyos") || haystack_path.contains("grubx64.efi"))
        {
            state.linux_id = Some(identifier.clone());
        }
        if state.windows_id.is_none()
            && (identifier.eq_ignore_ascii_case("{bootmgr}")
                || haystack_label.contains("windows boot manager")
                || haystack_path.contains("bootmgfw.efi"))
        {
            state.windows_id = Some(identifier.clone());
        }

        let entry = BootEntry {
            id: identifier.clone(),
            label: if description.is_empty() {
                identifier.clone()
            } else {
                description
            },
            description: path.clone(),
            path,
            is_active: true,
        };
        state.entries.insert(identifier, entry);
    }

    Ok(state)
}

fn braced_tokens(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut rest = input;
    while let Some(start) = rest.find('{') {
        let after = &rest[start..];
        let Some(end) = after.find('}') else {
            break;
        };
        tokens.push(after[..=end].to_string());
        rest = &after[end + 1..];
    }
    tokens
}

pub fn build_restore_order_cmd(state: &BootState) -> String {
    build_restore_order_cmd_for(state, cfg!(target_os = "windows"))
}

pub fn build_restore_order_cmd_for(state: &BootState, windows: bool) -> String {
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
    if windows {
        format!(
            "bcdedit /set {{fwbootmgr}} displayorder {}",
            restored.join(" ")
        )
    } else {
        format!("sudo efibootmgr -o {}", restored.join(","))
    }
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

    #[test]
    fn test_validate_windows_identifier() {
        assert!(validate_windows_identifier("{bootmgr}"));
        assert!(validate_windows_identifier("{BOOTMGR}"));
        assert!(validate_windows_identifier(
            "{9dea862c-5cdd-4e70-acc1-f32b344d4795}"
        ));
        assert!(validate_windows_identifier(
            "{9DEA862C-5CDD-4E70-ACC1-F32B344D4795}"
        ));
        assert!(!validate_windows_identifier("0000"));
        assert!(!validate_windows_identifier("{bad}"));
        assert!(!validate_windows_identifier(
            "{9dea862c-5cdd-4e70-acc1-f32b344d4795} && calc"
        ));
        assert!(!validate_windows_identifier(""));
    }

    #[test]
    fn test_short_boot_id() {
        assert_eq!(short_boot_id("0004"), "Boot0004");
        assert_eq!(short_boot_id("{bootmgr}"), "{bootmgr}");
        assert_eq!(
            short_boot_id("{9dea862c-5cdd-4e70-acc1-f32b344d4795}"),
            "{9dea…4795}"
        );
    }

    const BCDEDIT_OUTPUT: &str = r#"Firmware Boot Manager
---------------------
identifier              {fwbootmgr}
displayorder            {12345678-1234-1234-1234-123456789abc}
                        {bootmgr}
                        {aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}
timeout                 1
bootsequence            {12345678-1234-1234-1234-123456789abc}

Windows Boot Manager
--------------------
identifier              {bootmgr}
device                  partition=\Device\HarddiskVolume1
path                    \EFI\MICROSOFT\BOOT\BOOTMGFW.EFI
description             Windows Boot Manager

Firmware Application
--------------------
identifier              {12345678-1234-1234-1234-123456789abc}
device                  partition=\Device\HarddiskVolume1
path                    \EFI\CACHYOS\GRUBX64.EFI
description             cachyos

Firmware Application
--------------------
identifier              {aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}
device                  partition=\Device\HarddiskVolume1
path                    \EFI\BOOT\BOOTX64.EFI
description             UEFI OS
"#;

    const BCDEDIT_REAL_OUTPUT: &str = r#"Firmware Boot Manager
---------------------
identifier              {fwbootmgr}
displayorder            {a5198228-f4c0-11f1-9cdd-ada50da86f4d}
                        {bootmgr}
                        {a5198229-f4c0-11f1-9cdd-ada50da86f4d}
timeout                 1

Windows Boot Manager
--------------------
identifier              {bootmgr}
device                  partition=\Device\HarddiskVolume4
path                    \EFI\MICROSOFT\BOOT\BOOTMGFW.EFI
description             Windows Boot Manager
locale                  en-US
inherit                 {globalsettings}
default                 {current}
resumeobject            {a519822f-f4c0-11f1-9cdd-ada50da86f4d}
displayorder            {current}
toolsdisplayorder       {memdiag}
timeout                 30

Firmware Application (101fffff)
-------------------------------
identifier              {a5198228-f4c0-11f1-9cdd-ada50da86f4d}
device                  partition=\Device\HarddiskVolume4
path                    \EFI\CACHYOS\GRUBX64.EFI
description             cachyos

Firmware Application (101fffff)
-------------------------------
identifier              {a5198229-f4c0-11f1-9cdd-ada50da86f4d}
device                  partition=\Device\HarddiskVolume4
path                    \EFI\BOOT\BOOTX64.EFI
description             UEFI OS"#;

    fn make_variant_b() -> String {
        let mut output = BCDEDIT_REAL_OUTPUT.to_string();
        // Insert bootsequence between last displayorder continuation line and timeout
        output = output.replace(
            "displayorder            {a5198228-f4c0-11f1-9cdd-ada50da86f4d}\n                        {bootmgr}\n                        {a5198229-f4c0-11f1-9cdd-ada50da86f4d}\ntimeout                 1",
            "displayorder            {a5198228-f4c0-11f1-9cdd-ada50da86f4d}\n                        {bootmgr}\n                        {a5198229-f4c0-11f1-9cdd-ada50da86f4d}\nbootsequence            {a5198228-f4c0-11f1-9cdd-ada50da86f4d}\ntimeout                 1"
        );
        output
    }

    fn make_variant_c() -> String {
        let mut output = BCDEDIT_REAL_OUTPUT.to_string();
        // Swap order: bootmgr first (hijacked)
        output = output.replace(
            "displayorder            {a5198228-f4c0-11f1-9cdd-ada50da86f4d}\n                        {bootmgr}\n                        {a5198229-f4c0-11f1-9cdd-ada50da86f4d}",
            "displayorder            {bootmgr}\n                        {a5198228-f4c0-11f1-9cdd-ada50da86f4d}\n                        {a5198229-f4c0-11f1-9cdd-ada50da86f4d}"
        );
        output
    }

    #[test]
    fn test_parse_real_output_variant_a() {
        let state = parse_bcdedit_firmware(BCDEDIT_REAL_OUTPUT).unwrap();
        assert_eq!(state.next, None);
        assert_eq!(
            state.order,
            vec![
                "{a5198228-f4c0-11f1-9cdd-ada50da86f4d}",
                "{bootmgr}",
                "{a5198229-f4c0-11f1-9cdd-ada50da86f4d}"
            ]
        );
        assert_eq!(state.timeout_secs, Some(1));
        assert_eq!(
            state.linux_id.as_deref(),
            Some("{a5198228-f4c0-11f1-9cdd-ada50da86f4d}")
        );
        assert_eq!(state.windows_id.as_deref(), Some("{bootmgr}"));
        assert_eq!(
            short_boot_id("{a5198228-f4c0-11f1-9cdd-ada50da86f4d}"),
            "{a519…6f4d}"
        );
        assert!(!is_boot_order_hijacked_for(&state, true));
    }

    #[test]
    fn test_parse_real_output_variant_b() {
        let output = make_variant_b();
        let state = parse_bcdedit_firmware(&output).unwrap();
        assert_eq!(
            state.next.as_deref(),
            Some("{a5198228-f4c0-11f1-9cdd-ada50da86f4d}")
        );
        assert_eq!(
            state.order,
            vec![
                "{a5198228-f4c0-11f1-9cdd-ada50da86f4d}",
                "{bootmgr}",
                "{a5198229-f4c0-11f1-9cdd-ada50da86f4d}"
            ]
        );
        assert_eq!(state.timeout_secs, Some(1));
        assert_eq!(
            state.linux_id.as_deref(),
            Some("{a5198228-f4c0-11f1-9cdd-ada50da86f4d}")
        );
        assert_eq!(state.windows_id.as_deref(), Some("{bootmgr}"));
        assert!(!is_boot_order_hijacked_for(&state, true));
    }

    #[test]
    fn test_parse_real_output_variant_c() {
        let output = make_variant_c();
        let state = parse_bcdedit_firmware(&output).unwrap();
        assert_eq!(state.next, None);
        assert_eq!(
            state.order,
            vec![
                "{bootmgr}",
                "{a5198228-f4c0-11f1-9cdd-ada50da86f4d}",
                "{a5198229-f4c0-11f1-9cdd-ada50da86f4d}"
            ]
        );
        assert_eq!(state.timeout_secs, Some(1));
        assert_eq!(
            state.linux_id.as_deref(),
            Some("{a5198228-f4c0-11f1-9cdd-ada50da86f4d}")
        );
        assert_eq!(state.windows_id.as_deref(), Some("{bootmgr}"));
        assert!(is_boot_order_hijacked_for(&state, true));
        assert_eq!(
            build_restore_order_cmd_for(&state, true),
            "bcdedit /set {fwbootmgr} displayorder {a5198228-f4c0-11f1-9cdd-ada50da86f4d} {a5198229-f4c0-11f1-9cdd-ada50da86f4d} {bootmgr}"
        );
    }

    #[test]
    fn test_parse_with_crlf() {
        let output = BCDEDIT_REAL_OUTPUT.replace('\n', "\r\n");
        let state = parse_bcdedit_firmware(&output).unwrap();
        assert_eq!(state.order.len(), 3);
        assert_eq!(state.timeout_secs, Some(1));
    }

    #[test]
    fn test_parse_bcdedit_firmware_with_bootsequence() {
        let state = parse_bcdedit_firmware(BCDEDIT_OUTPUT).unwrap();
        assert_eq!(
            state.linux_id.as_deref(),
            Some("{12345678-1234-1234-1234-123456789abc}")
        );
        assert_eq!(state.windows_id.as_deref(), Some("{bootmgr}"));
        assert_eq!(
            state.order,
            vec![
                "{12345678-1234-1234-1234-123456789abc}",
                "{bootmgr}",
                "{aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}"
            ]
        );
        assert_eq!(
            state.next.as_deref(),
            Some("{12345678-1234-1234-1234-123456789abc}")
        );
        assert_eq!(state.timeout_secs, Some(1));
        assert_eq!(
            state.entries["{12345678-1234-1234-1234-123456789abc}"].label,
            "cachyos"
        );
        assert_eq!(
            state.entries["{12345678-1234-1234-1234-123456789abc}"].path,
            "\\EFI\\CACHYOS\\GRUBX64.EFI"
        );
        assert_eq!(state.entries["{bootmgr}"].label, "Windows Boot Manager");
        assert_eq!(
            state.entries["{aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee}"].label,
            "UEFI OS"
        );
        assert!(!is_boot_order_hijacked_for(&state, true));
        assert_eq!(
            build_restore_order_cmd_for(&state, true),
            "bcdedit /set {fwbootmgr} displayorder {12345678-1234-1234-1234-123456789abc} {aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee} {bootmgr}"
        );
    }

    #[test]
    fn test_parse_bcdedit_firmware_without_bootsequence_and_hijacked() {
        let output = BCDEDIT_OUTPUT
            .replace('\n', "\r\n")
            .replace(
                "bootsequence            {12345678-1234-1234-1234-123456789abc}\r\n",
                "",
            )
            .replace(
                "displayorder            {12345678-1234-1234-1234-123456789abc}\r\n                        {bootmgr}",
                "displayorder            {bootmgr}\r\n                        {12345678-1234-1234-1234-123456789abc}",
            );
        let state = parse_bcdedit_firmware(&output).unwrap();
        assert_eq!(state.next, None);
        assert!(is_boot_order_hijacked_for(&state, true));
        assert_eq!(
            build_restore_order_cmd_for(&state, true),
            "bcdedit /set {fwbootmgr} displayorder {12345678-1234-1234-1234-123456789abc} {aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee} {bootmgr}"
        );
    }
}
