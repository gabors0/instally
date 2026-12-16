use instally_core::collapse_tilde;
use rune::{Color, Cursor, El, SurfaceFit, TextStyle, Tx, col, el, icon, row, text};

use crate::assets::{
    CHECK_ICON, FALLBACK_APP_ICON, FOLDER_SMALL_ICON, LAUNCH_ICON, WARNING_ICON,
};
use crate::state::{AppState, InstalledView};
use crate::theme::Palette;

pub fn installed_view(installed: &InstalledView, p: Palette) -> El {
    let icon_inner = match &installed.icon_pixels {
        Some(px) => el()
            .size(72.0, 72.0)
            .radius(16.0)
            .continuous_corners()
            .pixels_fit(px, SurfaceFit::Fit),
        None => icon(&FALLBACK_APP_ICON, 72.0),
    };

    let badge = el()
        .absolute(52.0, 52.0)
        .size(28.0, 28.0)
        .radius(14.0)
        .fill(p.success)
        .border(2.5, p.surface)
        .center()
        .shadow(2.0, 6.0, p.shadow_card)
        .child(icon(&CHECK_ICON, 15.0).color(Color::WHITE));

    let hero_icon = el()
        .key("installed-hero-icon")
        .size(80.0, 80.0)
        .center()
        .child(icon_inner)
        .child(badge);

    let appimage_path = collapse_tilde(&installed.result.installed_path);
    let verb = if installed.result.moved {
        "Moved to"
    } else {
        "Copied to"
    };

    let path_row = |label: &'static str, value: String, key: &'static str| {
        row()
            .key(key)
            .w_full()
            .items_center()
            .gap(10.0)
            .px(12.0)
            .py(7.0)
            .radius(8.0)
            .fill(p.card_muted)
            .border(1.0, p.border_subtle)
            .child(
                text(label)
                    .font(TextStyle::new(11.5, 600.0))
                    .color(p.text_muted)
                    .w(96.0),
            )
            .child(
                text(value)
                    .font(TextStyle::new(11.5, 500.0).mono())
                    .color(p.text)
                    .truncate()
                    .grow(1.0)
                    .min_w(0.0),
            )
    };

    let mut details = col()
        .key("installed-paths")
        .w(492.0)
        .gap(6.0)
        .child(path_row(verb, appimage_path, "installed-appimage-path"));

    if let Some(desktop_path) = &installed.result.desktop_entry_path {
        details = details.child(path_row(
            "Desktop entry",
            collapse_tilde(desktop_path),
            "installed-desktop-path",
        ));
    }

    let mut warnings_box: Option<El> = None;
    if !installed.result.warnings.is_empty() {
        let mut warn_col = col().gap(3.0).grow(1.0).min_w(0.0);
        for w in &installed.result.warnings {
            warn_col = warn_col.child(
                text(w.clone())
                    .font(TextStyle::new(11.5, 450.0))
                    .color(p.warning_text)
                    .wrap(),
            );
        }
        warnings_box = Some(
            row()
                .key("installed-warnings")
                .w(492.0)
                .px(12.0)
                .py(8.0)
                .gap(8.0)
                .radius(9.0)
                .fill(p.warning_soft)
                .border(1.0, p.warning_border)
                .items_start()
                .child(icon(&WARNING_ICON, 15.0).color(p.warning))
                .child(warn_col),
        );
    }

    let launch_btn = row()
        .key("btn-launch-app")
        .role("button")
        .label(format!("Launch {}", installed.app_name))
        .focusable(true)
        .cursor(Cursor::Pointer)
        .items_center()
        .gap(7.0)
        .px(18.0)
        .py(9.0)
        .radius(10.0)
        .continuous_corners()
        .fill(p.accent)
        .hover(p.accent_hover)
        .press(p.accent_press)
        .press_scale(0.97)
        .shadow(2.0, 8.0, p.shadow_glow)
        .on_press(|s: &mut AppState| s.launch_installed())
        .child(icon(&LAUNCH_ICON, 13.0).color(Color::WHITE))
        .child(
            text("Launch App")
                .font(TextStyle::new(13.0, 600.0))
                .color(Color::WHITE),
        );

    let show_folder_btn = row()
        .key("btn-show-folder")
        .role("button")
        .label("Show installed app in folder")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .items_center()
        .gap(6.0)
        .px(14.0)
        .py(9.0)
        .radius(10.0)
        .continuous_corners()
        .fill(p.surface_elevated)
        .border(1.0, p.control_border)
        .hover(p.control_hover)
        .press(p.control_press)
        .press_scale(0.97)
        .on_press(|s: &mut AppState, tx: &mut Tx| s.reveal_installed(tx))
        .child(icon(&FOLDER_SMALL_ICON, 14.0).color(p.text_secondary))
        .child(
            text("Show in Folder")
                .font(TextStyle::new(13.0, 550.0))
                .color(p.text),
        );

    let another_btn = el()
        .key("btn-install-another")
        .role("button")
        .label("Install another AppImage")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(14.0)
        .py(9.0)
        .radius(10.0)
        .continuous_corners()
        .fill(p.control_bg)
        .border(1.0, p.control_border)
        .hover(p.control_hover)
        .press(p.control_press)
        .press_scale(0.97)
        .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_loaded(tx))
        .child(
            text("Install Another")
                .font(TextStyle::new(13.0, 550.0))
                .color(p.text_secondary),
        );

    let mut card = col()
        .key("installed-card")
        .w_full()
        .grow(1.0)
        .px(24.0)
        .py(26.0)
        .gap(14.0)
        .radius(16.0)
        .continuous_corners()
        .gradient(p.stage_top, p.stage_bottom)
        .border(1.0, p.border)
        .shadow(3.0, 14.0, p.shadow_card)
        .center()
        .child(hero_icon)
        .child(
            col()
                .items_center()
                .gap(4.0)
                .child(
                    text(format!("Installed {}", installed.app_name))
                        .key("installed-heading")
                        .font(TextStyle::new(19.0, 650.0))
                        .color(p.text),
                )
                .child(
                    text("Ready to launch from your desktop application menu")
                        .font(TextStyle::new(12.5, 450.0))
                        .color(p.text_secondary),
                ),
        )
        .child(details);

    if let Some(warn) = warnings_box {
        card = card.child(warn);
    }

    card.child(
        row()
            .pt(4.0)
            .gap(10.0)
            .items_center()
            .child(launch_btn)
            .child(show_folder_btn)
            .child(another_btn),
    )
}
