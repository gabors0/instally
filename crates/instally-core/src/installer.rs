use std::ffi::OsStr;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use thiserror::Error;

use crate::appimage::{ExtractedIcon, IconFormat};
use crate::config::{expand_tilde, host_xdg_data_home, is_flatpak};
use crate::desktop::{DesktopEntryOptions, desktop_filename, desktop_slug, render_desktop_entry};

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Errors returned during AppImage installation or launch.
#[derive(Debug, Error)]
pub enum InstallError {
    #[error("source file does not exist: {0}")]
    SourceNotFound(PathBuf),
    #[error("source path is not a regular file: {0}")]
    SourceNotAFile(PathBuf),
    #[error("target file already exists: {0}")]
    TargetAlreadyExists(PathBuf),
    #[error("invalid target filename: {0}")]
    InvalidTargetFilename(String),
    #[error("I/O error during installation: {0}")]
    Io(#[from] io::Error),
}

/// How to handle an existing file at the installation destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConflictPolicy {
    #[default]
    Overwrite,
    KeepBoth,
    FailIfExists,
}

/// Parameters for installing an AppImage into a target directory and integrating it with the desktop.
#[derive(Debug, Clone)]
pub struct InstallRequest {
    pub source_path: PathBuf,
    pub target_dir: PathBuf,
    pub target_filename: Option<String>,
    pub move_file: bool,
    pub conflict_policy: ConflictPolicy,
    pub desktop: DesktopEntryOptions,
    pub icon: Option<ExtractedIcon>,
    pub xdg_data_home_override: Option<PathBuf>,
}

/// Outcome of a successful AppImage installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallResult {
    pub installed_path: PathBuf,
    pub desktop_entry_path: Option<PathBuf>,
    pub icon_path: Option<PathBuf>,
    pub moved: bool,
    pub warnings: Vec<String>,
}

/// Returns `true` if `target_dir/filename` already exists AND does not resolve to the exact
/// same file as `source_path`.
pub fn check_target_conflict(target_dir: &Path, filename: &str, source_path: &Path) -> bool {
    let expanded_dir = expand_tilde(&target_dir.to_string_lossy());
    let dest = expanded_dir.join(filename);
    if dest.symlink_metadata().is_err() {
        return false;
    }

    !is_same_file(source_path, &dest)
}

fn is_same_file(a: &Path, b: &Path) -> bool {
    if let (Ok(ca), Ok(cb)) = (fs::canonicalize(a), fs::canonicalize(b))
        && ca == cb
    {
        return true;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(ma), Ok(mb)) = (fs::metadata(a), fs::metadata(b)) {
            return ma.dev() == mb.dev() && ma.ino() == mb.ino();
        }
    }

    false
}

fn validate_filename(name: &str) -> Result<String, InstallError> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return Err(InstallError::InvalidTargetFilename(name.to_string()));
    }
    Ok(trimmed.to_string())
}

fn split_filename_for_suffix(filename: &str) -> (&str, &str) {
    if let Some(dot) = filename.rfind('.') {
        let ext = &filename[dot..];
        if ext.eq_ignore_ascii_case(".appimage") && dot > 0 {
            return (&filename[..dot], ext);
        }
        if dot > 0 {
            return (&filename[..dot], ext);
        }
    }
    (filename, "")
}

fn next_available_path(target_dir: &Path, filename: &str) -> PathBuf {
    let (stem, ext) = split_filename_for_suffix(filename);
    let mut n: u32 = 2;
    loop {
        let candidate = target_dir.join(format!("{stem}-{n}{ext}"));
        if candidate.symlink_metadata().is_err() {
            return candidate;
        }
        n += 1;
    }
}

fn temp_path_in(target_dir: &Path) -> PathBuf {
    let pid = std::process::id();
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    target_dir.join(format!(".instally-tmp-{pid}-{seq}"))
}

fn copy_atomically(source: &Path, dest: &Path, target_dir: &Path) -> io::Result<()> {
    let tmp = temp_path_in(target_dir);
    let copy_result = (|| -> io::Result<()> {
        let mut src_file = File::open(source)?;
        let mut tmp_file = File::create(&tmp)?;
        io::copy(&mut src_file, &mut tmp_file)?;
        tmp_file.sync_all()?;
        drop(tmp_file);
        fs::rename(&tmp, dest)?;
        Ok(())
    })();

    if copy_result.is_err() {
        let _ = fs::remove_file(&tmp);
    }

    copy_result
}

