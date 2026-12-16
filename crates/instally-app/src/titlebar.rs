use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use instally_core::{host_xdg_data_home, is_flatpak};
use rune::tok::motion;
use rune::{
    Color, Cursor, Cx, DecorationMode, El, Icon, ImageLimits, Pixels, SurfaceFit, SvgRasterOptions,
    TextStyle, Tx, el, icon, raster_rgba_contain, row, svg_rgba_with_options, text,
};

use crate::assets::{
    GITHUB_ICON, KOFI_ICON, LOGO_BADGE_ICON, WIN_CLOSE_ICON, WIN_MAXIMIZE_ICON, WIN_MINIMIZE_ICON,
    WIN_RESTORE_ICON,
};
use crate::state::AppState;
use crate::theme::Palette;

/// Unified custom title bar height in logical points.
pub const TITLEBAR_HEIGHT: f32 = 36.0;

const BUTTON_SIZE: f32 = 24.0;
const BUTTON_GAP: f32 = 4.0;
const OS_ICON_SIZE: f32 = 15.0;
const FALLBACK_ICON_SIZE: f32 = 14.0;
const ICON_RASTER_PX: u32 = 48;

/// Shared by both faces of the brand, so swapping them never moves its edge out from under the
/// pointer and flickers.
const BRAND_WIDTH: f32 = 104.0;

const GITHUB_URL: &str = "https://github.com/gabors0/instally";
const KOFI_URL: &str = "https://ko-fi.com/gabors0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowButton {
    Minimize,
    Maximize,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonsSide {
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonLayout {
    pub side: ButtonsSide,
    pub buttons: Vec<WindowButton>,
}

impl Default for ButtonLayout {
    fn default() -> Self {
        Self {
            side: ButtonsSide::Right,
            buttons: vec![
                WindowButton::Minimize,
                WindowButton::Maximize,
                WindowButton::Close,
            ],
        }
    }
}

struct SystemWindowIcons {
    minimize: Option<Pixels>,
    maximize: Option<Pixels>,
    restore: Option<Pixels>,
    close: Option<Pixels>,
}

struct SystemTitlebarAssets {
    layout: ButtonLayout,
    icons: SystemWindowIcons,
}

static SYSTEM_TITLEBAR: OnceLock<SystemTitlebarAssets> = OnceLock::new();

fn system_titlebar() -> &'static SystemTitlebarAssets {
    SYSTEM_TITLEBAR.get_or_init(|| SystemTitlebarAssets {
        layout: detect_button_layout(),
        icons: load_system_window_icons(),
    })
}

