use instally_core::{ConflictPolicy, format_bytes, is_likely_appimage};
use rune::tok::motion;
use rune::{
    Color, ColorScheme, Cursor, Cx, Drag, El, FileDialogOptions, Phase, ScrollSpec, Shadow,
    SurfaceFit, TextStyle, Tx, col, el, icon, row, text, text_input,
};

use crate::assets::{
    CLOSE_ICON, CURVED_ARROW_ICON, DROP_BOX_ICON, FALLBACK_APP_ICON, FOLDER_ACTIVE_ICON,
    FOLDER_ICON, LOGO_BADGE_ICON, MOON_ICON, SUN_ICON, WARNING_ICON,
};
use crate::state::{AppState, DragState, FOLDER_PRESETS, LoadedApp, Stage};
use crate::theme::{Palette, palette};
use crate::view_customize::{control_strip, customize_drawer};
use crate::view_installed::installed_view;

const STAGE_INNER_W: f32 = 564.0;
const CARD_W: f32 = 216.0;
const ARROW_COL_W: f32 = 132.0;
const ICON_SIZE: f32 = 76.0;
const WELL_SIZE: f32 = 88.0;

fn open_appimage_picker(tx: &mut Tx) {
    let opts = FileDialogOptions::new()
        .filter("AppImage files", &["AppImage", "appimage"])
        .confirm_label("Open");
    let opts = FileDialogOptions {
        title: "Choose an AppImage".into(),
        ..opts
    };
    tx.open_file(opts, |s: &mut AppState, result, _| match result {
        Ok(Some(path)) => s.load_appimage_path(path),
        Ok(None) => {}
        Err(err) => s.error_banner = Some(format!("File dialog error: {err}")),
    });
}

fn open_folder_picker(s: &AppState, tx: &mut Tx) {
    let opts = FileDialogOptions {
        title: "Choose install folder".into(),
        directory: Some(s.target_dir.clone()),
        confirm_label: Some("Choose".into()),
        ..Default::default()
    };
    tx.open_folder(opts, |s: &mut AppState, result, _| match result {
        Ok(Some(dir)) => {
            s.set_target_dir_raw(&dir.to_string_lossy());
            s.editing_target_dir = false;
            s.status_notice = None;
        }
        Ok(None) => {}
        Err(err) => s.error_banner = Some(format!("Folder picker error: {err}")),
    });
}

fn header_bar(s: &AppState, p: Palette) -> El {
    let theme_icon = if s.dark { &SUN_ICON } else { &MOON_ICON };
    let theme_label = if s.dark {
        "Switch to light mode"
    } else {
        "Switch to dark mode"
    };

    let theme_btn = row()
        .key("btn-toggle-theme")
        .role("button")
        .label(theme_label)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .items_center()
        .gap(5.0)
        .px(10.0)
        .py(5.0)
        .radius(999.0)
        .fill(p.surface)
        .border(1.0, p.border)
        .hover(p.control_hover)
        .press(p.control_press)
        .on_press(|s: &mut AppState, tx: &mut Tx| {
            s.dark = !s.dark;
            tx.set_color_scheme(if s.dark {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            });
        })
        .child(icon(theme_icon, 13.0).color(p.accent))
        .child(
            text(if s.dark { "Light" } else { "Dark" })
                .font(TextStyle::new(11.5, 550.0))
                .color(p.text_secondary),
        );

    row()
        .key("header-bar")
        .w_full()
        .items_center()
        .justify_between()
        .child(
            row()
                .items_center()
                .gap(9.0)
                .child(icon(&LOGO_BADGE_ICON, 28.0))
                .child(
                    col()
                        .gap(1.0)
                        .child(
                            text("Instally")
                                .font(TextStyle::new(15.0, 680.0))
                                .color(p.text),
                        )
                        .child(
                            text("AppImage Installer")
                                .font(TextStyle::new(10.5, 500.0))
                                .color(p.text_muted),
                        ),
                ),
        )
        .child(theme_btn)
}

