pub fn read_state() -> Result<crate::uefi::BootState, String> {
    Err("Windows backend pending bcdedit sample".to_string())
}

pub fn set_boot_next(_id: &str) -> Result<(), String> {
    Err("Windows backend pending bcdedit sample".to_string())
}

pub fn clear_boot_next() -> Result<(), String> {
    Err("Windows backend pending bcdedit sample".to_string())
}

pub fn reboot() -> Result<(), String> {
    Err("Windows backend pending bcdedit sample".to_string())
}

pub fn has_privilege() -> bool {
    false
}

pub fn preview_commands(_target_id: &str) -> crate::platform::CommandPreview {
    let pending = "Windows backend pending bcdedit sample".to_string();
    crate::platform::CommandPreview {
        set_next: pending.clone(),
        clear_next: pending.clone(),
        reboot: pending.clone(),
        fix_boot_order: pending,
    }
}
