use crate::platform::CommandPreview;
use crate::uefi::{BootState, parse_bcdedit_firmware, validate_windows_identifier};
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn bcdedit(args: &[&str]) -> Result<std::process::Output, String> {
    Command::new("bcdedit")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to execute bcdedit: {e}"))
}

fn output_text(output: &std::process::Output) -> String {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    format!("{stdout}\n{stderr}").trim().to_string()
}

pub fn read_state() -> Result<BootState, String> {
    let output = bcdedit(&["/enum", "firmware"])?;
    if !output.status.success() {
        let text = output_text(&output);
        if text.to_ascii_lowercase().contains("access is denied") {
            return Err(
                "bcdedit access denied. Restart BootSwitch as Administrator (UAC).".to_string(),
            );
        }
        return Err(format!(
            "bcdedit /enum firmware failed ({}): {}",
            output.status, text
        ));
    }

    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("bcdedit output not valid UTF-8: {e}"))?;
    let mut state = parse_bcdedit_firmware(&stdout)?;
    state.current = state.windows_id.clone().or_else(|| {
        state
            .entries
            .keys()
            .find(|id| id.eq_ignore_ascii_case("{bootmgr}"))
            .cloned()
    });
    Ok(state)
}

pub fn set_boot_next(id: &str) -> Result<(), String> {
    if !validate_windows_identifier(id) {
        return Err(format!("Invalid Windows boot identifier: {id}"));
    }
    let output = bcdedit(&["/set", "{fwbootmgr}", "bootsequence", id])?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "bcdedit set bootsequence failed ({}): {}",
            output.status,
            output_text(&output)
        ))
    }
}

pub fn clear_boot_next() -> Result<(), String> {
    let output = bcdedit(&["/deletevalue", "{fwbootmgr}", "bootsequence"])?;
    if output.status.success() {
        return Ok(());
    }
    let text = output_text(&output);
    if text.to_ascii_lowercase().contains("element not found") {
        return Ok(());
    }
    Err(format!(
        "bcdedit deletevalue bootsequence failed ({}): {}",
        output.status, text
    ))
}

pub fn reboot() -> Result<(), String> {
    let status = Command::new("shutdown")
        .args(["/r", "/t", "0"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("Failed to execute shutdown: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("shutdown failed with exit code: {status}"))
    }
}

pub fn has_privilege() -> bool {
    bcdedit(&["/enum", "{fwbootmgr}"])
        .map(|output| output.status.success())
        .unwrap_or(false)
}

pub fn preview_commands(target_id: &str) -> CommandPreview {
    CommandPreview {
        set_next: format!("bcdedit /set {{fwbootmgr}} bootsequence {target_id}"),
        clear_next: "bcdedit /deletevalue {fwbootmgr} bootsequence".to_string(),
        reboot: "shutdown /r /t 0".to_string(),
        fix_boot_order: "bcdedit /set {fwbootmgr} displayorder ...".to_string(),
    }
}
