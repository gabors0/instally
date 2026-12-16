use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors that can occur when saving Instally configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O error while saving configuration: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to serialize configuration to TOML: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// Persistent user configuration for Instally.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InstallyConfig {
    pub default_install_dir: PathBuf,
    pub create_desktop_entry: bool,
    pub move_file: bool,
    pub default_categories: Vec<String>,
}

impl Default for InstallyConfig {
    fn default() -> Self {
        Self {
            default_install_dir: default_applications_dir(),
            create_desktop_entry: true,
            move_file: true,
            default_categories: vec!["Utility".to_string()],
        }
    }
}

fn env_non_empty(key: &str) -> Option<OsString> {
    env::var_os(key).filter(|val| !val.is_empty())
}

fn home_dir() -> Option<PathBuf> {
    env_non_empty("HOME").map(PathBuf::from)
}

/// Returns `true` when running inside a Flatpak sandbox.
pub fn is_flatpak() -> bool {
    Path::new("/.flatpak-info").exists()
}

/// Returns the default directory for installed AppImages (`$HOME/Applications`).
pub fn default_applications_dir() -> PathBuf {
    match home_dir() {
        Some(home) => home.join("Applications"),
        None => PathBuf::from("Applications"),
    }
}

/// Returns the Instally config file path (`$XDG_CONFIG_HOME/instally/config.toml` or `~/.config/instally/config.toml`).
pub fn xdg_config_path() -> PathBuf {
    let base = match env_non_empty("XDG_CONFIG_HOME") {
        Some(dir) => PathBuf::from(dir),
        None => match home_dir() {
            Some(home) => home.join(".config"),
            None => PathBuf::from(".config"),
        },
    };
    base.join("instally").join("config.toml")
}

/// Returns the current process's XDG data directory (`$XDG_DATA_HOME` or `~/.local/share`).
pub fn xdg_data_home() -> PathBuf {
    resolve_host_xdg_data_home(false, env::var_os("XDG_DATA_HOME"), env::var_os("HOME"))
}

/// Pure, testable resolution for the host XDG data home directory.
///
/// Inside a Flatpak sandbox, `XDG_DATA_HOME` is rewritten to `~/.var/app/<app-id>/data`,
/// which the host desktop environment does not scan for `.desktop` entries or icons.
/// When `in_flatpak` is `true`, this ignores `xdg_data_home` and resolves to `$HOME/.local/share`.
pub fn resolve_host_xdg_data_home(
    in_flatpak: bool,
    xdg_data_home: Option<OsString>,
    home: Option<OsString>,
) -> PathBuf {
    if !in_flatpak
        && let Some(dir) = xdg_data_home
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }

    match home.filter(|h| !h.is_empty()) {
        Some(h) => PathBuf::from(h).join(".local").join("share"),
        None => PathBuf::from(".local").join("share"),
    }
}

/// Returns the host desktop's XDG data directory for installing `.desktop` files and icons.
///
/// Inside Flatpak, this resolves to `$HOME/.local/share` instead of the sandboxed
/// `$XDG_DATA_HOME` (`~/.var/app/<app-id>/data`). Outside Flatpak, it respects `$XDG_DATA_HOME`.
pub fn host_xdg_data_home() -> PathBuf {
    resolve_host_xdg_data_home(
        is_flatpak(),
        env::var_os("XDG_DATA_HOME"),
        env::var_os("HOME"),
    )
}

/// Expands a leading `~` or `~/...` against `$HOME`.
pub fn expand_tilde(input: &str) -> PathBuf {
    expand_tilde_with_home(input, home_dir().as_deref())
}

fn expand_tilde_with_home(input: &str, home: Option<&Path>) -> PathBuf {
    let Some(home) = home else {
        return PathBuf::from(input);
    };

    if input == "~" {
        return home.to_path_buf();
    }

    if let Some(rest) = input.strip_prefix("~/") {
        return if rest.is_empty() {
            home.to_path_buf()
        } else {
            home.join(rest)
        };
    }

    PathBuf::from(input)
}

/// Collapses a leading `$HOME` prefix to `~` or `~/...` for display in UI labels.
pub fn collapse_tilde(path: &Path) -> String {
    collapse_tilde_with_home(path, home_dir().as_deref())
}

fn collapse_tilde_with_home(path: &Path, home: Option<&Path>) -> String {
    if let Some(home) = home
        && let Ok(rest) = path.strip_prefix(home)
    {
        return if rest.as_os_str().is_empty() {
            "~".to_string()
        } else {
            format!("~/{}", rest.display())
        };
    }

    path.display().to_string()
}

/// Loads configuration from [`xdg_config_path`], returning defaults on any error.
pub fn load_config() -> InstallyConfig {
    load_config_from(&xdg_config_path())
}