fn banners(s: &AppState, p: Palette) -> Option<El> {
    if let Some(err) = &s.error_banner {
        return Some(
            row()
                .key("error-banner")
                .role("alert")
                .w_full()
                .px(12.0)
                .py(8.0)
                .gap(8.0)
                .radius(10.0)
                .fill(p.error_soft)
                .border(1.0, p.error_border)
                .items_center()
                .child(icon(&WARNING_ICON, 15.0).color(p.error))
                .child(
                    text(err.clone())
                        .font(TextStyle::new(12.0, 500.0))
                        .color(p.error_text)
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    el()
                        .key("btn-dismiss-error")
                        .role("button")
                        .label("Dismiss error")
                        .focusable(true)
                        .cursor(Cursor::Pointer)
                        .size(22.0, 22.0)
                        .radius(6.0)
                        .center()
                        .hover(p.control_hover)
                        .on_press(|s: &mut AppState| s.error_banner = None)
                        .child(icon(&CLOSE_ICON, 12.0).color(p.error_text)),
                ),
        );
    }

    if let Some(note) = &s.status_notice {
        return Some(
            row()
                .key("status-banner")
                .role("status")
                .w_full()
                .px(12.0)
                .py(7.0)
                .gap(8.0)
                .radius(10.0)
                .fill(p.accent_soft)
                .border(1.0, p.accent_border)
                .items_center()
                .child(
                    text(note.clone())
                        .font(TextStyle::new(12.0, 550.0))
                        .color(p.accent_text)
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    el()
                        .key("btn-dismiss-notice")
                        .role("button")
                        .label("Dismiss notice")
                        .focusable(true)
                        .cursor(Cursor::Pointer)
                        .size(20.0, 20.0)
                        .radius(6.0)
                        .center()
                        .hover(p.control_hover)
                        .on_press(|s: &mut AppState| s.status_notice = None)
                        .child(icon(&CLOSE_ICON, 11.0).color(p.accent_text)),
                ),
        );
    }

    None
}

fn empty_source_card(s: &AppState, p: Palette) -> El {
    let highlight = s.os_drop_hover;
    let browse_btn = el()
        .key("btn-browse-appimage")
        .role("button")
        .label("Browse for an AppImage file")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(14.0)
        .py(6.0)
        .radius(8.0)
        .continuous_corners()
        .fill(p.accent)
        .hover(p.accent_hover)
        .press(p.accent_press)
        .press_scale(0.97)
        .on_press(|_: &mut AppState, tx: &mut Tx| open_appimage_picker(tx))
        .child(
            text("Browse…")
                .font(TextStyle::new(12.0, 600.0))
                .color(Color::WHITE),
        );

    col()
        .key("empty-drop-card")
        .w(CARD_W)
        .h(206.0)
        .padding(16.0)
        .gap(10.0)
        .radius(16.0)
        .continuous_corners()
        .fill(if highlight {
            p.accent_soft
        } else {
            p.card_muted
        })
        .border(if highlight { 2.0 } else { 1.5 }, if highlight {
            p.accent
        } else {
            p.accent_border
        })
        .border_dash(6.0, 5.0)
        .center()
        .motion(motion::SNAPPY)
        .child(
            el()
                .size(54.0, 54.0)
                .radius(14.0)
                .continuous_corners()
                .fill(if highlight {
                    p.accent.alpha(0.18)
                } else {
                    p.surface
                })
                .border(1.0, p.border_subtle)
                .center()
                .child(icon(&DROP_BOX_ICON, 28.0).color(p.accent)),
        )
        .child(
            col()
                .items_center()
                .gap(2.0)
                .child(
                    text(if highlight {
                        "Drop to load AppImage"
                    } else {
                        "Drop an AppImage here"
                    })
                    .font(TextStyle::new(13.0, 600.0))
                    .color(if highlight { p.accent_text } else { p.text }),
                )
                .child(
                    text(".AppImage file")
                        .font(TextStyle::new(11.0, 450.0))
                        .color(p.text_muted),
                ),
        )
        .child(browse_btn)
}

