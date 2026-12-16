use instally_core::collapse_tilde;
use rune::{
    Color, Cursor, El, Shadow, SurfaceFit, TextStyle, Transition, Tx, col, el, icon, row, text,
};

use crate::assets::{
    CHECK_ICON, FALLBACK_APP_ICON, FOLDER_SMALL_ICON, LAUNCH_ICON, WARNING_ICON,
};
use crate::fx::{
    FX_BUTTON_GLOW, FX_BUTTON_SHIMMER, FX_INSTALLED_CHECK_GLOW, FX_INSTALLED_SPARKLES,
    FX_STAGE_GRAIN, fx_slot,
};
use crate::state::{AppState, InstalledView};
use crate::theme::Palette;

/// Stark industrial installed confirmation rendered directly on the open matte canvas.
pub fn installed_view(s: &AppState, installed: &InstalledView, dark: bool, p: Palette) -> El {
    let dark_f = if dark { 1.0 } else { 0.0 };
    let hovered_f = if s.primary_btn_hovered { 1.0 } else { 0.0 };
    let icon_inner = match &installed.icon_pixels {
        Some(px) => el()
            .size(76.0, 76.0)
            .radius(17.0)
            .continuous_corners()
            .pixels_fit(px, SurfaceFit::Fit)
            .box_shadow(Shadow {
                x: 0.0,
                y: 3.0,
                blur: 9.0,
                spread: 0.0,
                color: p.shadow_icon,
                inset: false,
            }),
        None => icon(&FALLBACK_APP_ICON, 76.0),
    };

    let status_dot_glow = fx_slot(FX_INSTALLED_CHECK_GLOW, [dark_f, 0.0, 0.0, 0.0])
        .absolute(56.0, 56.0)
        .size(22.0, 22.0)
        .radius(11.0)
        .effect_bleed(14.0);

    let status_dot = el()
        .absolute(56.0, 56.0)
        .size(22.0, 22.0)
        .radius(11.0)
        .fill(p.success)
        .border(2.5, p.canvas)
        .center()
        .child(icon(&CHECK_ICON, 12.0).color(Color::WHITE));

    let hero_icon = el()
        .key("installed-hero-icon")
        .size(80.0, 80.0)
        .center()
        .transition(Transition::scale(0.90).combined(Transition::opacity()))
        .child(icon_inner)
        .child(
            fx_slot(FX_INSTALLED_SPARKLES, [dark_f, 0.0, 0.0, 0.0])
                .absolute(0.0, 0.0)
                .size(80.0, 80.0)
                .radius(18.0)
                .effect_bleed(26.0),
        )
        .child(status_dot_glow)
        .child(status_dot);

    let appimage_path = collapse_tilde(&installed.result.installed_path);

    let kv_row = |label: &'static str, value: String, key: &'static str, top_divider: bool| {
        row()
            .key(key)
            .w_full()
            .items_center()
            .gap(12.0)
            .px(12.0)
            .py(7.0)
            .border_sides(
                if top_divider {
                    [1.0, 0.0, 0.0, 0.0]
                } else {
                    [0.0, 0.0, 0.0, 0.0]
                },
                p.hairline,
            )
            .child(
                text(label)
                    .font(TextStyle::new(11.0, 550.0))
                    .color(p.text_muted)
                    .w(46.0),
            )
            .child(
                text(value)
                    .font(TextStyle::new(11.0, 500.0).mono())
                    .color(p.text)
                    .truncate()
                    .grow(1.0)
                    .min_w(0.0),
            )
    };

    let mut readout = col()
        .key("installed-paths")
        .w(472.0)
        .radius(6.0)
        .fill(p.chrome)
        .border_gradient(1.0, p.surface_rim_top, p.surface_rim_bottom)
        .child(kv_row("Path", appimage_path, "installed-appimage-path", false));

    if let Some(desktop_path) = &installed.result.desktop_entry_path {
        readout = readout.child(kv_row(
            "Entry",
            collapse_tilde(desktop_path),
            "installed-desktop-path",
            true,
        ));
    }

    let mut warnings_box: Option<El> = None;
    if !installed.result.warnings.is_empty() {
        let mut warn_col = col().gap(3.0).grow(1.0).min_w(0.0);
        for w in &installed.result.warnings {
            warn_col = warn_col.child(
                text(w.clone())
                    .font(TextStyle::new(11.0, 450.0).mono())
                    .color(p.warning_text)
                    .wrap(),
            );
        }
        warnings_box = Some(
            row()
                .key("installed-warnings")
                .w(472.0)
                .px(10.0)
                .py(7.0)
                .gap(8.0)
                .radius(6.0)
                .fill(p.warning_bg)
                .border(1.0, p.warning_border)
                .items_start()
                .child(icon(&WARNING_ICON, 13.0).color(p.warning))
                .child(warn_col),
        );
    }

    let launch_btn = el()
        .key("btn-launch-app")
        .role("button")
        .label(format!("Launch {}", installed.app_name))
        .focusable(true)
        .cursor(Cursor::Pointer)
        .radius(6.0)
        .fill(p.accent)
        .border_gradient(1.0, p.accent_rim_top, p.accent_rim_bottom)
        .hover(p.accent_hover)
        .press(p.accent_press)
        .press_scale(0.98)
        .on_hover_change(|s: &mut AppState, over, _| {
            s.primary_btn_hovered = over;
        })
        .on_press(|s: &mut AppState| s.launch_installed())
        .child(
            fx_slot(FX_BUTTON_GLOW, [hovered_f, dark_f, 0.0, 0.0])
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(6.0)
                .effect_bleed(22.0),
        )
        .child(
            row()
                .items_center()
                .gap(6.0)
                .px(15.0)
                .py(7.0)
                .child(icon(&LAUNCH_ICON, 11.0).color(Color::WHITE))
                .child(
                    text("Launch")
                        .font(TextStyle::new(12.5, 600.0))
                        .color(Color::WHITE),
                ),
        )
        .child(
            fx_slot(FX_BUTTON_SHIMMER, [hovered_f, dark_f, 0.0, 0.0])
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(6.0),
        );

    let reveal_btn = row()
        .key("btn-show-folder")
        .role("button")
        .label("Reveal installed app in folder")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .items_center()
        .gap(6.0)
        .px(13.0)
        .py(7.0)
        .radius(6.0)
        .fill(p.control_active)
        .border(1.0, p.border)
        .hover(p.control_hover)
        .press(p.control_press)
        .press_scale(0.98)
        .on_press(|s: &mut AppState, tx: &mut Tx| s.reveal_installed(tx))
        .child(icon(&FOLDER_SMALL_ICON, 12.0).color(p.text_secondary))
        .child(
            text("Reveal")
                .font(TextStyle::new(12.5, 550.0))
                .color(p.text),
        );

    let another_btn = el()
        .key("btn-install-another")
        .role("button")
        .label("Install another AppImage")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(13.0)
        .py(7.0)
        .radius(6.0)
        .fill(Color::TRANSPARENT)
        .border(1.0, p.border)
        .hover(p.control_hover)
        .press(p.control_press)
        .press_scale(0.98)
        .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_loaded(tx))
        .child(
            text("Install Another")
                .font(TextStyle::new(12.5, 550.0))
                .color(p.text_secondary),
        );

    let mut stage = col()
        .key("installed-stage")
        .w_full()
        .grow(1.0)
        .px(24.0)
        .py(18.0)
        .gap(13.0)
        .center()
        .child(hero_icon)
        .child(
            col()
                .items_center()
                .gap(3.0)
                .child(
                    text(format!("Installed {}", installed.app_name))
                        .key("installed-heading")
                        .font(TextStyle::new(17.0, 650.0))
                        .color(p.text),
                )
                .child(
                    text(if installed.result.moved {
                        "moved & registered in desktop launcher"
                    } else {
                        "copied & registered in desktop launcher"
                    })
                    .font(TextStyle::new(11.0, 450.0).mono())
                    .color(p.text_muted),
                ),
        )
        .child(readout);

    if let Some(warn) = warnings_box {
        stage = stage.child(warn);
    }

    let content = stage.child(
        row()
            .pt(2.0)
            .gap(8.0)
            .items_center()
            .child(launch_btn)
            .child(reveal_btn)
            .child(another_btn),
    );

    let grain_amount = if dark { 0.014 } else { 0.009 };

    el()
        .w_full()
        .grow(1.0)
        .child(
            fx_slot(FX_STAGE_GRAIN, [grain_amount, 0.0, 0.0, 0.0])
                .absolute(0.0, 0.0)
                .w_full()
                .h_full(),
        )
        .child(content.w_full().h_full())
}