/// Renders the unified custom title bar: Instally's logo and title on one side,
/// and the OS-themed window control buttons on the opposite side, with native
/// drag-to-move, double-click-to-maximize, and compositor window-menu support.
pub fn unified_titlebar(s: &AppState, cx: &Cx<AppState>, p: Palette) -> El {
    let assets = system_titlebar();
    let layout = s.titlebar_layout_override.as_ref().unwrap_or(&assets.layout);
    let maximized = cx.is_maximized();
    let full_screen = cx.is_full_screen();
    let actions = cx.window_actions();
    let insets = cx.chrome_insets();

    let server_decorated = cx.decoration_mode() == DecorationMode::Server;
    let host_draws_controls = insets.leading > 0.0 || insets.trailing > 0.0;
    let show_controls = !server_decorated && !host_draws_controls;

    let buttons_on_left = show_controls && layout.side == ButtonsSide::Left;

    let brand_text_color = if s.window_focused {
        p.text
    } else {
        p.text_secondary
    };
    let brand_opacity = if s.window_focused { 1.0 } else { 0.72 };

    let brand_face = if s.brand_hovered {
        row()
            .key("brand-links")
            .items_center()
            .gap(BUTTON_GAP)
            .child(brand_link("link-github", "Instally on GitHub", &GITHUB_ICON, GITHUB_URL, p))
            .child(brand_link("link-kofi", "Support on Ko-fi", &KOFI_ICON, KOFI_URL, p))
            .child(
                text(version_label(env!("CARGO_PKG_VERSION")))
                    .key("brand-version")
                    .font(TextStyle::new(11.5, 500.0).mono())
                    .color(p.text_secondary),
            )
    } else {
        row()
            .key("brand-title")
            .items_center()
            .gap(7.0)
            .opacity(brand_opacity)
            .child(icon(&LOGO_BADGE_ICON, 18.0))
            .child(
                text("instally")
                    .font(TextStyle::new(12.5, 600.0).mono())
                    .color(brand_text_color),
            )
    };
    let mut brand = row()
        .key("titlebar-brand")
        .w(BRAND_WIDTH)
        .h_full()
        .items_center()
        .on_hover_change(|s: &mut AppState, over, _| s.brand_hovered = over)
        .child(brand_face);
    if buttons_on_left {
        brand = brand.justify_end();
    }

    let controls = if show_controls {
        let mut cluster = row()
            .key("titlebar-controls")
            .items_center()
            .gap(BUTTON_GAP)
            .no_window_drag();

        let mut any_button = false;
        for &btn in &layout.buttons {
            let allowed = match btn {
                WindowButton::Minimize => actions.minimize != Some(false) && !full_screen,
                WindowButton::Maximize => {
                    actions.maximize != Some(false) || maximized || full_screen
                }
                WindowButton::Close => actions.close != Some(false),
            };
            if !allowed {
                continue;
            }
            any_button = true;
            cluster = cluster.child(window_control_button(
                s,
                btn,
                maximized,
                full_screen,
                &assets.icons,
                p,
            ));
        }
        any_button.then_some(cluster)
    } else {
        None
    };

    let buttons_on_left = buttons_on_left && controls.is_some();
    let pad_left = if buttons_on_left { 8.0_f32 } else { 14.0_f32 }.max(insets.leading);
    let pad_right = if buttons_on_left { 14.0_f32 } else { 8.0_f32 }.max(insets.trailing);

    let mut bar = row()
        .key("header-bar")
        .w_full()
        .h(TITLEBAR_HEIGHT)
        .pl(pad_left)
        .pr(pad_right)
        .fill(p.canvas)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.hairline)
        .items_center()
        .justify_between();

    if actions.maximize != Some(false) || maximized {
        bar = bar.window_drag();
    } else {
        bar = bar.window_drag_only();
    }

    if buttons_on_left {
        if let Some(ctrl) = controls {
            bar = bar.child(ctrl);
        }
        bar.child(brand)
    } else {
        bar = bar.child(brand);
        if let Some(ctrl) = controls {
            bar = bar.child(ctrl);
        }
        bar
    }
}

/// `"1.0.0"` → `"v1.0"`, while patch releases keep their full number.
pub fn version_label(version: &str) -> String {
    format!("v{}", version.strip_suffix(".0").unwrap_or(version))
}

fn brand_link(
    key: &'static str,
    label: &'static str,
    glyph: &'static Icon,
    url: &'static str,
    p: Palette,
) -> El {
    el()
        .key(key)
        .role("link")
        .label(label)
        .focusable(false)
        .no_window_drag()
        .cursor(Cursor::Pointer)
        .size(BUTTON_SIZE, BUTTON_SIZE)
        .radius(BUTTON_SIZE * 0.5)
        .center()
        .fill(Color::TRANSPARENT)
        .hover(p.control_hover)
        .press(p.control_press)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut AppState, _: &mut Tx| s.open_link(url))
        .child(icon(glyph, 15.0).color(p.text).a11y_hidden())
}