fn loaded_source_card(s: &AppState, app: &LoadedApp, p: Palette) -> El {
    let dragging = s.drag.is_dragging();

    // Well placeholder: empty while resting (floating draggable icon sits right on top),
    // shows a crisp dashed outline silhouette while the icon is lifted mid-drag!
    let icon_well = el()
        .key("app-icon-well")
        .size(WELL_SIZE, WELL_SIZE)
        .radius(20.0)
        .continuous_corners()
        .fill(if dragging {
            p.accent_soft.alpha(0.6)
        } else {
            Color::TRANSPARENT
        })
        .border(
            if dragging { 1.5 } else { 0.0 },
            if dragging {
                p.accent_border
            } else {
                Color::TRANSPARENT
            },
        )
        .border_dash(5.0, 4.0)
        .on_layout(|s: &mut AppState, rect| s.icon_well_rect = Some(rect));

    let size_pill = el()
        .key("app-size-pill")
        .px(8.0)
        .py(2.5)
        .radius(999.0)
        .fill(p.pill_bg)
        .child(
            text(format_bytes(app.info.file_size))
                .font(TextStyle::new(10.5, 600.0))
                .color(p.pill_text),
        );

    let change_btn = el()
        .key("btn-change-app")
        .role("button")
        .label("Choose a different AppImage")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(8.0)
        .py(3.0)
        .radius(6.0)
        .fill(p.control_bg)
        .border(1.0, p.control_border)
        .hover(p.control_hover)
        .press(p.control_press)
        .on_press(|_: &mut AppState, tx: &mut Tx| open_appimage_picker(tx))
        .child(
            text("Change")
                .font(TextStyle::new(11.0, 550.0))
                .color(p.text_secondary),
        );

    let clear_btn = el()
        .key("btn-clear-app")
        .role("button")
        .label("Remove selected AppImage")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .size(22.0, 22.0)
        .radius(6.0)
        .center()
        .fill(p.control_bg)
        .border(1.0, p.control_border)
        .hover(p.control_hover)
        .press(p.control_press)
        .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_loaded(tx))
        .child(icon(&CLOSE_ICON, 11.0).color(p.text_secondary));

    col()
        .key("loaded-source-card")
        .w(CARD_W)
        .h(206.0)
        .px(14.0)
        .py(14.0)
        .gap(8.0)
        .radius(16.0)
        .continuous_corners()
        .fill(p.card)
        .border(1.0, p.border)
        .shadow(2.0, 10.0, p.shadow_card)
        .items_center()
        .justify_center()
        .child(icon_well)
        .child(
            text(app.display_name().to_string())
                .key("loaded-app-name")
                .font(TextStyle::new(15.0, 650.0))
                .color(p.text)
                .truncate()
                .max_w(188.0),
        )
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(size_pill)
                .child(change_btn)
                .child(clear_btn),
        )
}

