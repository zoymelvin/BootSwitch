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

    // Banners
    BootNextArmed,
    BootNextCleared,
    HijackDetected,
    DryRunMode,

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

    // Dry Run Dialog
    DryRunTitle,
    DryRunSetNext,
    DryRunClearNext,
    DryRunReboot,
    DryRunClose,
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

            UiString::BootNextArmed => "BootNext armed for next reboot",
            UiString::BootNextCleared => "BootNext cleared",
            UiString::HijackDetected => "⚠️ Boot order hijack detected!",
            UiString::DryRunMode => "🔧 Dry-run mode active",

            UiString::SettingsTitle => "Settings",
            UiString::LanguageLabel => "Language",
            UiString::CompactModeLabel => "Compact mode (420px)",
            UiString::DefaultActionLabel => "Default action",
            UiString::CountdownLabel => "Countdown seconds",
            UiString::OverrideIdsLabel => "Override boot IDs",
            UiString::UseNativeDecorationsLabel => "Use native window decorations",
            UiString::SaveSettings => "Save settings",

            UiString::PrivilegedMode => "✅ Privileged",
            UiString::UnprivilegedMode => "❌ Unprivileged",

            UiString::DryRunTitle => "Dry Run Commands",
            UiString::DryRunSetNext => "Set BootNext",
            UiString::DryRunClearNext => "Clear BootNext",
            UiString::DryRunReboot => "Reboot",
            UiString::DryRunClose => "Close",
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

            UiString::BootNextArmed => "BootNext siap untuk reboot berikutnya",
            UiString::BootNextCleared => "BootNext dihapus",
            UiString::HijackDetected => "⚠️ Urutan boot terdeteksi diubah!",
            UiString::DryRunMode => "🔧 Mode uji-coba aktif",

            UiString::SettingsTitle => "Pengaturan",
            UiString::LanguageLabel => "Bahasa",
            UiString::CompactModeLabel => "Mode ringkas (420px)",
            UiString::DefaultActionLabel => "Aksi default",
            UiString::CountdownLabel => "Detik hitung mundur",
            UiString::OverrideIdsLabel => "Atur ulang ID boot",
            UiString::UseNativeDecorationsLabel => "Gunakan dekorasi jendela bawaan",
            UiString::SaveSettings => "Simpan pengaturan",

            UiString::PrivilegedMode => "✅ Terprivilege",
            UiString::UnprivilegedMode => "❌ Tidak terprivilege",

            UiString::DryRunTitle => "Perintah Uji Coba",
            UiString::DryRunSetNext => "Setel BootNext",
            UiString::DryRunClearNext => "Hapus BootNext",
            UiString::DryRunReboot => "Reboot",
            UiString::DryRunClose => "Tutup",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_STRINGS: [UiString; 27] = [
        UiString::Title,
        UiString::Subtitle,
        UiString::CurrentBoot,
        UiString::NextBoot,
        UiString::BootOrder,
        UiString::SetBootNextOnly,
        UiString::ResetBootNext,
        UiString::RestartToTarget,
        UiString::BootNextArmed,
        UiString::BootNextCleared,
        UiString::HijackDetected,
        UiString::DryRunMode,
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
        UiString::DryRunTitle,
        UiString::DryRunSetNext,
        UiString::DryRunClearNext,
        UiString::DryRunReboot,
        UiString::DryRunClose,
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
            for string in ALL_STRINGS {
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
