use std::path::{Path, PathBuf};

use instally_core::{
    AppImageInfo, ConflictPolicy, DesktopEntryConflict, DesktopEntryOptions, ExtractedIcon,
    IconFormat, InstallRequest, InstallResult, InstallyConfig, check_desktop_entry_conflict,
    check_target_conflict, collapse_tilde, desktop_slug, expand_tilde, host_xdg_data_home,
    inspect_appimage, install_appimage, installed_icon_path, launch_installed_app, load_config,
    open_url, planned_install_path, render_desktop_entry, resolve_desktop_slug, save_config,
    validate_target_dir,
};
use rune::{Live, Pixels, TextEdit, Tx};

use crate::assets::{SAMPLE_OBSIDIAN_SVG, decode_extracted_icon};
use crate::titlebar::{ButtonLayout, WindowButton};

pub const STANDARD_CATEGORIES: [&str; 8] = [
    "Utility",
    "Development",
    "Graphics",
    "AudioVideo",
    "Office",
    "Network",
    "Game",
    "System",
];

pub const FOLDER_PRESETS: [&str; 2] = ["~/Applications", "~/.local/bin"];

pub const WINDOW_WIDTH: f32 = 580.0;
pub const WINDOW_HEIGHT_COMPACT: f32 = 360.0;
pub const WINDOW_HEIGHT_EXPANDED: f32 = 568.0;

/// What releasing the dragged app icon at the current pointer position would act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropTarget {
    /// Inside the window but not on the folder: the icon springs back.
    Stage,
    /// On the destination folder: installs the app.
    Folder,
    /// Past the window's edge: clears the loaded AppImage.
    OutsideWindow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragState {
    Idle,
    Dragging { over: DropTarget },
}

impl DragState {
    pub fn is_dragging(self) -> bool {
        matches!(self, Self::Dragging { .. })
    }

    pub fn is_over_folder(self) -> bool {
        matches!(self, Self::Dragging { over: DropTarget::Folder })
    }

    pub fn is_outside_window(self) -> bool {
        matches!(self, Self::Dragging { over: DropTarget::OutsideWindow })
    }
}

pub struct LoadedApp {
    pub info: AppImageInfo,
    pub icon_pixels: Option<Pixels>,
    pub desktop: DesktopEntryOptions,
    pub name_edit: TextEdit,
    pub comment_edit: TextEdit,
    pub custom_categories_edit: TextEdit,
    pub extra_args_edit: TextEdit,
}

impl LoadedApp {
    pub fn from_info(info: AppImageInfo, default_categories: &[String]) -> Self {
        let icon_pixels = info.icon.as_ref().and_then(decode_extracted_icon);
        let desktop = info.default_desktop_options(default_categories);
        let custom_cats: Vec<String> = desktop
            .categories
            .iter()
            .filter(|c| !STANDARD_CATEGORIES.iter().any(|std| std.eq_ignore_ascii_case(c)))
            .cloned()
            .collect();
        let name_edit = TextEdit::new(desktop.name.clone());
        let comment_edit = TextEdit::new(desktop.comment.clone());
        let custom_categories_edit = TextEdit::new(custom_cats.join(", "));
        let extra_args_edit = TextEdit::new(desktop.extra_args.clone());

        Self {
            info,
            icon_pixels,
            desktop,
            name_edit,
            comment_edit,
            custom_categories_edit,
            extra_args_edit,
        }
    }

    pub fn effective_desktop_options(&self, enabled: bool) -> DesktopEntryOptions {
        let mut categories = Vec::new();
        for std_cat in STANDARD_CATEGORIES {
            if self
                .desktop
                .categories
                .iter()
                .any(|c| c.eq_ignore_ascii_case(std_cat))
            {
                categories.push(std_cat.to_string());
            }
        }
        for raw in self
            .custom_categories_edit
            .text
            .split([',', ';'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if !categories.iter().any(|c| c.eq_ignore_ascii_case(raw)) {
                categories.push(raw.to_string());
            }
        }

        let name = self.name_edit.text.trim();
        let resolved_name = if name.is_empty() {
            self.info.name.clone()
        } else {
            name.to_string()
        };

        DesktopEntryOptions {
            enabled,
            name: resolved_name,
            comment: self.comment_edit.text.trim().to_string(),
            categories,
            terminal: self.desktop.terminal,
            startup_wm_class: self.desktop.startup_wm_class.clone(),
            mime_types: self.desktop.mime_types.clone(),
            extra_args: self.extra_args_edit.text.trim().to_string(),
            slug_override: self.desktop.slug_override.clone(),
        }
    }

    pub fn display_name(&self) -> &str {
        let trimmed = self.name_edit.text.trim();
        if trimmed.is_empty() {
            &self.info.name
        } else {
            trimmed
        }
    }
}

/// Where an install will write, given the current conflict policies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedPaths {
    pub exec_path: PathBuf,
    /// Slug from the entry Name; `slug` is only valid while the Name still yields this.
    base_slug: String,
    /// Slug the `.desktop` entry and icon get (`<slug>-N` with Keep both).
    slug: String,
}

