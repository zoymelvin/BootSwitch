use crate::platform::CommandPreview;
use crate::uefi::{BootState, parse_efibootmgr};
use std::process::Command;

pub fn read_state() -> Result<BootState, String> {
    let output = Command::new("/usr/bin/efibootmgr")
        .output()
        .map_err(|e| format!("Failed to execute efibootmgr: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "efibootmgr failed with exit code: {}",
            output.status
        ));
    }

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("efibootmgr output not valid UTF-8: {}", e))?;

    parse_efibootmgr(&stdout)
}

pub fn set_boot_next(id: &str) -> Result<(), String> {
    if !crate::uefi::validate_boot_id(id) {
        return Err(format!("Invalid boot ID: {}", id));
    }

    let status = Command::new("sudo")
        .args(["-n", "/usr/local/bin/bootswitch-helper", "set-next", id])
        .status()
        .map_err(|e| format!("Failed to execute sudo: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("set_boot_next failed with exit code: {}", status))
    }
}

pub fn clear_boot_next() -> Result<(), String> {
    let status = Command::new("sudo")
        .args(["-n", "/usr/local/bin/bootswitch-helper", "clear-next"])
        .status()
        .map_err(|e| format!("Failed to execute sudo: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("clear_boot_next failed with exit code: {}", status))
    }
}

pub fn reboot() -> Result<(), String> {
    let status = Command::new("sudo")
        .args(["-n", "/usr/local/bin/bootswitch-helper", "reboot"])
        .status()
        .map_err(|e| format!("Failed to execute sudo: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("reboot failed with exit code: {}", status))
    }
}

pub fn has_privilege() -> bool {
    Command::new("sudo")
        .args(["-n", "-l", "/usr/local/bin/bootswitch-helper", "clear-next"])
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

pub fn preview_commands(target_id: &str) -> CommandPreview {
    CommandPreview {
        set_next: format!(
            "sudo -n /usr/local/bin/bootswitch-helper set-next {}",
            target_id
        ),
        clear_next: "sudo -n /usr/local/bin/bootswitch-helper clear-next".to_string(),
        reboot: "sudo -n /usr/local/bin/bootswitch-helper reboot".to_string(),
        fix_boot_order: "sudo efibootmgr -o ...".to_string(),
    }
}
