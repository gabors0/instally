pub mod appimage;
pub mod config;
pub mod desktop;
pub mod installer;

pub use appimage::{
    AppImageInfo, ExtractedIcon, IconFormat, InspectError, clean_name_from_filename,
    detect_icon_format, find_squashfs_offset, inspect_appimage, is_likely_appimage,
};
pub use config::{
    ConfigError, InstallyConfig, collapse_tilde, default_applications_dir, expand_tilde,
    host_xdg_data_home, is_flatpak, load_config, load_config_from, resolve_host_xdg_data_home,
    save_config, save_config_to, xdg_config_path, xdg_data_home,
};
pub use desktop::{
    DesktopEntryOptions, ParsedDesktopEntry, desktop_filename, desktop_slug, escape_exec_arg,
    parse_desktop_entry, render_desktop_entry, slugify,
};
pub use installer::{
    ConflictPolicy, DesktopEntryConflict, InstallError, InstallRequest, InstallResult,
    check_desktop_entry_conflict, check_target_conflict, format_bytes, install_appimage,
    installed_icon_path, launch_installed_app, open_url, planned_install_path,
    resolve_desktop_slug, validate_target_dir,
};