pub struct InstalledView {
    pub app_name: String,
    pub icon_pixels: Option<Pixels>,
    pub result: InstallResult,
}

pub enum Stage {
    Empty,
    Loaded(Box<LoadedApp>),
    Installed(Box<InstalledView>),
}

pub struct AppState {
    pub theme_override: Option<bool>,
    pub config: InstallyConfig,
    pub stage: Stage,
    pub target_dir: PathBuf,
    pub target_dir_edit: TextEdit,
    pub editing_target_dir: bool,
    pub create_desktop_entry: bool,
    pub move_file: bool,
    pub conflict_policy: ConflictPolicy,
    pub has_conflict: bool,
    /// Existing `.desktop` file the install would replace; refreshed with `has_conflict`.
    pub desktop_conflict: DesktopEntryConflict,
    pub desktop_conflict_policy: ConflictPolicy,
    /// XDG data home for `.desktop` and icon files; `None` uses the host's (tests override it).
    pub data_home_override: Option<PathBuf>,
    /// Destinations worked out by `refresh_conflict`, so building the view never hits the disk.
    pub planned: Option<PlannedPaths>,
    pub customize_open: bool,
    pub show_raw_desktop: bool,
    pub os_drop_hover: bool,
    pub drag: DragState,
    pub drag_offset: Live<[f32; 2]>,
    pub drag_scale: Live<f32>,
    pub drag_rotation: Live<f32>,
    pub last_drag_dx: f32,
    pub primary_btn_hovered: bool,
    pub window_focused: bool,
    pub hovered_titlebar_btn: Option<WindowButton>,
    /// Pointer is over the title bar logo/title, which swaps it for project links.
    pub brand_hovered: bool,
    pub titlebar_layout_override: Option<ButtonLayout>,
    pub install_burst_pending: bool,
    pub install_burst_snapshot: bool,
    pub window_rect: Option<[f32; 4]>,
    pub folder_rect: Option<[f32; 4]>,
    pub stage_rect: Option<[f32; 4]>,
    pub icon_well_rect: Option<[f32; 4]>,
    pub error_banner: Option<String>,
    pub status_notice: Option<String>,
}

impl AppState {
    pub fn new() -> Self {
        let config = load_config();
        let target_dir = config.default_install_dir.clone();
        let display_dir = collapse_tilde(&target_dir);
        let create_desktop_entry = config.create_desktop_entry;
        let move_file = config.move_file;

        let mut state = Self {
            theme_override: None,
            config,
            stage: Stage::Empty,
            target_dir,
            target_dir_edit: TextEdit::new(display_dir),
            editing_target_dir: false,
            create_desktop_entry,
            move_file,
            conflict_policy: ConflictPolicy::Overwrite,
            has_conflict: false,
            desktop_conflict: DesktopEntryConflict::None,
            // Keep an existing launcher unless the user opts into replacing it.
            desktop_conflict_policy: ConflictPolicy::KeepBoth,
            data_home_override: None,
            planned: None,
            customize_open: false,
            show_raw_desktop: false,
            os_drop_hover: false,
            drag: DragState::Idle,
            drag_offset: Live::new([0.0, 0.0]),
            drag_scale: Live::new(1.0),
            drag_rotation: Live::new(0.0),
            last_drag_dx: 0.0,
            primary_btn_hovered: false,
            window_focused: true,
            hovered_titlebar_btn: None,
            brand_hovered: false,
            titlebar_layout_override: None,
            install_burst_pending: false,
            install_burst_snapshot: false,
            window_rect: None,
            folder_rect: None,
            stage_rect: None,
            icon_well_rect: None,
            error_banner: None,
            status_notice: None,
        };

        // Support launching directly with an AppImage path argument (`instally /path/to/App.AppImage`).
        if let Some(arg) = rune::extra_args()
            .iter()
            .find(|a| !a.starts_with('-'))
            .cloned()
        {
            state.load_appimage_path(PathBuf::from(arg));
        }

        state
    }