fn draggable_app_icon(s: &AppState, app: &LoadedApp, p: Palette) -> El {
    let dragging = s.drag.is_dragging();
    let over_folder = s.drag.is_over_folder();

    // Compute exact local position inside `stage-inner` so frame 0 (including headless scenes)
    // lands dead-center inside the Left card's `app-icon-well`.
    let (base_x, base_y) = match (s.stage_rect, s.icon_well_rect) {
        (Some(sr), Some(wr)) => (wr[0] - sr[0], wr[1] - sr[1]),
        // Deterministic fallback matching CARD_W=216, WELL_SIZE=88, h=206 centered layout.
        _ => ((CARD_W - WELL_SIZE) * 0.5, 25.0),
    };

    let artwork = match &app.icon_pixels {
        Some(px) => el()
            .size(ICON_SIZE, ICON_SIZE)
            .radius(18.0)
            .continuous_corners()
            .pixels_fit(px, SurfaceFit::Fit)
            .box_shadow(Shadow {
                x: 0.0,
                y: if dragging { 12.0 } else { 3.0 },
                blur: if dragging { 24.0 } else { 10.0 },
                spread: 0.0,
                color: if dragging {
                    p.shadow_lift
                } else {
                    p.shadow_card
                },
                inset: false,
            })
            .border(
                if dragging { 1.5 } else { 0.0 },
                if over_folder {
                    p.accent.alpha(0.55)
                } else if dragging {
                    p.accent_border
                } else {
                    Color::TRANSPARENT
                },
            ),
        None => icon(&FALLBACK_APP_ICON, ICON_SIZE),
    };

    let offset_binding = if dragging {
        s.drag_offset.smooth(motion::INSTANT)
    } else {
        s.drag_offset.smooth(motion::SNAPPY)
    };

    let mut tile = el()
        .key("draggable-app-icon")
        .role("button")
        .label(format!(
            "Drag {} onto destination folder to install",
            app.display_name()
        ))
        .absolute(base_x, base_y)
        .size(WELL_SIZE, WELL_SIZE)
        .radius(20.0)
        .continuous_corners()
        .center()
        .cursor(if dragging {
            Cursor::Grabbing
        } else {
            Cursor::Grab
        })
        .live_offset(offset_binding)
        .live_scale(s.drag_scale.smooth(motion::SNAPPY))
        .on_drag(|s: &mut AppState, d: &mut Drag, tx: &mut Tx| match d.phase {
            Phase::Down => {
                s.drag = DragState::Dragging { over_folder: false };
                s.drag_offset.set([0.0, 0.0]);
                s.drag_scale.set(1.06);
            }
            Phase::Move => {
                s.drag_offset.set([d.dx, d.dy]);
                let over = s.point_hits_folder(d.window_point());
                let prev_over = s.drag.is_over_folder();
                if over != prev_over {
                    s.drag = DragState::Dragging { over_folder: over };
                } else {
                    tx.live_only();
                }
            }
            Phase::Up => {
                let drop_on_folder =
                    !d.cancelled() && (s.drag.is_over_folder() || s.point_hits_folder(d.window_point()));
                if drop_on_folder {
                    s.run_install(tx);
                } else {
                    s.reset_drag();
                }
            }
        })
        .child(artwork);

    if !dragging {
        tile = tile.hover_scale(1.03);
    }

    tile
}

fn center_arrow(s: &AppState, p: Palette) -> El {
    let active = s.drag.is_dragging();
    let over_folder = s.drag.is_over_folder();
    let arrow_color = if active { p.arrow_active } else { p.arrow_idle };

    col()
        .key("center-arrow-column")
        .w(ARROW_COL_W)
        .h(206.0)
        .center()
        .gap(6.0)
        .child(
            el()
                .key("curved-arrow-wrap")
                .size(96.0, 68.0)
                .center()
                .scale(if over_folder {
                    1.10
                } else if active {
                    1.05
                } else {
                    1.0
                })
                .motion(motion::SNAPPY)
                .child(icon(&CURVED_ARROW_ICON, 88.0).color(arrow_color)),
        )
        .child(
            el()
                .h(16.0)
                .center()
                .child(
                    text(if over_folder {
                        "Drop to install"
                    } else if active {
                        "Keep dragging →"
                    } else {
                        ""
                    })
                    .font(TextStyle::new(11.0, 600.0))
                    .color(p.accent),
                ),
        )
}