fn window_control_button(
    s: &AppState,
    button: WindowButton,
    maximized: bool,
    full_screen: bool,
    icons: &SystemWindowIcons,
    p: Palette,
) -> El {
    let hovered = s.hovered_titlebar_btn == Some(button);
    let is_restore = maximized || full_screen;

    let (key, label, os_pixels, fallback_icon) = match button {
        WindowButton::Minimize => (
            "btn-window-minimize",
            "Minimize window",
            icons.minimize.as_ref(),
            &WIN_MINIMIZE_ICON,
        ),
        WindowButton::Maximize if is_restore => (
            "btn-window-maximize",
            "Restore window",
            icons.restore.as_ref().or(icons.maximize.as_ref()),
            &WIN_RESTORE_ICON,
        ),
        WindowButton::Maximize => (
            "btn-window-maximize",
            "Maximize window",
            icons.maximize.as_ref(),
            &WIN_MAXIMIZE_ICON,
        ),
        WindowButton::Close => (
            "btn-window-close",
            "Close window",
            icons.close.as_ref(),
            &WIN_CLOSE_ICON,
        ),
    };

    let is_close = button == WindowButton::Close;
    let rest_ink = if s.window_focused {
        p.text_secondary
    } else {
        p.text_muted
    };
    let ink = if is_close && hovered {
        Color::WHITE
    } else if hovered {
        p.text
    } else {
        rest_ink
    };

    let (hover_fill, press_fill) = if is_close {
        (p.error, p.error.alpha(0.82))
    } else {
        (p.control_hover, p.control_press)
    };

    let glyph = match os_pixels {
        Some(px) => el()
            .size(OS_ICON_SIZE, OS_ICON_SIZE)
            .pixels_fit(px, SurfaceFit::Fit)
            .pixels_tint(ink)
            .a11y_hidden(),
        None => icon(fallback_icon, FALLBACK_ICON_SIZE)
            .color(ink)
            .a11y_hidden(),
    };

    let mut btn = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(false)
        .no_window_drag()
        .cursor(Cursor::Pointer)
        .size(BUTTON_SIZE, BUTTON_SIZE)
        .radius(BUTTON_SIZE * 0.5)
        .center()
        .fill(Color::TRANSPARENT)
        .hover(hover_fill)
        .press(press_fill)
        .motion(motion::SNAPPY)
        .on_hover_change(move |s: &mut AppState, over, _| {
            if over {
                s.hovered_titlebar_btn = Some(button);
            } else if s.hovered_titlebar_btn == Some(button) {
                s.hovered_titlebar_btn = None;
            }
        })
        .on_press(move |_: &mut AppState, tx: &mut Tx| match button {
            WindowButton::Minimize => tx.minimize(),
            WindowButton::Maximize if full_screen => tx.set_full_screen(false),
            WindowButton::Maximize => tx.toggle_maximized(),
            WindowButton::Close => tx.close_window(),
        })
        .child(glyph);

    if button == WindowButton::Maximize {
        btn = btn.checked(is_restore);
    }

    btn
}

// ---------------------------------------------------------------------------
// Desktop environment detection & OS button layout parsing
// ---------------------------------------------------------------------------

/// Pure, testable resolution for the host desktop's XDG config directory.
///
/// Inside a Flatpak sandbox, `XDG_CONFIG_HOME` is rewritten to `~/.var/app/<app-id>/config`,
/// which never contains host desktop files (`kwinrc`, `kdeglobals`, `gtk-4.0/settings.ini`).
/// When `in_flatpak` is `true`, this resolves to `$HOME/.config` instead.
fn resolve_host_xdg_config_dir(
    in_flatpak: bool,
    xdg_config_home: Option<OsString>,
    home: Option<OsString>,
) -> Option<PathBuf> {
    if !in_flatpak
        && let Some(dir) = xdg_config_home
        && !dir.is_empty()
    {
        return Some(PathBuf::from(dir));
    }

    home.filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".config"))
}

fn host_xdg_config_dir() -> Option<PathBuf> {
    resolve_host_xdg_config_dir(
        is_flatpak(),
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
    )
}

fn desktop_has_entry(target: &str) -> bool {
    std::env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .is_some_and(|raw| {
            raw.split(':')
                .any(|entry| entry.trim().eq_ignore_ascii_case(target))
        })
}

fn is_kde_desktop() -> bool {
    desktop_has_entry("KDE")
}

fn is_gnome_desktop() -> bool {
    desktop_has_entry("GNOME") || desktop_has_entry("Ubuntu") || desktop_has_entry("Pop")
}