fn is_cross_device_error(err: &io::Error) -> bool {
    if err.kind() == io::ErrorKind::CrossesDevices {
        return true;
    }
    #[cfg(unix)]
    {
        // Linux / POSIX EXDEV = 18
        if err.raw_os_error() == Some(18) {
            return true;
        }
    }
    false
}

#[cfg(unix)]
fn ensure_executable(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)?.permissions();
    let mode = perms.mode();
    perms.set_mode(mode | 0o111);
    fs::set_permissions(path, perms)
}

#[cfg(not(unix))]
fn ensure_executable(_path: &Path) -> io::Result<()> {
    Ok(())
}

/// Builds a [`Command`] targeting the host environment.
///
/// Inside Flatpak, prefixes with `flatpak-spawn --host` so host tools and installed AppImages
/// run outside the sandbox. Outside Flatpak, invokes `program` directly.
pub(crate) fn build_host_command(in_flatpak: bool, program: impl AsRef<OsStr>) -> Command {
    if in_flatpak {
        let mut cmd = Command::new("flatpak-spawn");
        cmd.arg("--host").arg(program);
        cmd
    } else {
        Command::new(program)
    }
}

fn run_host_cache_tool(program: &str, args: &[&OsStr], warnings: &mut Vec<String>) {
    let mut cmd = build_host_command(is_flatpak(), program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    match cmd.output() {
        Ok(output) if output.status.success() => {}
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let detail = if stderr.is_empty() {
                format!("exited with {}", output.status)
            } else {
                format!("exited with {}: {stderr}", output.status)
            };
            warnings.push(format!("{program} failed (non-fatal): {detail}"));
        }
        Err(err) => {
            warnings.push(format!("could not run {program} (non-fatal): {err}"));
        }
    }
}

/// Returns the installation path for an extracted icon under `<data_home>/icons/instally/<slug>.<ext>`,
/// or `None` if `format` is unrecognized (`IconFormat::Other`).
///
/// Storing icons in an Instally-owned directory and referencing them by absolute path in the
/// `.desktop` entry avoids collisions with built-in system/theme icons (such as `orca`, `notes`,
/// or `terminal`) that would otherwise shadow bare icon names in `hicolor`.
pub fn installed_icon_path(data_home: &Path, slug: &str, format: IconFormat) -> Option<PathBuf> {
    let ext = format.extension()?;
    Some(
        data_home
            .join("icons")
            .join("instally")
            .join(format!("{slug}.{ext}")),
    )
}

fn remove_stale_sibling_icons(data_home: &Path, slug: &str, keep_format: IconFormat) {
    for fmt in [IconFormat::Svg, IconFormat::Png, IconFormat::Ico] {
        if fmt == keep_format {
            continue;
        }
        if let Some(stale_path) = installed_icon_path(data_home, slug, fmt) {
            let _ = fs::remove_file(stale_path);
        }
    }
}