fn destination_folder_card(s: &AppState, p: Palette) -> El {
    let over_folder = s.drag.is_over_folder();
    let folder_art = if over_folder {
        &FOLDER_ACTIVE_ICON
    } else {
        &FOLDER_ICON
    };

    let (folder_wrap_sz, folder_icon_sz) = if s.editing_target_dir && !over_folder {
        (58.0, 54.0)
    } else {
        (84.0, 78.0)
    };

    let folder_icon = el()
        .key("folder-icon-wrap")
        .size(folder_wrap_sz, folder_wrap_sz)
        .center()
        .scale(if over_folder { 1.07 } else { 1.0 })
        .motion(motion::SNAPPY)
        .child(icon(folder_art, folder_icon_sz));

    let target_caption = if over_folder {
        el()
            .key("folder-release-caption")
            .px(10.0)
            .py(4.0)
            .radius(999.0)
            .fill(p.accent)
            .child(
                text("Release to install")
                    .font(TextStyle::new(12.0, 650.0))
                    .color(Color::WHITE),
            )
    } else if s.editing_target_dir {
        let input = text_input(&s.target_dir_edit, TextStyle::new(11.5, 500.0).mono())
            .key("input-target-dir")
            .label("Destination folder path")
            .single_line()
            .placeholder("~/Applications", p.input_placeholder)
            .color(p.text)
            .w(184.0)
            .px(8.0)
            .py(4.5)
            .radius(7.0)
            .fill(p.input_bg)
            .border(1.0, p.accent_border)
            .on_edit(|s: &mut AppState| &mut s.target_dir_edit)
            .on_submit(|s: &mut AppState, _| s.commit_target_dir_edit());

        let mut presets = row().key("folder-presets").gap(4.0).items_center();
        for preset in FOLDER_PRESETS {
            let active = s.target_dir_display() == preset;
            presets = presets.child(
                el()
                    .key(format!("preset-{preset}"))
                    .role("button")
                    .label(format!("Use {preset} folder"))
                    .focusable(true)
                    .cursor(Cursor::Pointer)
                    .px(7.0)
                    .py(2.5)
                    .radius(999.0)
                    .fill(if active { p.accent_soft } else { p.control_bg })
                    .border(
                        1.0,
                        if active {
                            p.accent_border
                        } else {
                            p.control_border
                        },
                    )
                    .hover(p.control_hover)
                    .on_press(move |s: &mut AppState| s.set_target_dir_raw(preset))
                    .child(
                        text(preset)
                            .font(TextStyle::new(10.0, 550.0).mono())
                            .color(if active {
                                p.accent_text
                            } else {
                                p.text_secondary
                            }),
                    ),
            );
        }

        let done_btn = el()
            .key("btn-done-folder")
            .role("button")
            .label("Apply folder path")
            .focusable(true)
            .cursor(Cursor::Pointer)
            .px(8.0)
            .py(2.5)
            .radius(6.0)
            .fill(p.accent)
            .hover(p.accent_hover)
            .on_press(|s: &mut AppState| s.commit_target_dir_edit())
            .child(
                text("Done")
                    .font(TextStyle::new(10.5, 600.0))
                    .color(Color::WHITE),
            );

        col()
            .items_center()
            .gap(5.0)
            .child(input)
            .child(presets)
            .child(
                row()
                    .gap(5.0)
                    .items_center()
                    .child(
                        el()
                            .key("btn-choose-folder-inline")
                            .role("button")
                            .label("Choose destination folder")
                            .focusable(true)
                            .cursor(Cursor::Pointer)
                            .px(8.0)
                            .py(2.5)
                            .radius(6.0)
                            .fill(p.control_bg)
                            .border(1.0, p.control_border)
                            .hover(p.control_hover)
                            .on_press(|s: &mut AppState, tx: &mut Tx| open_folder_picker(s, tx))
                            .child(
                                text("Choose…")
                                    .font(TextStyle::new(10.5, 550.0))
                                    .color(p.text_secondary),
                            ),
                    )
                    .child(done_btn),
            )
    } else {
        let path_badge = el()
            .key("btn-edit-target-path")
            .role("button")
            .label("Edit destination folder path")
            .focusable(true)
            .cursor(Cursor::Pointer)
            .px(9.0)
            .py(4.0)
            .radius(8.0)
            .fill(p.card_muted)
            .border(1.0, p.border_subtle)
            .hover(p.control_hover)
            .on_press(|s: &mut AppState| {
                s.target_dir_edit = rune::TextEdit::new(s.target_dir_display());
                s.editing_target_dir = true;
            })
            .child(
                text(s.target_dir_display())
                    .key("target-folder-path")
                    .font(TextStyle::new(12.0, 600.0).mono())
                    .color(p.text)
                    .truncate()
                    .max_w(176.0),
            );

        let choose_btn = el()
            .key("btn-choose-folder")
            .role("button")
            .label("Choose destination folder")
            .focusable(true)
            .cursor(Cursor::Pointer)
            .px(9.0)
            .py(3.5)
            .radius(7.0)
            .fill(p.control_bg)
            .border(1.0, p.control_border)
            .hover(p.control_hover)
            .press(p.control_press)
            .on_press(|s: &mut AppState, tx: &mut Tx| open_folder_picker(s, tx))
            .child(
                text("Choose…")
                    .font(TextStyle::new(11.0, 550.0))
                    .color(p.text_secondary),
            );

        let mut actions = row().items_center().gap(6.0).child(choose_btn);
        if s.is_custom_target_dir() {
            actions = actions.child(
                el()
                    .key("btn-set-default-dir")
                    .role("button")
                    .label("Set current folder as default")
                    .focusable(true)
                    .cursor(Cursor::Pointer)
                    .px(8.0)
                    .py(3.5)
                    .radius(7.0)
                    .fill(p.accent_soft)
                    .border(1.0, p.accent_border)
                    .hover(p.control_hover)
                    .on_press(|s: &mut AppState| s.save_target_as_default())
                    .child(
                        text("Set default")
                            .font(TextStyle::new(11.0, 600.0))
                            .color(p.accent_text),
                    ),
            );
        }

        col()
            .items_center()
            .gap(6.0)
            .child(path_badge)
            .child(actions)
    };

    let mut card = col()
        .key("drop-folder-card")
        .w(CARD_W)
        .min_h(206.0)
        .px(12.0)
        .py(12.0)
        .gap(6.0)
        .radius(16.0)
        .continuous_corners()
        .fill(if over_folder { p.accent_soft } else { p.card })
        .border(
            if over_folder { 2.0 } else { 1.0 },
            if over_folder { p.accent } else { p.border },
        )
        .scale(if over_folder { 1.04 } else { 1.0 })
        .motion(motion::SNAPPY)
        .box_shadow(Shadow {
            x: 0.0,
            y: if over_folder { 4.0 } else { 2.0 },
            blur: if over_folder { 20.0 } else { 10.0 },
            spread: if over_folder { 2.0 } else { 0.0 },
            color: if over_folder {
                p.shadow_glow
            } else {
                p.shadow_card
            },
            inset: false,
        })
        .items_center()
        .justify_center()
        .on_layout(|s: &mut AppState, rect| s.folder_rect = Some(rect))
        .child(folder_icon)
        .child(target_caption);

    if s.has_conflict && !over_folder {
        let overwrite = s.conflict_policy == ConflictPolicy::Overwrite;
        let conflict_pill = row()
            .key("conflict-pill")
            .role("button")
            .label("Toggle overwrite or keep both for existing file")
            .focusable(true)
            .cursor(Cursor::Pointer)
            .items_center()
            .gap(5.0)
            .px(8.0)
            .py(3.0)
            .radius(999.0)
            .fill(p.warning_soft)
            .border(1.0, p.warning_border)
            .on_press(|s: &mut AppState| {
                s.conflict_policy = match s.conflict_policy {
                    ConflictPolicy::Overwrite => ConflictPolicy::KeepBoth,
                    _ => ConflictPolicy::Overwrite,
                };
            })
            .child(icon(&WARNING_ICON, 11.0).color(p.warning))
            .child(
                text(if overwrite {
                    "Exists · Overwrite"
                } else {
                    "Exists · Keep both"
                })
                .font(TextStyle::new(10.5, 600.0))
                .color(p.warning_text),
            );
        card = card.child(conflict_pill);
    }

    card
}