    pub fn load_appimage_path(&mut self, path: PathBuf) {
        self.error_banner = None;
        self.status_notice = None;
        self.reset_drag();
        match inspect_appimage(&path) {
            Ok(info) => {
                let loaded = LoadedApp::from_info(info, &self.config.default_categories);
                self.stage = Stage::Loaded(Box::new(loaded));
                self.refresh_conflict();
            }
            Err(err) => {
                self.error_banner = Some(format!("Could not read AppImage: {err}"));
            }
        }
    }

    pub fn clear_loaded(&mut self, tx: &mut Tx) {
        self.reset_drag();
        self.stage = Stage::Empty;
        self.refresh_conflict();
        self.customize_open = false;
        self.show_raw_desktop = false;
        self.editing_target_dir = false;
        self.primary_btn_hovered = false;
        self.install_burst_pending = false;
        self.install_burst_snapshot = false;
        self.error_banner = None;
        self.status_notice = None;
        self.sync_window_height(tx);
    }

    pub fn reset_drag(&mut self) {
        self.drag = DragState::Idle;
        self.drag_offset.set([0.0, 0.0]);
        self.drag_scale.set(1.0);
        self.drag_rotation.set(0.0);
        self.last_drag_dx = 0.0;
    }

    pub fn set_target_dir_raw(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        let expanded = expand_tilde(trimmed);
        if let Err(err) = validate_target_dir(&expanded) {
            self.error_banner = Some(err.to_string());
            self.target_dir_edit = TextEdit::new(collapse_tilde(&self.target_dir));
            return;
        }
        self.error_banner = None;
        self.target_dir = expanded;
        self.target_dir_edit = TextEdit::new(collapse_tilde(&self.target_dir));
        self.refresh_conflict();
    }

    pub fn commit_target_dir_edit(&mut self) {
        let text = self.target_dir_edit.text.trim().to_string();
        if !text.is_empty() {
            self.set_target_dir_raw(&text);
        } else {
            self.target_dir_edit = TextEdit::new(collapse_tilde(&self.target_dir));
        }
        self.editing_target_dir = false;
    }

    pub fn target_dir_display(&self) -> String {
        collapse_tilde(&self.target_dir)
    }

    pub fn is_custom_target_dir(&self) -> bool {
        expand_tilde(&self.target_dir.to_string_lossy())
            != expand_tilde(&self.config.default_install_dir.to_string_lossy())
    }

    pub fn save_target_as_default(&mut self) {
        self.config.default_install_dir = self.target_dir.clone();
        self.config.create_desktop_entry = self.create_desktop_entry;
        self.config.move_file = self.move_file;
        match save_config(&self.config) {
            Ok(()) => {
                self.status_notice = Some(format!(
                    "Default folder saved as {}",
                    self.target_dir_display()
                ));
                self.error_banner = None;
            }
            Err(err) => {
                self.error_banner = Some(format!("Could not save settings: {err}"));
            }
        }
    }

    /// Re-checks both the AppImage and the `.desktop` destinations. Call after anything that
    /// changes where the install writes: loading/clearing, folder, entry name, toggles, policies.
    pub fn refresh_conflict(&mut self) {
        let Stage::Loaded(app) = &self.stage else {
            self.has_conflict = false;
            self.desktop_conflict = DesktopEntryConflict::None;
            self.planned = None;
            return;
        };
        let data_home = self.data_home();
        let opts = app.effective_desktop_options(self.create_desktop_entry);
        let exec_path = planned_install_path(
            &self.target_dir,
            &app.info.file_name,
            &app.info.source_path,
            self.conflict_policy,
        );
        let base_slug = desktop_slug(&opts);
        let slug = resolve_desktop_slug(&data_home, &opts, &exec_path, self.desktop_conflict_policy)
            .unwrap_or_else(|_| base_slug.clone());

        self.has_conflict =
            check_target_conflict(&self.target_dir, &app.info.file_name, &app.info.source_path);
        self.desktop_conflict = check_desktop_entry_conflict(&data_home, &opts, &exec_path);
        self.planned = Some(PlannedPaths {
            exec_path,
            base_slug,
            slug,
        });
    }