/// Installs an AppImage according to `req`.
///
/// Moves or copies the AppImage into `target_dir`, marks it executable, and optionally installs
/// its icon and `.desktop` entry into the host XDG data directory (or `xdg_data_home_override`).
pub fn install_appimage(req: &InstallRequest) -> Result<InstallResult, InstallError> {
    let source_meta = match fs::metadata(&req.source_path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Err(InstallError::SourceNotFound(req.source_path.clone()));
        }
        Err(err) => return Err(InstallError::Io(err)),
    };

    if !source_meta.is_file() {
        return Err(InstallError::SourceNotAFile(req.source_path.clone()));
    }

    let target_dir = expand_tilde(&req.target_dir.to_string_lossy());
    fs::create_dir_all(&target_dir)?;

    let raw_filename = match req.target_filename.as_deref() {
        Some(name) if !name.trim().is_empty() => name.to_string(),
        _ => req
            .source_path
            .file_name()
            .and_then(|n| n.to_str())
            .map(ToOwned::to_owned)
            .ok_or_else(|| {
                InstallError::InvalidTargetFilename(req.source_path.display().to_string())
            })?,
    };
    let filename = validate_filename(&raw_filename)?;

    let mut dest_path = target_dir.join(&filename);
    let mut moved = false;
    let mut warnings = Vec::new();

    let same_file = dest_path.symlink_metadata().is_ok() && is_same_file(&req.source_path, &dest_path);

    if !same_file {
        if dest_path.symlink_metadata().is_ok() {
            match req.conflict_policy {
                ConflictPolicy::Overwrite => {}
                ConflictPolicy::FailIfExists => {
                    return Err(InstallError::TargetAlreadyExists(dest_path));
                }
                ConflictPolicy::KeepBoth => {
                    dest_path = next_available_path(&target_dir, &filename);
                }
            }
        }

        if req.move_file {
            match fs::rename(&req.source_path, &dest_path) {
                Ok(()) => {
                    moved = true;
                }
                Err(err) if is_cross_device_error(&err) => {
                    copy_atomically(&req.source_path, &dest_path, &target_dir)?;
                    fs::remove_file(&req.source_path)?;
                    moved = true;
                }
                Err(err) => return Err(InstallError::Io(err)),
            }
        } else {
            copy_atomically(&req.source_path, &dest_path, &target_dir)?;
        }
    }

    ensure_executable(&dest_path)?;

    let mut desktop_entry_path = None;
    let mut icon_path = None;

    if req.desktop.enabled {
        let data_home = req
            .xdg_data_home_override
            .clone()
            .unwrap_or_else(host_xdg_data_home);
        let slug = desktop_slug(&req.desktop);
        let mut icon_ref: Option<String> = None;

        if let Some(icon) = req.icon.as_ref().filter(|i| !i.bytes.is_empty()) {
            match installed_icon_path(&data_home, &slug, icon.format) {
                Some(path) => {
                    if let Some(parent) = path.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    fs::write(&path, &icon.bytes)?;
                    remove_stale_sibling_icons(&data_home, &slug, icon.format);

                    let abs_icon_path = if path.is_absolute() {
                        path.clone()
                    } else {
                        fs::canonicalize(&path).unwrap_or_else(|_| path.clone())
                    };
                    icon_ref = Some(abs_icon_path.to_string_lossy().into_owned());
                    icon_path = Some(path);
                }
                None => {
                    warnings.push(format!(
                        "skipped installing icon '{}' with unrecognized image format",
                        icon.source_name
                    ));
                }
            }
        }

        let apps_dir = data_home.join("applications");
        fs::create_dir_all(&apps_dir)?;
        let desktop_file_path = apps_dir.join(desktop_filename(&req.desktop));
        let abs_exec_path = fs::canonicalize(&dest_path).unwrap_or_else(|_| dest_path.clone());
        let rendered = render_desktop_entry(&req.desktop, &abs_exec_path, icon_ref.as_deref());
        fs::write(&desktop_file_path, rendered)?;
        desktop_entry_path = Some(desktop_file_path);

        if req.xdg_data_home_override.is_none() {
            run_host_cache_tool(
                "update-desktop-database",
                &[apps_dir.as_os_str()],
                &mut warnings,
            );
        }
    }

    Ok(InstallResult {
        installed_path: dest_path,
        desktop_entry_path,
        icon_path,
        moved,
        warnings,
    })
}

/// Spawns an installed AppImage detached from the current process.
///
/// When running inside Flatpak, delegates execution to `flatpak-spawn --host <path>`.
pub fn launch_installed_app(path: &Path) -> Result<(), InstallError> {
    let meta = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Err(InstallError::SourceNotFound(path.to_path_buf()));
        }
        Err(err) => return Err(InstallError::Io(err)),
    };

    if !meta.is_file() {
        return Err(InstallError::SourceNotAFile(path.to_path_buf()));
    }

    let mut cmd = build_host_command(is_flatpak(), path.as_os_str());
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn()?;
    Ok(())
}