fn dmg_stage(s: &AppState, p: Palette) -> El {
    let left_card = match &s.stage {
        Stage::Loaded(app) => loaded_source_card(s, app, p),
        _ => empty_source_card(s, p),
    };

    let columns = row()
        .key("stage-columns")
        .w(STAGE_INNER_W)
        .items_center()
        .justify_between()
        .child(left_card)
        .child(center_arrow(s, p))
        .child(destination_folder_card(s, p));

    let mut stage_inner = el()
        .key("stage-inner")
        .w(STAGE_INNER_W)
        .on_layout(|s: &mut AppState, rect| s.stage_rect = Some(rect))
        .child(columns);

    // Mount the draggable app icon at the end of `stage-inner` so it always paints cleanly
    // above both the curved arrow and the destination folder while staying mounted for springs.
    if let Stage::Loaded(app) = &s.stage {
        stage_inner = stage_inner.child(draggable_app_icon(s, app, p));
    }

    el()
        .key("dmg-stage-card")
        .w_full()
        .px(18.0)
        .py(18.0)
        .radius(18.0)
        .continuous_corners()
        .gradient(p.stage_top, p.stage_bottom)
        .border(1.0, p.border)
        .shadow(3.0, 14.0, p.shadow_card)
        .center()
        .child(stage_inner)
}

