#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "windows")]
pub mod windows;

#[derive(Debug)]
pub struct CommandPreview {
    pub set_next: String,
    pub clear_next: String,
    pub reboot: String,
    pub fix_boot_order: String,
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
compile_error!("Only Linux and Windows are supported");
