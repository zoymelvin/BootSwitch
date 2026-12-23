use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Lang {
    #[default]
    #[serde(rename = "en")]
    En,
    #[serde(rename = "id")]
    Id,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiString {
    // Main View
    Title,
    Subtitle,
    CurrentBoot,
    NextBoot,
    BootOrder,
    EntryLabel(&'static str),

    // Buttons
    SetBootNextOnly,
    ResetBootNext,
    RestartToTarget,
    RestartToWindows,
    RestartToCachyOs,
    RebootToGrub,
    ComingInPhase3,

    // Banners
    BootNextArmed,
    BootNextCleared,
    HijackDetected,
    LinuxHelperCommands,

    // Cards
    CurrentBadge,
    NotFound,
    SelectedTarget,
    Available,

    // Settings
    SettingsTitle,
    LanguageLabel,
    CompactModeLabel,
    DefaultActionLabel,
    CountdownLabel,
    OverrideIdsLabel,
    UseNativeDecorationsLabel,
    SaveSettings,

    // Status Bar
    PrivilegedMode,
    UnprivilegedMode,
    UefiReady,
    MockMode,
    GrubSafe,
    NoPasswd,
    HelperNeeded,
    BootNextEmpty,
    OrderPrefix,

    // Dry Run Dialog
    DryRunTitle,
    DryRunSetNext,
    DryRunClearNext,
    DryRunReboot,
    DryRunClose,

    // Phase 3: banners, popover, countdown, settings, dry run
    RestartingToFmt,
    CopyFix,
    CopySetup,
    ResetLabel,
    HelperNeededNotice,
    HijackFixNotice,
    BackLabel,
    GeneralTab,
    UefiTab,
    CommandsTab,
    WindowModeLabel,
    FullLabel,
    CompactLabel,
    InstantLabel,
    CountdownOptionLabel,
    FramelessLabel,
    NativeLabel,
    NativeFrameNote,
    SavedLabel,
    LinuxBootIdLabel,
    WindowsBootIdLabel,
    InvalidBootIdLabel,
    ClearOverrides,
    HelperStatusLabel,
    HelperInstalled,
    HelperNotInstalled,
    EvifarfsNote,
    CopyInstallCommand,
    DryRunPreviewTitle,
    BootOrderNotModifiedFmt,
    CopyCommands,
    BootCurrentLabel,
    BootNextLabel,
    BootOrderLabel,
    TimeoutLabel,
    DetectedEntriesLabel,
    NoneLabel,
    CountdownMenuFmt,
    DryRunMenuLabel,
    CopiedLabel,
    HelperMissingBanner,
    Admin,
    AdminNeeded,
    WindowsBcdeditCommands,
    UacNote,
    InvalidWindowsIdLabel,
}

pub struct I18n;

impl I18n {
    pub fn get(lang: Lang, string: UiString) -> &'static str {
        match lang {
            Lang::En => Self::english(string),
            Lang::Id => Self::indonesian(string),
        }
    }

    fn english(string: UiString) -> &'static str {
        match string {
            UiString::Title => "BootSwitch",
            UiString::Subtitle => "UEFI Boot Manager",
            UiString::CurrentBoot => "Current Boot",
            UiString::NextBoot => "Next Boot",
            UiString::BootOrder => "Boot Order",
            UiString::EntryLabel(label) => label,

            UiString::SetBootNextOnly => "Set BootNext only",
            UiString::ResetBootNext => "Reset BootNext",
            UiString::RestartToTarget => "Restart to target",
            UiString::RestartToWindows => "Restart to Windows 11",
            UiString::RestartToCachyOs => "Restart to CachyOS",
            UiString::RebootToGrub => "Reboot to GRUB",
            UiString::ComingInPhase3 => "Coming in Phase 3",

            UiString::BootNextArmed => "BootNext armed for next reboot",
            UiString::BootNextCleared => "BootNext cleared",
            UiString::HijackDetected => "Boot order hijack detected",
            UiString::LinuxHelperCommands => "Linux helper commands",

            UiString::CurrentBadge => "CURRENT",
            UiString::NotFound => "Not found",
            UiString::SelectedTarget => "Selected target",
            UiString::Available => "Available",

            UiString::SettingsTitle => "Settings",
            UiString::LanguageLabel => "Language",
            UiString::CompactModeLabel => "Compact Mode (420px)",
            UiString::DefaultActionLabel => "Default Action",
            UiString::CountdownLabel => "Countdown Seconds",
            UiString::OverrideIdsLabel => "Override Boot IDs",
            UiString::UseNativeDecorationsLabel => "Use Native Window Decorations",
            UiString::SaveSettings => "Save Settings",

            UiString::PrivilegedMode => "Privileged",
            UiString::UnprivilegedMode => "Unprivileged",
            UiString::UefiReady => "UEFI Ready",
            UiString::MockMode => "Mock Mode",
            UiString::GrubSafe => "GRUB Safe",
            UiString::NoPasswd => "NOPASSWD",
            UiString::HelperNeeded => "Helper Needed",
            UiString::BootNextEmpty => "BootNext: Empty",
            UiString::OrderPrefix => "Order:",

            UiString::DryRunTitle => "Dry Run Commands",
            UiString::DryRunSetNext => "Set BootNext",
            UiString::DryRunClearNext => "Clear BootNext",
            UiString::DryRunReboot => "Reboot",
            UiString::DryRunClose => "Close",

            UiString::RestartingToFmt => "Restarting to {} in {}s…",
            UiString::CopyFix => "Copy Fix",
            UiString::CopySetup => "Copy Setup",
            UiString::ResetLabel => "Reset",
            UiString::HelperNeededNotice => "Helper not installed. Real boot actions are disabled.",
            UiString::HijackFixNotice => "BootOrder was changed. Restore it manually (copy only):",
            UiString::BackLabel => "←",
            UiString::GeneralTab => "General",
            UiString::UefiTab => "UEFI",
            UiString::CommandsTab => "Commands",
            UiString::WindowModeLabel => "Window Mode",
            UiString::FullLabel => "Full",
            UiString::CompactLabel => "Compact",
            UiString::InstantLabel => "Instant",
            UiString::CountdownOptionLabel => "Countdown",
            UiString::FramelessLabel => "Frameless",
            UiString::NativeLabel => "Native",
            UiString::NativeFrameNote => {
                "Restart may be needed to apply the window frame on Wayland."
            }
            UiString::SavedLabel => "Saved",
            UiString::LinuxBootIdLabel => "Linux Boot ID",
            UiString::WindowsBootIdLabel => "Windows Boot ID",
            UiString::InvalidBootIdLabel => "Invalid 4-hex ID",
            UiString::ClearOverrides => "Clear Overrides",
            UiString::HelperStatusLabel => "Helper Status",
            UiString::HelperInstalled => "Installed",
            UiString::HelperNotInstalled => "Not installed",
            UiString::EvifarfsNote => {
                "Uses the /sys/firmware/efi/efivarfs workaround instead of efibootmgr -N."
            }
            UiString::CopyInstallCommand => "Copy Install Command",
            UiString::DryRunPreviewTitle => "Dry Run Preview",
            UiString::BootOrderNotModifiedFmt => "BootOrder ({}) will NOT be modified.",
            UiString::CopyCommands => "Copy Commands",
            UiString::BootCurrentLabel => "BootCurrent",
            UiString::BootNextLabel => "BootNext",
            UiString::BootOrderLabel => "BootOrder",
            UiString::TimeoutLabel => "Timeout",
            UiString::DetectedEntriesLabel => "Detected Entries",
            UiString::NoneLabel => "None",
            UiString::CountdownMenuFmt => "Restart with countdown ({}s)",
            UiString::DryRunMenuLabel => "Dry Run (preview commands)",
            UiString::CopiedLabel => "Copied to clipboard",
            UiString::HelperMissingBanner => "Helper missing: boot actions are disabled.",
            UiString::Admin => "Admin",
            UiString::AdminNeeded => "Admin Needed",
            UiString::WindowsBcdeditCommands => "Windows bcdedit commands",
            UiString::UacNote => "Runs elevated via UAC (requireAdministrator).",
            UiString::InvalidWindowsIdLabel => "Invalid Windows boot ID",
        }
    }

    fn indonesian(string: UiString) -> &'static str {
        match string {
            UiString::Title => "BootSwitch",
            UiString::Subtitle => "Pengelola Boot UEFI",
            UiString::CurrentBoot => "Boot Saat Ini",
            UiString::NextBoot => "Boot Selanjutnya",
            UiString::BootOrder => "Urutan Boot",
            UiString::EntryLabel(label) => label,

            UiString::SetBootNextOnly => "Setel BootNext saja",
            UiString::ResetBootNext => "Reset BootNext",
            UiString::RestartToTarget => "Restart ke target",
            UiString::RestartToWindows => "Restart ke Windows 11",
            UiString::RestartToCachyOs => "Restart ke CachyOS",
            UiString::RebootToGrub => "Reboot ke GRUB",
            UiString::ComingInPhase3 => "Hadir di Phase 3",

            UiString::BootNextArmed => "BootNext siap untuk reboot berikutnya",
            UiString::BootNextCleared => "BootNext dihapus",
            UiString::HijackDetected => "Urutan boot terdeteksi diubah",
            UiString::LinuxHelperCommands => "Perintah helper Linux",

            UiString::CurrentBadge => "CURRENT",
            UiString::NotFound => "Tidak ditemukan",
            UiString::SelectedTarget => "Target terpilih",
            UiString::Available => "Tersedia",

            UiString::SettingsTitle => "Pengaturan",
            UiString::LanguageLabel => "Bahasa",
            UiString::CompactModeLabel => "Mode ringkas (420px)",
            UiString::DefaultActionLabel => "Aksi default",
            UiString::CountdownLabel => "Detik hitung mundur",
            UiString::OverrideIdsLabel => "Atur ulang ID boot",
            UiString::UseNativeDecorationsLabel => "Gunakan dekorasi jendela bawaan",
            UiString::SaveSettings => "Simpan pengaturan",

            UiString::PrivilegedMode => "Terprivilege",
            UiString::UnprivilegedMode => "Tidak terprivilege",
            UiString::UefiReady => "UEFI Siap",
            UiString::MockMode => "Mode Mock",
            UiString::GrubSafe => "GRUB Aman",
            UiString::NoPasswd => "NOPASSWD",
            UiString::HelperNeeded => "Perlu Helper",
            UiString::BootNextEmpty => "BootNext: Kosong",
            UiString::OrderPrefix => "Order:",

            UiString::DryRunTitle => "Perintah Uji Coba",
            UiString::DryRunSetNext => "Setel BootNext",
            UiString::DryRunClearNext => "Hapus BootNext",
            UiString::DryRunReboot => "Reboot",
            UiString::DryRunClose => "Tutup",

            UiString::RestartingToFmt => "Restart ke {} dalam {}s…",
            UiString::CopyFix => "Salin Perbaikan",
            UiString::CopySetup => "Salin Setup",
            UiString::ResetLabel => "Reset",
            UiString::HelperNeededNotice => {
                "Helper belum terpasang. Aksi boot nyata dinonaktifkan."
            }
            UiString::HijackFixNotice => "Urutan Boot diubah. Pulihkan manual (hanya salin):",
            UiString::BackLabel => "←",
            UiString::GeneralTab => "Umum",
            UiString::UefiTab => "UEFI",
            UiString::CommandsTab => "Perintah",
            UiString::WindowModeLabel => "Mode Jendela",
            UiString::FullLabel => "Penuh",
            UiString::CompactLabel => "Ringkas",
            UiString::InstantLabel => "Instan",
            UiString::CountdownOptionLabel => "Hitung mundur",
            UiString::FramelessLabel => "Tanpa bingkai",
            UiString::NativeLabel => "Bawaan",
            UiString::NativeFrameNote => {
                "Restart mungkin diperlukan untuk menerapkan bingkai jendela di Wayland."
            }
            UiString::SavedLabel => "Tersimpan",
            UiString::LinuxBootIdLabel => "ID Boot Linux",
            UiString::WindowsBootIdLabel => "ID Boot Windows",
            UiString::InvalidBootIdLabel => "ID 4-hex tidak valid",
            UiString::ClearOverrides => "Hapus Override",
            UiString::HelperStatusLabel => "Status helper",
            UiString::HelperInstalled => "Terpasang",
            UiString::HelperNotInstalled => "Belum terpasang",
            UiString::EvifarfsNote => {
                "Memakai workaround /sys/firmware/efi/efivarfs, bukan efibootmgr -N."
            }
            UiString::CopyInstallCommand => "Salin perintah install",
            UiString::DryRunPreviewTitle => "Pratinjau Dry Run",
            UiString::BootOrderNotModifiedFmt => "BootOrder ({}) TIDAK akan diubah.",
            UiString::CopyCommands => "Salin Perintah",
            UiString::BootCurrentLabel => "BootCurrent",
            UiString::BootNextLabel => "BootNext",
            UiString::BootOrderLabel => "BootOrder",
            UiString::TimeoutLabel => "Timeout",
            UiString::DetectedEntriesLabel => "Entri terdeteksi",
            UiString::NoneLabel => "Kosong",
            UiString::CountdownMenuFmt => "Restart dengan hitung mundur ({}s)",
            UiString::DryRunMenuLabel => "Dry Run (pratinjau perintah)",
            UiString::CopiedLabel => "Disalin ke clipboard",
            UiString::HelperMissingBanner => "Helper tidak ada: aksi boot dinonaktifkan.",
            UiString::Admin => "Admin",
            UiString::AdminNeeded => "Perlu Admin",
            UiString::WindowsBcdeditCommands => "Perintah bcdedit Windows",
            UiString::UacNote => "Berjalan dengan elevasi UAC (requireAdministrator).",
            UiString::InvalidWindowsIdLabel => "ID boot Windows tidak valid",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_STRINGS: &[UiString] = &[
        UiString::Title,
        UiString::Subtitle,
        UiString::CurrentBoot,
        UiString::NextBoot,
        UiString::BootOrder,
        UiString::SetBootNextOnly,
        UiString::ResetBootNext,
        UiString::RestartToTarget,
        UiString::RestartToWindows,
        UiString::RestartToCachyOs,
        UiString::RebootToGrub,
        UiString::ComingInPhase3,
        UiString::BootNextArmed,
        UiString::BootNextCleared,
        UiString::HijackDetected,
        UiString::LinuxHelperCommands,
        UiString::CurrentBadge,
        UiString::NotFound,
        UiString::SelectedTarget,
        UiString::Available,
        UiString::SettingsTitle,
        UiString::LanguageLabel,
        UiString::CompactModeLabel,
        UiString::DefaultActionLabel,
        UiString::CountdownLabel,
        UiString::OverrideIdsLabel,
        UiString::UseNativeDecorationsLabel,
        UiString::SaveSettings,
        UiString::PrivilegedMode,
        UiString::UnprivilegedMode,
        UiString::UefiReady,
        UiString::MockMode,
        UiString::GrubSafe,
        UiString::NoPasswd,
        UiString::HelperNeeded,
        UiString::BootNextEmpty,
        UiString::OrderPrefix,
        UiString::DryRunTitle,
        UiString::DryRunSetNext,
        UiString::DryRunClearNext,
        UiString::DryRunReboot,
        UiString::DryRunClose,
        UiString::RestartingToFmt,
        UiString::CopyFix,
        UiString::CopySetup,
        UiString::ResetLabel,
        UiString::HelperNeededNotice,
        UiString::HijackFixNotice,
        UiString::BackLabel,
        UiString::GeneralTab,
        UiString::UefiTab,
        UiString::CommandsTab,
        UiString::WindowModeLabel,
        UiString::FullLabel,
        UiString::CompactLabel,
        UiString::InstantLabel,
        UiString::CountdownOptionLabel,
        UiString::FramelessLabel,
        UiString::NativeLabel,
        UiString::NativeFrameNote,
        UiString::SavedLabel,
        UiString::LinuxBootIdLabel,
        UiString::WindowsBootIdLabel,
        UiString::InvalidBootIdLabel,
        UiString::ClearOverrides,
        UiString::HelperStatusLabel,
        UiString::HelperInstalled,
        UiString::HelperNotInstalled,
        UiString::EvifarfsNote,
        UiString::CopyInstallCommand,
        UiString::DryRunPreviewTitle,
        UiString::BootOrderNotModifiedFmt,
        UiString::CopyCommands,
        UiString::BootCurrentLabel,
        UiString::BootNextLabel,
        UiString::BootOrderLabel,
        UiString::TimeoutLabel,
        UiString::DetectedEntriesLabel,
        UiString::NoneLabel,
        UiString::CountdownMenuFmt,
        UiString::DryRunMenuLabel,
        UiString::CopiedLabel,
        UiString::HelperMissingBanner,
        UiString::Admin,
        UiString::AdminNeeded,
        UiString::WindowsBcdeditCommands,
        UiString::UacNote,
        UiString::InvalidWindowsIdLabel,
    ];

    #[test]
    fn test_default_language_is_english() {
        assert_eq!(Lang::default(), Lang::En);
        assert_eq!(I18n::get(Lang::default(), UiString::Title), "BootSwitch");
    }

    #[test]
    fn test_english_and_indonesian_differ() {
        assert_ne!(
            I18n::get(Lang::En, UiString::Subtitle),
            I18n::get(Lang::Id, UiString::Subtitle)
        );
        assert_eq!(I18n::get(Lang::Id, UiString::SettingsTitle), "Pengaturan");
    }

    #[test]
    fn test_all_strings_non_empty() {
        for lang in [Lang::En, Lang::Id] {
            for &string in ALL_STRINGS {
                assert!(
                    !I18n::get(lang, string).is_empty(),
                    "empty string for {string:?} in {lang:?}"
                );
            }
        }
    }

    #[test]
    fn test_entry_label_passthrough() {
        assert_eq!(I18n::get(Lang::En, UiString::EntryLabel("Linux")), "Linux");
        assert_eq!(
            I18n::get(Lang::Id, UiString::EntryLabel("Windows")),
            "Windows"
        );
    }
}
