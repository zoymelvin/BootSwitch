use crate::i18n::Lang;
use crate::uefi::{validate_boot_id, validate_windows_identifier};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DefaultAction {
    #[default]
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "countdown")]
    Countdown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: Lang,
    pub compact_mode: bool,
    pub default_action: DefaultAction,
    pub countdown_secs: u8,
    pub use_native_decorations: bool,
    pub windows_boot_id_override: Option<String>,
    pub linux_boot_id_override: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: Lang::En,
            compact_mode: false,
            default_action: DefaultAction::Direct,
            countdown_secs: 5,
            use_native_decorations: false,
            windows_boot_id_override: None,
            linux_boot_id_override: None,
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        Self::load_from(&config_path())
    }

    pub fn load_from(path: &Path) -> Self {
        let content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(e) => {
                eprintln!("Warning: cannot read {}: {e}", path.display());
                return Self::default();
            }
        };

        match toml::from_str::<AppConfig>(&content) {
            Ok(mut config) => {
                config.countdown_secs = config.countdown_secs.clamp(3, 15);
                config.windows_boot_id_override =
                    sanitize_override_for_os(config.windows_boot_id_override);
                config.linux_boot_id_override =
                    sanitize_override_for_os(config.linux_boot_id_override);
                config
            }
            Err(e) => {
                eprintln!("Warning: invalid config {}: {e}", path.display());
                Self::default()
            }
        }
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&config_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
        }

        let mut clean = self.clone();
        clean.countdown_secs = clean.countdown_secs.clamp(3, 15);
        clean.windows_boot_id_override = sanitize_override_for_os(clean.windows_boot_id_override);
        clean.linux_boot_id_override = sanitize_override_for_os(clean.linux_boot_id_override);

        let content =
            toml::to_string_pretty(&clean).map_err(|e| format!("serialize config: {e}"))?;

        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, content).map_err(|e| format!("write config tmp: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| format!("rename config tmp: {e}"))?;
        Ok(())
    }
}

fn sanitize_override(value: Option<String>, windows: bool) -> Option<String> {
    value.filter(|id| {
        if windows {
            validate_windows_identifier(id)
        } else {
            validate_boot_id(id)
        }
    })
}

fn sanitize_override_for_os(value: Option<String>) -> Option<String> {
    sanitize_override(value, cfg!(target_os = "windows"))
}

fn config_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA")
        && !appdata.is_empty()
    {
        return PathBuf::from(appdata)
            .join("bootswitch")
            .join("config.toml");
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("bootswitch").join("config.toml");
    }
    let home = std::env::var_os("HOME").unwrap_or_default();
    PathBuf::from(home)
        .join(".config")
        .join("bootswitch")
        .join("config.toml")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_default_config() {
        let c = AppConfig::default();
        assert_eq!(c.language, Lang::En);
        assert!(!c.compact_mode);
        assert_eq!(c.default_action, DefaultAction::Direct);
        assert_eq!(c.countdown_secs, 5);
        assert!(!c.use_native_decorations);
        assert_eq!(c.windows_boot_id_override, None);
        assert_eq!(c.linux_boot_id_override, None);
    }

    #[test]
    fn test_toml_round_trip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("bootswitch").join("config.toml");

        let original = AppConfig {
            language: Lang::Id,
            compact_mode: true,
            default_action: DefaultAction::Countdown,
            countdown_secs: 10,
            use_native_decorations: false,
            windows_boot_id_override: Some("0000".to_string()),
            linux_boot_id_override: Some("0004".to_string()),
        };
        original.save_to(&path).unwrap();

        let loaded = AppConfig::load_from(&path);
        assert_eq!(loaded, original);
    }

    #[test]
    fn test_missing_file_returns_default() {
        let dir = tempdir().unwrap();
        let loaded = AppConfig::load_from(&dir.path().join("nope.toml"));
        assert_eq!(loaded, AppConfig::default());
    }

    #[test]
    fn test_countdown_clamping_on_load() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");

        fs::write(&path, "countdown_secs = 1\n").unwrap();
        assert_eq!(AppConfig::load_from(&path).countdown_secs, 3);

        fs::write(&path, "countdown_secs = 99\n").unwrap();
        assert_eq!(AppConfig::load_from(&path).countdown_secs, 15);

        fs::write(&path, "countdown_secs = 9\n").unwrap();
        assert_eq!(AppConfig::load_from(&path).countdown_secs, 9);
    }

    #[test]
    fn test_invalid_toml_falls_back_to_default() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");
        fs::write(&path, "this is not valid toml = = =").unwrap();
        assert_eq!(AppConfig::load_from(&path), AppConfig::default());
    }

    #[test]
    fn test_sanitize_override_platforms() {
        assert_eq!(
            sanitize_override(Some("0004".to_string()), false).as_deref(),
            Some("0004")
        );
        assert_eq!(
            sanitize_override(Some("{bootmgr}".to_string()), false),
            None
        );
        assert_eq!(
            sanitize_override(Some("{bootmgr}".to_string()), true).as_deref(),
            Some("{bootmgr}")
        );
        assert_eq!(
            sanitize_override(
                Some("{9dea862c-5cdd-4e70-acc1-f32b344d4795}".to_string()),
                true
            )
            .as_deref(),
            Some("{9dea862c-5cdd-4e70-acc1-f32b344d4795}")
        );
        assert_eq!(sanitize_override(Some("0000".to_string()), true), None);
    }

    #[test]
    fn test_invalid_overrides_dropped() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.toml");
        fs::write(
            &path,
            "linux_boot_id_override = \"0004 -o\"\nwindows_boot_id_override = \"0000\"\n",
        )
        .unwrap();
        let loaded = AppConfig::load_from(&path);
        assert_eq!(loaded.linux_boot_id_override, None);
        assert_eq!(loaded.windows_boot_id_override.as_deref(), Some("0000"));
    }
}