fn build_layout_from_sides(
    left_iter: impl IntoIterator<Item = WindowButton>,
    right_iter: impl IntoIterator<Item = WindowButton>,
) -> ButtonLayout {
    let mut seen = [false; 3];
    let idx_of = |b: WindowButton| match b {
        WindowButton::Minimize => 0,
        WindowButton::Maximize => 1,
        WindowButton::Close => 2,
    };

    let mut left = Vec::with_capacity(3);
    for b in left_iter {
        let idx = idx_of(b);
        if !seen[idx] {
            seen[idx] = true;
            left.push(b);
        }
    }

    let mut right = Vec::with_capacity(3);
    for b in right_iter {
        let idx = idx_of(b);
        if !seen[idx] {
            seen[idx] = true;
            right.push(b);
        }
    }

    let left_has_close = left.contains(&WindowButton::Close);
    let right_has_close = right.contains(&WindowButton::Close);

    if left_has_close || (!right_has_close && left.len() > right.len()) {
        ButtonLayout {
            side: ButtonsSide::Left,
            buttons: left,
        }
    } else if !right.is_empty() {
        ButtonLayout {
            side: ButtonsSide::Right,
            buttons: right,
        }
    } else {
        ButtonLayout::default()
    }
}

/// Parses KDE KWin's `kwinrc` (`[org.kde.kdecoration2]` `ButtonsOnLeft` / `ButtonsOnRight`).
/// KWin codes: `I` = minimize, `A` = maximize, `X` = close.
pub fn parse_kwinrc_button_layout(contents: &str) -> Option<ButtonLayout> {
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let mut in_section = false;
    let mut left = None;
    let mut right = None;

    for line in contents.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            in_section = section.trim() == "org.kde.kdecoration2";
            continue;
        }
        if !in_section {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match k.trim() {
            "ButtonsOnLeft" => left = Some(v.trim()),
            "ButtonsOnRight" => right = Some(v.trim()),
            _ => {}
        }
    }

    if left.is_none() && right.is_none() {
        return None;
    }

    fn decode(codes: &str) -> impl Iterator<Item = WindowButton> + '_ {
        codes.chars().filter_map(|c| match c {
            'I' => Some(WindowButton::Minimize),
            'A' => Some(WindowButton::Maximize),
            'X' => Some(WindowButton::Close),
            _ => None,
        })
    }

    Some(build_layout_from_sides(
        decode(left.unwrap_or("")),
        decode(right.unwrap_or("HIAX")),
    ))
}

/// Parses a GTK / GNOME decoration layout string (`left:right`, e.g. `icon:minimize,maximize,close`
/// or `close,minimize,maximize:`).
pub fn parse_gtk_decoration_layout(raw: &str) -> ButtonLayout {
    let cleaned = raw.trim().trim_matches(['\'', '"']);
    let parse_token = |tok: &str| match tok.trim().to_ascii_lowercase().as_str() {
        "minimize" => Some(WindowButton::Minimize),
        "maximize" => Some(WindowButton::Maximize),
        "close" => Some(WindowButton::Close),
        _ => None,
    };

    match cleaned.split_once(':') {
        Some((left, right)) => build_layout_from_sides(
            left.split(',').filter_map(parse_token),
            right.split(',').filter_map(parse_token),
        ),
        None => build_layout_from_sides(
            cleaned.split(',').filter_map(parse_token),
            std::iter::empty(),
        ),
    }
}

/// Parses an INI key under a named section (case-insensitive section and key match).
fn parse_ini_key(contents: &str, target_section: &str, target_key: &str) -> Option<String> {
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let mut in_section = false;
    let mut found = None;

    for line in contents.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            in_section = section.trim().eq_ignore_ascii_case(target_section);
            continue;
        }
        if !in_section {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case(target_key) {
            let trimmed = v.trim().trim_matches(['\'', '"']);
            if !trimmed.is_empty() {
                found = Some(trimmed.to_string());
            }
        }
    }

    found
}

pub fn parse_gtk_settings_ini_button_layout(contents: &str) -> Option<ButtonLayout> {
    parse_ini_key(contents, "Settings", "gtk-decoration-layout")
        .map(|v| parse_gtk_decoration_layout(&v))
}

fn read_kwinrc_button_layout() -> Option<ButtonLayout> {
    let contents = std::fs::read_to_string(host_xdg_config_dir()?.join("kwinrc")).ok()?;
    parse_kwinrc_button_layout(&contents)
}