    pub fn data_home(&self) -> PathBuf {
        self.data_home_override
            .clone()
            .unwrap_or_else(host_xdg_data_home)
    }

    /// Where the AppImage will land, honoring the AppImage conflict policy.
    fn planned_exec_path(&self, app: &LoadedApp) -> PathBuf {
        match &self.planned {
            Some(planned) => planned.exec_path.clone(),
            None => self.target_dir.join(&app.info.file_name),
        }
    }

    /// Slug the `.desktop` entry and icon will be written under (`<slug>-N` for Keep both).
    fn planned_desktop_slug(&self, opts: &DesktopEntryOptions) -> String {
        let base = desktop_slug(opts);
        match &self.planned {
            Some(planned) if planned.base_slug == base => planned.slug.clone(),
            _ => base,
        }
    }

    pub fn toggle_desktop_entry(&mut self) {
        self.create_desktop_entry = !self.create_desktop_entry;
        self.refresh_conflict();
    }

    pub fn toggle_conflict_policy(&mut self) {
        self.conflict_policy = toggled_policy(self.conflict_policy);
        // The AppImage path changes with Keep both, which decides whether an existing
        // Instally entry is this app's own (a reinstall) or another app's.
        self.refresh_conflict();
    }

    pub fn toggle_desktop_conflict_policy(&mut self) {
        self.desktop_conflict_policy = toggled_policy(self.desktop_conflict_policy);
        self.refresh_conflict();
    }

    /// File name of the existing entry the desktop conflict pill refers to.
    pub fn desktop_conflict_filename(&self) -> Option<String> {
        match &self.stage {
            Stage::Loaded(app) if self.desktop_conflict.is_conflict() => {
                let opts = app.effective_desktop_options(self.create_desktop_entry);
                Some(format!("{}.desktop", desktop_slug(&opts)))
            }
            _ => None,
        }
    }

    pub fn toggle_category(&mut self, category: &str) {
        if let Stage::Loaded(app) = &mut self.stage {
            if let Some(idx) = app
                .desktop
                .categories
                .iter()
                .position(|c| c.eq_ignore_ascii_case(category))
            {
                app.desktop.categories.remove(idx);
            } else {
                app.desktop.categories.push(category.to_string());
            }
        }
    }

    pub fn has_category(&self, category: &str) -> bool {
        match &self.stage {
            Stage::Loaded(app) => app
                .desktop
                .categories
                .iter()
                .any(|c| c.eq_ignore_ascii_case(category)),
            _ => false,
        }
    }

    pub fn desktop_preview_path(&self) -> String {
        let slug = match &self.stage {
            Stage::Loaded(app) => {
                let opts = app.effective_desktop_options(self.create_desktop_entry);
                self.planned_desktop_slug(&opts)
            }
            _ => "appimage".to_string(),
        };
        let path = self
            .data_home()
            .join("applications")
            .join(format!("{slug}.desktop"));
        collapse_tilde(&path)
    }

    pub fn render_desktop_preview(&self) -> String {
        match &self.stage {
            Stage::Loaded(app) => {
                let opts = app.effective_desktop_options(self.create_desktop_entry);
                let exec_path = self.planned_exec_path(app);
                let data_home = self.data_home();
                let slug = self.planned_desktop_slug(&opts);
                let icon_ref = app
                    .info
                    .icon
                    .as_ref()
                    .filter(|i| !i.bytes.is_empty())
                    .and_then(|icon| installed_icon_path(&data_home, &slug, icon.format))
                    .map(|p| p.to_string_lossy().into_owned());
                render_desktop_entry(&opts, &exec_path, icon_ref.as_deref())
            }
            _ => String::new(),
        }
    }

    pub fn toggle_customize(&mut self, tx: &mut Tx) {
        self.customize_open = !self.customize_open;
        if !self.customize_open {
            self.show_raw_desktop = false;
        }
        self.sync_window_height(tx);
    }

    pub fn sync_window_height(&self, tx: &mut Tx) {
        let height = if self.customize_open {
            if self.show_raw_desktop {
                WINDOW_HEIGHT_EXPANDED + 132.0
            } else {
                WINDOW_HEIGHT_EXPANDED
            }
        } else {
            WINDOW_HEIGHT_COMPACT
        };
        tx.resize_window((WINDOW_WIDTH, height));
    }