fn footer_bar(s: &AppState, p: Palette) -> El {
    let loaded = matches!(s.stage, Stage::Loaded(_));
    let cue = if s.drag.is_over_folder() {
        "Release mouse button to install"
    } else if loaded {
        "Drag the app onto the folder to install"
    } else {
        "Drop an .AppImage file anywhere in this window"
    };

    let mut install_btn = row()
        .key("btn-install")
        .role("button")
        .label("Install AppImage")
        .focusable(loaded)
        .items_center()
        .gap(5.0)
        .px(16.0)
        .py(8.0)
        .radius(10.0)
        .continuous_corners()
        .fill(if loaded { p.accent } else { p.control_bg })
        .border(
            1.0,
            if loaded {
                p.accent
            } else {
                p.control_border
            },
        )
        .child(
            text("Install →")
                .font(TextStyle::new(13.0, 600.0))
                .color(if loaded { Color::WHITE } else { p.text_muted }),
        );

    if loaded {
        install_btn = install_btn
            .cursor(Cursor::Pointer)
            .hover(p.accent_hover)
            .press(p.accent_press)
            .press_scale(0.97)
            .shadow(2.0, 8.0, p.shadow_glow)
            .on_press(|s: &mut AppState, tx: &mut Tx| s.run_install(tx));
    }

    row()
        .key("footer-bar")
        .w_full()
        .items_center()
        .justify_between()
        .pt(2.0)
        .child(
            text(cue)
                .key("footer-cue")
                .font(TextStyle::new(12.0, 480.0))
                .color(if s.drag.is_over_folder() {
                    p.accent
                } else {
                    p.text_muted
                }),
        )
        .child(install_btn)
}

pub fn view(s: &AppState, _cx: &mut Cx<AppState>) -> El {
    let p = palette(s.dark);

    let mut body = col().key("main-body").w_full().gap(12.0);
    if let Some(banner) = banners(s, p) {
        body = body.child(banner);
    }

    match &s.stage {
        Stage::Installed(installed) => {
            body = body.child(installed_view(installed, p));
        }
        Stage::Empty => {
            body = body.child(dmg_stage(s, p)).child(control_strip(s, p));
        }
        Stage::Loaded(app) => {
            body = body.child(dmg_stage(s, p)).child(control_strip(s, p));
            if s.customize_open {
                body = body.child(customize_drawer(s, app, p));
            }
        }
    }

    let scroll_body = el()
        .key("body-scroll")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(body);

    let mut root = col()
        .key("root")
        .w_full()
        .h_full()
        .px(20.0)
        .py(14.0)
        .gap(12.0)
        .fill(p.bg)
        .border(
            if s.os_drop_hover { 2.5 } else { 0.0 },
            if s.os_drop_hover {
                p.accent
            } else {
                Color::TRANSPARENT
            },
        )
        .motion(motion::SNAPPY)
        .accepts_drag(|_: &AppState, paths| {
            paths
                .iter()
                .any(|path| is_likely_appimage(path) || path.extension().is_none())
        })
        .on_drop_hover(|s: &mut AppState, over, _| {
            s.os_drop_hover = over;
        })
        .on_drop_files(|s: &mut AppState, files, _| {
            s.os_drop_hover = false;
            if let Some(path) = files
                .iter()
                .find(|p| is_likely_appimage(p))
                .or_else(|| files.first())
            {
                s.load_appimage_path(path.clone());
            }
        })
        .child(header_bar(s, p))
        .child(scroll_body);

    if !matches!(s.stage, Stage::Installed(_)) {
        root = root.child(footer_bar(s, p));
    }

    root
}