fn read_gtk_settings_ini_button_layout() -> Option<ButtonLayout> {
    let config = host_xdg_config_dir()?;
    for dir in ["gtk-4.0", "gtk-3.0"] {
        if let Ok(contents) = std::fs::read_to_string(config.join(dir).join("settings.ini"))
            && let Some(layout) = parse_gtk_settings_ini_button_layout(&contents)
        {
            return Some(layout);
        }
    }
    None
}

fn read_gsettings_value(schema: &str, key: &str) -> Option<String> {
    // Inside a Flatpak sandbox, `gsettings` reads the Freedesktop runtime's default schemas
    // (`Adwaita`, `appmenu:close`) rather than the host desktop's dconf database.
    if is_flatpak() {
        return None;
    }
    let out = Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let raw = String::from_utf8(out.stdout).ok()?;
    let trimmed = raw.trim().trim_matches(['\'', '"']);
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn detect_button_layout() -> ButtonLayout {
    if is_kde_desktop() {
        read_kwinrc_button_layout()
            .or_else(read_gtk_settings_ini_button_layout)
            .unwrap_or_default()
    } else if is_gnome_desktop() {
        read_gsettings_value("org.gnome.desktop.wm.preferences", "button-layout")
            .map(|v| parse_gtk_decoration_layout(&v))
            .or_else(read_gtk_settings_ini_button_layout)
            .unwrap_or_default()
    } else {
        read_gtk_settings_ini_button_layout()
            .or_else(|| {
                read_gsettings_value("org.gnome.desktop.wm.preferences", "button-layout")
                    .map(|v| parse_gtk_decoration_layout(&v))
            })
            .or_else(read_kwinrc_button_layout)
            .unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// OS icon theme resolution & symbolic icon rasterization
// ---------------------------------------------------------------------------

fn push_unique_theme(themes: &mut Vec<String>, name: &str) {
    let trimmed = name.trim();
    if !trimmed.is_empty() && !themes.iter().any(|t| t == trimmed) {
        themes.push(trimmed.to_string());
    }
}

fn detect_icon_theme_candidates() -> Vec<String> {
    let mut themes = Vec::new();
    let kde = is_kde_desktop();

    if let Some(config) = host_xdg_config_dir() {
        if kde
            && let Ok(contents) = std::fs::read_to_string(config.join("kdeglobals"))
            && let Some(theme) = parse_ini_key(&contents, "Icons", "Theme")
        {
            push_unique_theme(&mut themes, &theme);
        }

        for dir in ["gtk-4.0", "gtk-3.0"] {
            if let Ok(contents) = std::fs::read_to_string(config.join(dir).join("settings.ini"))
                && let Some(theme) = parse_ini_key(&contents, "Settings", "gtk-icon-theme-name")
            {
                push_unique_theme(&mut themes, &theme);
            }
        }

        if !kde
            && let Ok(contents) = std::fs::read_to_string(config.join("kdeglobals"))
            && let Some(theme) = parse_ini_key(&contents, "Icons", "Theme")
        {
            push_unique_theme(&mut themes, &theme);
        }
    }

    if themes.is_empty()
        && !kde
        && let Some(theme) = read_gsettings_value("org.gnome.desktop.interface", "icon-theme")
    {
        push_unique_theme(&mut themes, &theme);
    }

    let fallbacks: &[&str] = if kde {
        &["breeze-dark", "breeze", "Adwaita", "hicolor"]
    } else {
        &["Adwaita", "breeze-dark", "breeze", "hicolor"]
    };
    for fallback in fallbacks {
        push_unique_theme(&mut themes, fallback);
    }

    themes
}

fn icon_search_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut push_existing = |path: PathBuf| {
        if path.is_dir() && !roots.contains(&path) {
            roots.push(path);
        }
    };

    push_existing(host_xdg_data_home().join("icons"));

    if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
        push_existing(PathBuf::from(home).join(".icons"));
    }

    // Host icon theme mounts when running inside a Flatpak sandbox.
    push_existing(PathBuf::from("/run/host/user-share/icons"));
    push_existing(PathBuf::from("/run/host/share/icons"));

    let data_dirs = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
    for dir in data_dirs.split(':').filter(|d| !d.is_empty()) {
        push_existing(PathBuf::from(dir).join("icons"));
    }

    push_existing(PathBuf::from("/usr/share/icons"));

    roots
}

/// Parses `Inherits` and `Directories` from an icon theme's `index.theme`.
pub fn parse_index_theme(contents: &str) -> (Vec<String>, Vec<String>) {
    let inherits = parse_ini_key(contents, "Icon Theme", "Inherits")
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();

    let directories = parse_ini_key(contents, "Icon Theme", "Directories")
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();

    (inherits, directories)
}

fn collect_theme_chain(seeds: &[String], roots: &[PathBuf]) -> Vec<String> {
    let mut visited = HashSet::new();
    let mut ordered = Vec::new();
    let mut queue: Vec<String> = seeds.iter().rev().cloned().collect();

    while let Some(theme) = queue.pop() {
        if !visited.insert(theme.clone()) {
            continue;
        }
        ordered.push(theme.clone());

        for root in roots {
            let index = root.join(&theme).join("index.theme");
            if let Ok(contents) = std::fs::read_to_string(index) {
                let (inherits, _) = parse_index_theme(&contents);
                for parent in inherits.into_iter().rev() {
                    if !visited.contains(&parent) {
                        queue.push(parent);
                    }
                }
                break;
            }
        }
    }

    ordered
}

const PREFERRED_ICON_SUBDIRS: &[&str] = &[
    "symbolic/ui",
    "symbolic/actions",
    "actions/16",
    "actions/symbolic",
    "16x16/actions",
    "16/actions",
    "actions/22",
    "actions/24",
    "22x22/actions",
    "24x24/actions",
    "scalable/actions",
    "scalable/ui",
    "ui/16",
    "16x16/ui",
    "symbolic/status",
];

fn find_icon_in_theme_dir(theme_dir: &Path, icon_names: &[&str]) -> Option<PathBuf> {
    let mut subdirs: Vec<String> = PREFERRED_ICON_SUBDIRS
        .iter()
        .map(|s| (*s).to_string())
        .collect();

    if let Ok(contents) = std::fs::read_to_string(theme_dir.join("index.theme")) {
        let (_, dirs) = parse_index_theme(&contents);
        for d in dirs {
            let lower = d.to_ascii_lowercase();
            let relevant = lower.contains("symbolic")
                || lower.contains("action")
                || lower.contains("/ui")
                || lower.starts_with("ui/");
            if relevant && !subdirs.contains(&d) {
                subdirs.push(d);
            }
        }
    }

    // Prefer SVG over PNG, and earlier icon names (`*-symbolic`) over later fallbacks.
    for ext in ["svg", "png"] {
        for name in icon_names {
            let file_name = format!("{name}.{ext}");
            for sub in &subdirs {
                let candidate = theme_dir.join(sub).join(&file_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    None
}

fn find_system_icon(theme_chain: &[String], roots: &[PathBuf], icon_names: &[&str]) -> Option<PathBuf> {
    for theme in theme_chain {
        for root in roots {
            let dir = root.join(theme);
            if !dir.is_dir() {
                continue;
            }
            if let Some(found) = find_icon_in_theme_dir(&dir, icon_names) {
                return Some(found);
            }
        }
    }
    None
}

fn decode_icon_file(path: &Path) -> Option<Pixels> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.is_empty() {
        return None;
    }

    let is_svg = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));

    let decoded = if is_svg {
        svg_rgba_with_options(&bytes, &SvgRasterOptions::new(ICON_RASTER_PX)).ok()
    } else {
        raster_rgba_contain(&bytes, ICON_RASTER_PX, ICON_RASTER_PX, ImageLimits::default()).ok()
    };

    decoded.and_then(|(w, h, rgba)| {
        if w > 0 && h > 0 && rgba.len() == (w as usize) * (h as usize) * 4 {
            Some(Pixels::from_rgba(w, h, rgba))
        } else {
            None
        }
    })
}

fn load_system_window_icons() -> SystemWindowIcons {
    let roots = icon_search_roots();
    if roots.is_empty() {
        return SystemWindowIcons {
            minimize: None,
            maximize: None,
            restore: None,
            close: None,
        };
    }

    let seeds = detect_icon_theme_candidates();
    let chain = collect_theme_chain(&seeds, &roots);

    let load = |names: &[&str]| {
        find_system_icon(&chain, &roots, names).and_then(|path| decode_icon_file(&path))
    };

    SystemWindowIcons {
        minimize: load(&["window-minimize-symbolic", "window-minimize"]),
        maximize: load(&["window-maximize-symbolic", "window-maximize"]),
        restore: load(&["window-restore-symbolic", "window-restore"]),
        close: load(&["window-close-symbolic", "window-close"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_kde_kwinrc_default_right_and_left_overrides() {
        let default_right = r#"
[org.kde.kdecoration2]
ButtonsOnLeft=MFES
library=org.kde.breeze
"#;
        let layout = parse_kwinrc_button_layout(default_right).expect("kwinrc layout");
        assert_eq!(layout.side, ButtonsSide::Right);
        assert_eq!(
            layout.buttons,
            vec![
                WindowButton::Minimize,
                WindowButton::Maximize,
                WindowButton::Close,
            ]
        );

        let left_layout = r#"
[org.kde.kdecoration2]
ButtonsOnLeft=XIA
ButtonsOnRight=H
"#;
        let layout = parse_kwinrc_button_layout(left_layout).expect("kwinrc left layout");
        assert_eq!(layout.side, ButtonsSide::Left);
        assert_eq!(
            layout.buttons,
            vec![
                WindowButton::Close,
                WindowButton::Minimize,
                WindowButton::Maximize,
            ]
        );
    }

    #[test]
    fn parses_gtk_and_gnome_decoration_layouts() {
        let gnome_default = parse_gtk_decoration_layout("'appmenu:close'");
        assert_eq!(gnome_default.side, ButtonsSide::Right);
        assert_eq!(gnome_default.buttons, vec![WindowButton::Close]);

        let mac_style = parse_gtk_decoration_layout("close,minimize,maximize:");
        assert_eq!(mac_style.side, ButtonsSide::Left);
        assert_eq!(
            mac_style.buttons,
            vec![
                WindowButton::Close,
                WindowButton::Minimize,
                WindowButton::Maximize,
            ]
        );

        let ini = r#"
[Settings]
gtk-decoration-layout=icon:minimize,maximize,close
"#;
        let parsed = parse_gtk_settings_ini_button_layout(ini).expect("gtk ini");
        assert_eq!(parsed.side, ButtonsSide::Right);
        assert_eq!(
            parsed.buttons,
            vec![
                WindowButton::Minimize,
                WindowButton::Maximize,
                WindowButton::Close,
            ]
        );
    }

    #[test]
    fn parses_index_theme_inherits_and_directories() {
        let index = r#"
[Icon Theme]
Name=Adwaita
Inherits=AdwaitaLegacy,hicolor
Directories=16x16/actions,symbolic/ui,scalable/actions
"#;
        let (inherits, dirs) = parse_index_theme(index);
        assert_eq!(inherits, vec!["AdwaitaLegacy", "hicolor"]);
        assert_eq!(dirs, vec!["16x16/actions", "symbolic/ui", "scalable/actions"]);
    }

    #[test]
    fn host_xdg_config_dir_ignores_flatpak_sandbox_override() {
        let home = Some(OsString::from("/home/alice"));
        let sandboxed = Some(OsString::from(
            "/home/alice/.var/app/io.github.gabors0.Instally/config",
        ));
        let custom = Some(OsString::from("/custom/config"));

        assert_eq!(
            resolve_host_xdg_config_dir(true, sandboxed, home.clone()),
            Some(PathBuf::from("/home/alice/.config"))
        );
        assert_eq!(
            resolve_host_xdg_config_dir(false, custom, home.clone()),
            Some(PathBuf::from("/custom/config"))
        );
        assert_eq!(
            resolve_host_xdg_config_dir(false, None, home),
            Some(PathBuf::from("/home/alice/.config"))
        );
    }
}