    pub fn point_hits_folder(&self, point: [f32; 2]) -> bool {
        let Some([x, y, w, h]) = self.folder_rect else {
            return false;
        };
        let pad = 12.0;
        point[0] >= x - pad
            && point[0] <= x + w + pad
            && point[1] >= y - pad
            && point[1] <= y + h + pad
    }

    fn point_outside_window(&self, point: [f32; 2]) -> bool {
        let Some([x, y, w, h]) = self.window_rect else {
            return false;
        };
        point[0] < x || point[0] > x + w || point[1] < y || point[1] > y + h
    }

    pub fn drop_target_at(&self, point: [f32; 2]) -> DropTarget {
        if self.point_outside_window(point) {
            DropTarget::OutsideWindow
        } else if self.point_hits_folder(point) {
            DropTarget::Folder
        } else {
            DropTarget::Stage
        }
    }

    pub fn run_install(&mut self, tx: &mut Tx) {
        if self.editing_target_dir {
            self.commit_target_dir_edit();
        }
        let (req, app_name, icon_pixels) = match &self.stage {
            Stage::Loaded(app) => {
                let desktop = app.effective_desktop_options(self.create_desktop_entry);
                let app_name = desktop.name.clone();
                let req = InstallRequest {
                    source_path: app.info.source_path.clone(),
                    target_dir: self.target_dir.clone(),
                    target_filename: Some(app.info.file_name.clone()),
                    move_file: self.move_file,
                    conflict_policy: self.conflict_policy,
                    desktop_conflict_policy: self.desktop_conflict_policy,
                    desktop,
                    icon: app.info.icon.clone(),
                    xdg_data_home_override: self.data_home_override.clone(),
                };
                (req, app_name, app.icon_pixels.clone())
            }
            _ => return,
        };

        self.reset_drag();
        match install_appimage(&req) {
            Ok(result) => {
                self.error_banner = None;
                self.status_notice = None;
                self.customize_open = false;
                self.show_raw_desktop = false;
                self.primary_btn_hovered = false;
                self.install_burst_pending = true;
                self.install_burst_snapshot = false;
                self.stage = Stage::Installed(Box::new(InstalledView {
                    app_name,
                    icon_pixels,
                    result,
                }));
                self.refresh_conflict();
                self.sync_window_height(tx);
            }
            Err(err) => {
                self.error_banner = Some(format!("Installation failed: {err}"));
            }
        }
    }

    pub fn launch_installed(&mut self) {
        let Stage::Installed(installed) = &self.stage else {
            return;
        };
        match launch_installed_app(&installed.result.installed_path) {
            Ok(()) => {
                self.status_notice = Some(format!("Launched {}", installed.app_name));
                self.error_banner = None;
            }
            Err(err) => {
                self.error_banner = Some(format!("Could not launch {}: {err}", installed.app_name));
            }
        }
    }

    pub fn open_link(&mut self, url: &str) {
        if let Err(err) = open_url(url) {
            self.error_banner = Some(format!("Could not open {url}: {err}"));
        }
    }

    pub fn reveal_installed(&mut self, tx: &mut Tx) {
        let Stage::Installed(installed) = &self.stage else {
            return;
        };
        let path: &Path = &installed.result.installed_path;
        match tx.reveal_path(path) {
            Ok(()) => {
                self.status_notice = Some(format!(
                    "Revealed {} in file manager",
                    collapse_tilde(path)
                ));
                self.error_banner = None;
            }
            Err(err) => {
                self.error_banner = Some(format!("Could not open folder: {err}"));
            }
        }
    }
}

fn toggled_policy(policy: ConflictPolicy) -> ConflictPolicy {
    match policy {
        ConflictPolicy::Overwrite => ConflictPolicy::KeepBoth,
        _ => ConflictPolicy::Overwrite,
    }
}

/// Builds a rich, deterministic sample `AppImageInfo` (`Obsidian`, 112.4 MB) for `--scene` snapshots.
pub fn sample_obsidian_info() -> AppImageInfo {
    AppImageInfo {
        source_path: PathBuf::from("/home/user/Downloads/Obsidian-1.7.7.AppImage"),
        file_name: "Obsidian-1.7.7.AppImage".to_string(),
        file_size: 117_860_000, // 112.4 MB
        is_appimage_type2: true,
        name: "Obsidian".to_string(),
        comment: "Private, local-first knowledge base".to_string(),
        generic_name: Some("Knowledge Base".to_string()),
        categories: vec!["Office".to_string(), "Utility".to_string()],
        terminal: false,
        startup_wm_class: Some("obsidian".to_string()),
        mime_types: vec!["x-scheme-handler/obsidian".to_string()],
        icon: Some(ExtractedIcon {
            bytes: SAMPLE_OBSIDIAN_SVG.to_vec(),
            format: IconFormat::Svg,
            source_name: "obsidian.svg".to_string(),
        }),
        extracted_from_squashfs: true,
    }
}