/// Loads configuration from `path`, returning [`InstallyConfig::default()`] if the file
/// is missing, unreadable, or contains invalid TOML.
pub fn load_config_from(path: &Path) -> InstallyConfig {
    let Ok(contents) = fs::read_to_string(path) else {
        return InstallyConfig::default();
    };
    toml::from_str(&contents).unwrap_or_default()
}

/// Saves configuration to [`xdg_config_path`].
pub fn save_config(cfg: &InstallyConfig) -> Result<(), ConfigError> {
    save_config_to(&xdg_config_path(), cfg)
}

/// Saves configuration to `path`, creating parent directories as needed.
pub fn save_config_to(path: &Path, cfg: &InstallyConfig) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let serialized = toml::to_string_pretty(cfg)?;
    fs::write(path, serialized)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn config_round_trip_and_missing_invalid_fallback() {
        let dir = tempdir().unwrap();
        let cfg_path = dir.path().join("nested").join("config.toml");

        // Missing file returns defaults without panicking
        let missing = load_config_from(&cfg_path);
        assert_eq!(missing, InstallyConfig::default());

        // Round-trip custom config
        let custom = InstallyConfig {
            default_install_dir: PathBuf::from("/opt/appimages"),
            create_desktop_entry: false,
            move_file: false,
            default_categories: vec!["Development".into(), "IDE".into()],
        };
        save_config_to(&cfg_path, &custom).unwrap();
        let loaded = load_config_from(&cfg_path);
        assert_eq!(loaded, custom);

        // Partial config fills missing fields with defaults
        fs::write(&cfg_path, "move_file = false\n").unwrap();
        let partial = load_config_from(&cfg_path);
        assert!(!partial.move_file);
        assert!(partial.create_desktop_entry);
        assert_eq!(partial.default_categories, vec!["Utility".to_string()]);

        // Invalid TOML gracefully falls back to defaults
        fs::write(&cfg_path, "not valid = [toml").unwrap();
        let invalid = load_config_from(&cfg_path);
        assert_eq!(invalid, InstallyConfig::default());
    }

    #[test]
    fn tilde_expand_and_collapse() {
        let home = Path::new("/home/alice");

        assert_eq!(expand_tilde_with_home("~", Some(home)), PathBuf::from("/home/alice"));
        assert_eq!(expand_tilde_with_home("~/", Some(home)), PathBuf::from("/home/alice"));
        assert_eq!(
            expand_tilde_with_home("~/Applications/Obsidian", Some(home)),
            PathBuf::from("/home/alice/Applications/Obsidian")
        );
        assert_eq!(
            expand_tilde_with_home("~bob/Applications", Some(home)),
            PathBuf::from("~bob/Applications")
        );
        assert_eq!(
            expand_tilde_with_home("/usr/local/bin", Some(home)),
            PathBuf::from("/usr/local/bin")
        );

        assert_eq!(collapse_tilde_with_home(Path::new("/home/alice"), Some(home)), "~");
        assert_eq!(
            collapse_tilde_with_home(Path::new("/home/alice/Applications"), Some(home)),
            "~/Applications"
        );
        assert_eq!(
            collapse_tilde_with_home(Path::new("/home/alice2/Applications"), Some(home)),
            "/home/alice2/Applications"
        );
        assert_eq!(
            collapse_tilde_with_home(Path::new("/opt/apps"), Some(home)),
            "/opt/apps"
        );
    }

    #[test]
    fn host_xdg_data_home_respects_flatpak_sandbox() {
        let home = Some(OsString::from("/home/alice"));
        let sandboxed_xdg = Some(OsString::from(
            "/home/alice/.var/app/io.github.gabors0.Instally/data",
        ));
        let custom_xdg = Some(OsString::from("/custom/xdg/data"));

        // Inside Flatpak: ignores sandboxed XDG_DATA_HOME and uses $HOME/.local/share
        assert_eq!(
            resolve_host_xdg_data_home(true, sandboxed_xdg.clone(), home.clone()),
            PathBuf::from("/home/alice/.local/share")
        );

        // Outside Flatpak: uses $XDG_DATA_HOME when set and non-empty
        assert_eq!(
            resolve_host_xdg_data_home(false, custom_xdg, home.clone()),
            PathBuf::from("/custom/xdg/data")
        );

        // Outside Flatpak with unset or empty XDG_DATA_HOME: falls back to $HOME/.local/share
        assert_eq!(
            resolve_host_xdg_data_home(false, None, home.clone()),
            PathBuf::from("/home/alice/.local/share")
        );
        assert_eq!(
            resolve_host_xdg_data_home(false, Some(OsString::new()), home),
            PathBuf::from("/home/alice/.local/share")
        );
    }
}