/// Opens a web link in the user's default browser without blocking.
///
/// When running inside Flatpak, the host's `xdg-open` is used via `flatpak-spawn --host`.
pub fn open_url(url: &str) -> io::Result<()> {
    let mut child = build_host_command(is_flatpak(), "xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // Reap the opener so it does not linger as a zombie while Instally stays open.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Formats a byte count into a human-readable string (e.g. `"42.3 MB"`, `"812 KB"`).
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;

    let b = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if b < MB {
        let kb = b / KB;
        if kb < 10.0 {
            format!("{kb:.1} KB")
        } else {
            format!("{kb:.0} KB")
        }
    } else if b < GB {
        format!("{:.1} MB", b / MB)
    } else if b < TB {
        format!("{:.2} GB", b / GB)
    } else {
        format!("{:.2} TB", b / TB)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use tempfile::tempdir;

    fn sample_desktop(name: &str) -> DesktopEntryOptions {
        DesktopEntryOptions {
            enabled: true,
            name: name.to_string(),
            comment: "Test app".to_string(),
            categories: vec!["Utility".to_string()],
            terminal: false,
            startup_wm_class: None,
            mime_types: Vec::new(),
            extra_args: String::new(),
            slug_override: None,
        }
    }

    fn sample_svg_icon() -> ExtractedIcon {
        ExtractedIcon {
            bytes: b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>".to_vec(),
            format: IconFormat::Svg,
            source_name: "app.svg".to_string(),
        }
    }

    #[test]
    fn install_move_creates_executable_desktop_and_icon() {
        let tmp = tempdir().unwrap();
        let src = tmp.path().join("downloads").join("Obsidian.AppImage");
        let target_dir = tmp.path().join("Applications");
        let xdg_data = tmp.path().join("xdg-data");

        fs::create_dir_all(src.parent().unwrap()).unwrap();
        fs::write(&src, b"fake-appimage-payload").unwrap();
        fs::set_permissions(&src, fs::Permissions::from_mode(0o644)).unwrap();

        let req = InstallRequest {
            source_path: src.clone(),
            target_dir: target_dir.clone(),
            target_filename: None,
            move_file: true,
            conflict_policy: ConflictPolicy::FailIfExists,
            desktop: sample_desktop("Obsidian"),
            icon: Some(sample_svg_icon()),
            xdg_data_home_override: Some(xdg_data.clone()),
        };

        let result = install_appimage(&req).unwrap();
        assert!(result.moved);
        assert!(!src.exists(), "source should have been moved");
        assert_eq!(result.installed_path, target_dir.join("Obsidian.AppImage"));
        assert!(result.installed_path.is_file());

        let mode = fs::metadata(&result.installed_path).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0o111, "installed file should be executable");

        let icon_path = result.icon_path.expect("SVG icon should be installed");
        let expected_icon_path = xdg_data.join("icons/instally/obsidian.svg");
        assert_eq!(icon_path, expected_icon_path);
        assert_eq!(fs::read(&icon_path).unwrap(), sample_svg_icon().bytes);

        let desktop_path = result
            .desktop_entry_path
            .expect(".desktop entry should be installed");
        assert_eq!(desktop_path, xdg_data.join("applications/obsidian.desktop"));
        let desktop_text = fs::read_to_string(&desktop_path).unwrap();
        assert!(desktop_text.contains("Name=Obsidian\n"));
        assert!(desktop_text.contains(&format!("Icon={}\n", expected_icon_path.display())));
        assert!(desktop_text.contains("X-Installed-By=instally\n"));
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn install_copy_preserves_source_and_installs_png_icon() {
        let tmp = tempdir().unwrap();
        let src = tmp.path().join("Krita.AppImage");
        let target_dir = tmp.path().join("Applications");
        let xdg_data = tmp.path().join("xdg-data");
        fs::write(&src, b"krita-bytes").unwrap();

        let png = ExtractedIcon {
            bytes: b"\x89PNG\r\n\x1a\nfake".to_vec(),
            format: IconFormat::Png,
            source_name: "krita.png".to_string(),
        };

        let req = InstallRequest {
            source_path: src.clone(),
            target_dir: target_dir.clone(),
            target_filename: None,
            move_file: false,
            conflict_policy: ConflictPolicy::Overwrite,
            desktop: sample_desktop("Krita"),
            icon: Some(png.clone()),
            xdg_data_home_override: Some(xdg_data.clone()),
        };

        let result = install_appimage(&req).unwrap();
        assert!(!result.moved);
        assert!(src.exists(), "source should remain on copy");
        assert_eq!(fs::read(&result.installed_path).unwrap(), b"krita-bytes");
        let expected_icon = xdg_data.join("icons/instally/krita.png");
        assert_eq!(result.icon_path, Some(expected_icon.clone()));

        let desktop_text = fs::read_to_string(result.desktop_entry_path.unwrap()).unwrap();
        assert!(desktop_text.contains(&format!("Icon={}\n", expected_icon.display())));
    }

    #[test]
    fn icon_uses_absolute_instally_path_to_avoid_system_theme_collisions() {
        let tmp = tempdir().unwrap();
        let src = tmp.path().join("orca-linux.AppImage");
        let target_dir = tmp.path().join("Applications");
        let xdg_data = tmp.path().join("xdg-data");
        fs::write(&src, b"orca-appimage").unwrap();

        let png = ExtractedIcon {
            bytes: b"\x89PNG\r\n\x1a\norca-ide-icon".to_vec(),
            format: IconFormat::Png,
            source_name: "orca-ide.png".to_string(),
        };

        let req = InstallRequest {
            source_path: src.clone(),
            target_dir: target_dir.clone(),
            target_filename: None,
            move_file: false,
            conflict_policy: ConflictPolicy::Overwrite,
            desktop: sample_desktop("Orca"),
            icon: Some(png.clone()),
            xdg_data_home_override: Some(xdg_data.clone()),
        };

        let result = install_appimage(&req).unwrap();
        let expected_png = xdg_data.join("icons/instally/orca.png");
        assert_eq!(result.icon_path, Some(expected_png.clone()));
        assert_eq!(fs::read(&expected_png).unwrap(), png.bytes);
        assert!(
            !xdg_data.join("icons/hicolor").exists(),
            "should not pollute hicolor icon theme namespace"
        );

        let desktop_path = result.desktop_entry_path.unwrap();
        let desktop_text = fs::read_to_string(&desktop_path).unwrap();
        assert!(
            !desktop_text.contains("Icon=orca\n"),
            "must not emit bare theme icon name that collides with built-in icons"
        );
        assert!(desktop_text.contains(&format!("Icon={}\n", expected_png.display())));

        // Reinstalling with a different icon format cleans up the stale sibling file.
        let svg_req = InstallRequest {
            icon: Some(sample_svg_icon()),
            ..req
        };
        let updated = install_appimage(&svg_req).unwrap();
        let expected_svg = xdg_data.join("icons/instally/orca.svg");
        assert_eq!(updated.icon_path, Some(expected_svg.clone()));
        assert!(expected_svg.is_file());
        assert!(
            !expected_png.exists(),
            "stale icon from previous format should be removed on reinstall"
        );
        let updated_desktop = fs::read_to_string(updated.desktop_entry_path.unwrap()).unwrap();
        assert!(updated_desktop.contains(&format!("Icon={}\n", expected_svg.display())));
    }

    #[test]
    fn unrecognized_icon_format_warns_and_omits_icon_key() {
        let tmp = tempdir().unwrap();
        let src = tmp.path().join("Mystery.AppImage");
        let target_dir = tmp.path().join("Applications");
        let xdg_data = tmp.path().join("xdg-data");
        fs::write(&src, b"mystery-bytes").unwrap();

        let req = InstallRequest {
            source_path: src,
            target_dir,
            target_filename: None,
            move_file: false,
            conflict_policy: ConflictPolicy::Overwrite,
            desktop: sample_desktop("Mystery"),
            icon: Some(ExtractedIcon {
                bytes: b"not-an-image".to_vec(),
                format: IconFormat::Other,
                source_name: "mystery.bin".to_string(),
            }),
            xdg_data_home_override: Some(xdg_data),
        };

        let result = install_appimage(&req).unwrap();
        assert!(result.icon_path.is_none());
        assert_eq!(result.warnings.len(), 1);
        assert!(result.warnings[0].contains("mystery.bin"));

        let desktop_text = fs::read_to_string(result.desktop_entry_path.unwrap()).unwrap();
        assert!(!desktop_text.contains("Icon="));
    }

    #[test]
    fn same_path_install_is_idempotent_and_safe() {
        let tmp = tempdir().unwrap();
        let target_dir = tmp.path().join("Applications");
        let xdg_data = tmp.path().join("xdg-data");
        fs::create_dir_all(&target_dir).unwrap();

        let existing = target_dir.join("Same.AppImage");
        fs::write(&existing, b"keep-me-intact").unwrap();
        fs::set_permissions(&existing, fs::Permissions::from_mode(0o600)).unwrap();

        // Same file must NOT be reported as a conflict!
        assert!(!check_target_conflict(&target_dir, "Same.AppImage", &existing));

        let req = InstallRequest {
            source_path: existing.clone(),
            target_dir: target_dir.clone(),
            target_filename: None,
            move_file: true,
            conflict_policy: ConflictPolicy::FailIfExists,
            desktop: sample_desktop("Same App"),
            icon: None,
            xdg_data_home_override: Some(xdg_data),
        };

        let result = install_appimage(&req).unwrap();
        assert!(!result.moved);
        assert_eq!(result.installed_path, existing);
        assert_eq!(fs::read(&existing).unwrap(), b"keep-me-intact");
        let mode = fs::metadata(&existing).unwrap().permissions().mode();
        assert_ne!(mode & 0o100, 0, "owner execute bit should be set");
    }

    #[test]
    fn conflict_policies_overwrite_keep_both_and_fail() {
        let tmp = tempdir().unwrap();
        let target_dir = tmp.path().join("Applications");
        let xdg_data = tmp.path().join("xdg-data");
        fs::create_dir_all(&target_dir).unwrap();

        let existing = target_dir.join("App.AppImage");
        fs::write(&existing, b"old-version").unwrap();

        let src = tmp.path().join("App.AppImage");
        fs::write(&src, b"new-version").unwrap();

        assert!(check_target_conflict(&target_dir, "App.AppImage", &src));

        // 1. FailIfExists
        let fail_req = InstallRequest {
            source_path: src.clone(),
            target_dir: target_dir.clone(),
            target_filename: None,
            move_file: false,
            conflict_policy: ConflictPolicy::FailIfExists,
            desktop: DesktopEntryOptions {
                enabled: false,
                ..Default::default()
            },
            icon: None,
            xdg_data_home_override: Some(xdg_data.clone()),
        };
        assert!(matches!(
            install_appimage(&fail_req),
            Err(InstallError::TargetAlreadyExists(_))
        ));
        assert_eq!(fs::read(&existing).unwrap(), b"old-version");

        // 2. KeepBoth -> App-2.AppImage, then App-3.AppImage
        let mut keep_req = fail_req.clone();
        keep_req.conflict_policy = ConflictPolicy::KeepBoth;
        let res2 = install_appimage(&keep_req).unwrap();
        assert_eq!(res2.installed_path, target_dir.join("App-2.AppImage"));
        assert_eq!(fs::read(&res2.installed_path).unwrap(), b"new-version");
        assert_eq!(fs::read(&existing).unwrap(), b"old-version");

        let res3 = install_appimage(&keep_req).unwrap();
        assert_eq!(res3.installed_path, target_dir.join("App-3.AppImage"));

        // 3. Overwrite
        let mut overwrite_req = fail_req;
        overwrite_req.conflict_policy = ConflictPolicy::Overwrite;
        let res_over = install_appimage(&overwrite_req).unwrap();
        assert_eq!(res_over.installed_path, existing);
        assert_eq!(fs::read(&existing).unwrap(), b"new-version");
    }

    #[test]
    fn build_host_command_wraps_with_flatpak_spawn_only_in_flatpak() {
        let native = build_host_command(false, "update-desktop-database");
        assert_eq!(native.get_program(), OsStr::new("update-desktop-database"));
        assert_eq!(native.get_args().count(), 0);

        let flatpak = build_host_command(true, "update-desktop-database");
        assert_eq!(flatpak.get_program(), OsStr::new("flatpak-spawn"));
        let args: Vec<&OsStr> = flatpak.get_args().collect();
        assert_eq!(
            args,
            vec![OsStr::new("--host"), OsStr::new("update-desktop-database")]
        );
    }

    #[test]
    fn format_bytes_produces_readable_labels() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(812 * 1024), "812 KB");
        assert_eq!(format_bytes((42.3 * 1024.0 * 1024.0) as u64), "42.3 MB");
        assert_eq!(format_bytes((1.25 * 1024.0 * 1024.0 * 1024.0) as u64), "1.25 GB");
    }

    #[test]
    fn launch_installed_app_validates_missing_path() {
        let tmp = tempdir().unwrap();
        let missing = tmp.path().join("does-not-exist.AppImage");
        assert!(matches!(
            launch_installed_app(&missing),
            Err(InstallError::SourceNotFound(_))
        ));
    }
}