pub fn scene_empty(s: &mut AppState) {
    s.theme_override = None;
    s.stage = Stage::Empty;
    s.target_dir = expand_tilde("~/Applications");
    s.target_dir_edit = TextEdit::new("~/Applications");
    s.config.default_install_dir = s.target_dir.clone();
    s.editing_target_dir = false;
    s.customize_open = false;
    s.show_raw_desktop = false;
    s.os_drop_hover = false;
    s.has_conflict = false;
    s.desktop_conflict = DesktopEntryConflict::None;
    s.planned = None;
    s.conflict_policy = ConflictPolicy::Overwrite;
    s.desktop_conflict_policy = ConflictPolicy::KeepBoth;
    s.primary_btn_hovered = false;
    s.window_focused = true;
    s.hovered_titlebar_btn = None;
    s.brand_hovered = false;
    s.install_burst_pending = false;
    s.install_burst_snapshot = false;
    s.error_banner = None;
    s.status_notice = None;
    s.reset_drag();
}

pub fn scene_loaded(s: &mut AppState) {
    scene_empty(s);
    let info = sample_obsidian_info();
    s.stage = Stage::Loaded(Box::new(LoadedApp::from_info(
        info,
        &s.config.default_categories,
    )));
    s.create_desktop_entry = true;
    s.move_file = true;
}

pub fn scene_loaded_dark(s: &mut AppState) {
    scene_loaded(s);
    s.theme_override = Some(true);
}

pub fn scene_dragging(s: &mut AppState) {
    scene_loaded(s);
    s.drag = DragState::Dragging { over: DropTarget::Folder };
    // Position the lifted app icon hovering cleanly over the highlighted right destination folder
    // so both the lifted app icon and the open industrial Applications folder underneath read clearly.
    s.drag_offset.set([264.0, -22.0]);
    s.drag_scale.set(1.07);
    s.drag_rotation.set(0.045);
}

pub fn scene_drag_out(s: &mut AppState) {
    scene_loaded(s);
    s.drag = DragState::Dragging { over: DropTarget::OutsideWindow };
    // Icon half past the left edge, as if the pointer just left the window.
    s.drag_offset.set([-135.0, 12.0]);
    s.drag_scale.set(1.07);
    s.drag_rotation.set(-0.045);
}

pub fn scene_drop_hover(s: &mut AppState) {
    scene_empty(s);
    s.os_drop_hover = true;
}

pub fn scene_customize(s: &mut AppState) {
    scene_loaded(s);
    s.customize_open = true;
    s.editing_target_dir = true;
    s.show_raw_desktop = false;
    if let Stage::Loaded(app) = &mut s.stage {
        app.extra_args_edit = TextEdit::new("--ozone-platform=wayland");
    }
}

/// Loaded app whose AppImage and `.desktop` entry both already exist (set directly so the
/// snapshot does not depend on the machine's real files).
pub fn scene_desktop_conflict(s: &mut AppState) {
    scene_loaded(s);
    s.has_conflict = true;
    s.desktop_conflict = DesktopEntryConflict::Foreign;
}

pub fn scene_installed(s: &mut AppState) {
    scene_empty(s);
    let info = sample_obsidian_info();
    let icon_pixels = info.icon.as_ref().and_then(decode_extracted_icon);
    let installed_path = expand_tilde("~/Applications/Obsidian-1.7.7.AppImage");
    let desktop_entry_path = Some(expand_tilde(
        "~/.local/share/applications/obsidian.desktop",
    ));
    let icon_path = Some(expand_tilde("~/.local/share/icons/instally/obsidian.svg"));
    s.stage = Stage::Installed(Box::new(InstalledView {
        app_name: "Obsidian".to_string(),
        icon_pixels,
        result: InstallResult {
            installed_path,
            desktop_entry_path,
            icon_path,
            moved: true,
            warnings: Vec::new(),
        },
    }));
    s.install_burst_snapshot = true;
}
