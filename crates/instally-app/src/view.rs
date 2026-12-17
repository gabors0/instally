use instally_core::{ConflictPolicy, format_bytes, is_likely_appimage};
use rune::tok::motion;
use rune::{
    Color, Cursor, Cx, DecorationMode, Drag, El, FileDialogOptions, MotionBlur, Phase, ScrollSpec,
    Shadow, Spring, SpringPair, SurfaceFit, TextStyle, Transition, Tx, col, el, icon,
    row, text, text_input,
};

use crate::assets::{
    CLOSE_ICON, CURVED_ARROW_ICON, FALLBACK_APP_ICON, FOLDER_ACTIVE_ICON, FOLDER_DARK_ICON,
    FOLDER_ICON, FOLDER_SMALL_ICON, PLUS_RETICLE_ICON, WARNING_ICON,
};
use crate::fx::{FX_DROP_HALO, FX_FOLDER_GLOW, FX_FOLDER_PULSE, FX_STAGE_GRAIN, fx_slot};
use crate::state::{AppState, DragState, DropTarget, FOLDER_PRESETS, LoadedApp, Stage};
use crate::theme::{Palette, palette};
use crate::titlebar::unified_titlebar;
use crate::view_customize::{bottom_utility_bar, customize_drawer};
use crate::view_installed::installed_view;

const STAGE_INNER_W: f32 = 500.0;
const COL_W: f32 = 190.0;
const ARROW_COL_W: f32 = 120.0;
const SLOT_TOP_H: f32 = 96.0;
const ICON_SIZE: f32 = 88.0;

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

fn banners(s: &AppState, p: Palette) -> Option<El> {
    if let Some(err) = &s.error_banner {
        return Some(
            row()
                .key("error-banner")
                .role("alert")
                .w_full()
                .px(14.0)
                .py(7.0)
                .gap(8.0)
                .fill(p.error_bg)
                .border_sides([0.0, 0.0, 1.0, 0.0], p.error_border)
                .items_center()
                .child(icon(&WARNING_ICON, 13.0).color(p.error))
                .child(
                    text(err.clone())
                        .font(TextStyle::new(11.5, 500.0))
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
                        .size(20.0, 20.0)
                        .radius(4.0)
                        .center()
                        .hover(p.control_hover)
                        .on_press(|s: &mut AppState| s.error_banner = None)
                        .child(icon(&CLOSE_ICON, 11.0).color(p.error_text)),
                ),
        );
    }

    if let Some(note) = &s.status_notice {
        return Some(
            row()
                .key("status-banner")
                .role("status")
                .w_full()
                .px(14.0)
                .py(6.0)
                .gap(8.0)
                .fill(p.accent_tint)
                .border_sides([0.0, 0.0, 1.0, 0.0], p.accent_border)
                .items_center()
                .child(
                    text(note.clone())
                        .font(TextStyle::new(11.5, 500.0).mono())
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
                        .radius(4.0)
                        .center()
                        .hover(p.control_hover)
                        .on_press(|s: &mut AppState| s.status_notice = None)
                        .child(icon(&CLOSE_ICON, 11.0).color(p.accent_text)),
                ),
        );
    }

    None
}

fn empty_source_slot(s: &AppState, dark: bool, p: Palette) -> El {
    let highlight = s.os_drop_hover;
    let dark_f = if dark { 1.0 } else { 0.0 };

    let reticle = el()
        .key("empty-drop-reticle")
        .role("button")
        .label("Drop or choose an AppImage")
        .cursor(Cursor::Pointer)
        .size(ICON_SIZE, ICON_SIZE)
        .radius(10.0)
        .fill(if highlight {
            p.accent_tint
        } else {
            Color::TRANSPARENT
        })
        .border(
            1.5,
            if highlight { p.accent } else { p.border_strong },
        )
        .border_dash(5.0, 4.0)
        .hover(p.control_hover)
        .center()
        .motion(motion::SNAPPY)
        .on_press(|_: &mut AppState, tx: &mut Tx| open_appimage_picker(tx))
        .child(
            fx_slot(FX_DROP_HALO, [if highlight { 1.0 } else { 0.0 }, dark_f, 0.0, 0.0])
                .absolute(0.0, 0.0)
                .size(ICON_SIZE, ICON_SIZE)
                .radius(10.0)
                .effect_bleed(24.0),
        )
        .child(icon(&PLUS_RETICLE_ICON, 24.0).color(if highlight {
            p.accent
        } else {
            p.text_muted
        }));

    let browse_btn = el()
        .key("btn-browse-appimage")
        .role("button")
        .label("Browse for an AppImage file")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(8.0)
        .py(2.5)
        .radius(4.0)
        .fill(Color::TRANSPARENT)
        .border(1.0, p.border)
        .hover(p.control_hover)
        .press(p.control_press)
        .on_press(|_: &mut AppState, tx: &mut Tx| open_appimage_picker(tx))
        .child(
            text("Browse…")
                .font(TextStyle::new(11.0, 500.0).mono())
                .color(p.text_secondary),
        );

    col()
        .key("empty-drop-slot")
        .w(COL_W)
        .items_center()
        .gap(10.0)
        .child(el().size(ICON_SIZE, SLOT_TOP_H).center().child(reticle))
        .child(
            col()
                .items_center()
                .gap(5.0)
                .child(
                    text(if highlight {
                        "Release to load"
                    } else {
                        "Drop .AppImage"
                    })
                    .font(TextStyle::new(13.5, 600.0))
                    .color(if highlight { p.accent_text } else { p.text }),
                )
                .child(browse_btn),
        )
}

fn loaded_source_slot(s: &AppState, app: &LoadedApp, p: Palette) -> El {
    let dragging = s.drag.is_dragging();

    // Exact 88x88 origin well: invisible at rest (the draggable icon floats directly here),
    // turns into a stark dashed 1.5px ghost reticle while lifted mid-drag.
    let icon_well = el()
        .key("app-icon-well")
        .size(ICON_SIZE, ICON_SIZE)
        .radius(10.0)
        .fill(Color::TRANSPARENT)
        .border(
            if dragging { 1.5 } else { 0.0 },
            if dragging {
                p.border_strong
            } else {
                Color::TRANSPARENT
            },
        )
        .border_dash(5.0, 4.0)
        .on_layout(|s: &mut AppState, rect| s.icon_well_rect = Some(rect));

    let swap_link = el()
        .key("btn-change-app")
        .role("button")
        .label("Choose a different AppImage")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(3.0)
        .py(1.0)
        .radius(3.0)
        .hover(p.control_hover)
        .on_press(|_: &mut AppState, tx: &mut Tx| open_appimage_picker(tx))
        .child(
            text("swap")
                .font(TextStyle::new(10.5, 500.0).mono())
                .color(p.text_secondary),
        );

    let clear_link = el()
        .key("btn-clear-app")
        .role("button")
        .label("Remove selected AppImage")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(3.0)
        .py(1.0)
        .radius(3.0)
        .hover(p.control_hover)
        .on_press(|s: &mut AppState, tx: &mut Tx| s.clear_loaded(tx))
        .child(
            text("clear")
                .font(TextStyle::new(10.5, 500.0).mono())
                .color(p.text_secondary),
        );

    let meta_subline = row()
        .key("app-meta-subline")
        .items_center()
        .gap(4.0)
        .child(
            text(format_bytes(app.info.file_size))
                .font(TextStyle::new(10.5, 450.0).mono())
                .color(p.text_muted),
        )
        .child(
            text("·")
                .font(TextStyle::new(10.5, 450.0).mono())
                .color(p.text_muted),
        )
        .child(swap_link)
        .child(
            text("·")
                .font(TextStyle::new(10.5, 450.0).mono())
                .color(p.text_muted),
        )
        .child(clear_link);

    col()
        .key("loaded-source-slot")
        .w(COL_W)
        .items_center()
        .gap(10.0)
        .child(el().size(ICON_SIZE, SLOT_TOP_H).center().child(icon_well))
        .child(
            col()
                .items_center()
                .gap(3.0)
                .child(
                    text(app.display_name().to_string())
                        .key("loaded-app-name")
                        .font(TextStyle::new(14.5, 650.0))
                        .color(p.text)
                        .truncate()
                        .max_w(182.0),
                )
                .child(meta_subline),
        )
}

fn draggable_app_icon(s: &AppState, app: &LoadedApp, p: Palette) -> El {
    let dragging = s.drag.is_dragging();

    // Compute exact local position inside `stage-inner` so frame 0 (including headless scenes)
    // lands dead-center over the left slot's `app-icon-well`.
    let (base_x, base_y) = match (s.stage_rect, s.icon_well_rect) {
        (Some(sr), Some(wr)) => (wr[0] - sr[0], wr[1] - sr[1]),
        _ => (
            (COL_W - ICON_SIZE) * 0.5,
            (SLOT_TOP_H - ICON_SIZE) * 0.5,
        ),
    };

    let artwork = match &app.icon_pixels {
        Some(px) => el()
            .size(ICON_SIZE, ICON_SIZE)
            .radius(19.0)
            .continuous_corners()
            .pixels_fit(px, SurfaceFit::Fit)
            .box_shadow(Shadow {
                x: 0.0,
                y: if dragging { 12.0 } else { 3.0 },
                blur: if dragging { 22.0 } else { 9.0 },
                spread: 0.0,
                color: if dragging {
                    p.shadow_lift
                } else {
                    p.shadow_icon
                },
                inset: false,
            }),
        None => el()
            .size(ICON_SIZE, ICON_SIZE)
            .radius(16.0)
            .box_shadow(Shadow {
                x: 0.0,
                y: if dragging { 12.0 } else { 3.0 },
                blur: if dragging { 22.0 } else { 9.0 },
                spread: 0.0,
                color: if dragging {
                    p.shadow_lift
                } else {
                    p.shadow_icon
                },
                inset: false,
            })
            .child(icon(&FALLBACK_APP_ICON, ICON_SIZE)),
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
        .size(ICON_SIZE, ICON_SIZE)
        .center()
        .cursor(if dragging {
            Cursor::Grabbing
        } else {
            Cursor::Grab
        })
        .live_offset(offset_binding)
        .live_scale(s.drag_scale.smooth(motion::SNAPPY))
        .live_rotation(s.drag_rotation.smooth(motion::SNAPPY))
        .motion_blur(MotionBlur::auto().with_smooth_shutter(true).with_max_radius(10.0))
        .on_drag(|s: &mut AppState, d: &mut Drag, tx: &mut Tx| match d.phase {
            Phase::Down => {
                s.drag = DragState::Dragging { over: DropTarget::Stage };
                s.drag_offset.set([0.0, 0.0]);
                s.drag_scale.set(1.07);
                s.drag_rotation.set(0.0);
                s.last_drag_dx = 0.0;
            }
            Phase::Move => {
                s.drag_offset.set([d.dx, d.dy]);
                let tilt = ((d.dx - s.last_drag_dx) * 0.011).clamp(-0.085, 0.085);
                s.last_drag_dx = d.dx;
                s.drag_rotation.set(tilt);
                let next = DragState::Dragging {
                    over: s.drop_target_at(d.window_point()),
                };
                if next != s.drag {
                    s.drag = next;
                    // Rune applies drag moves instantly by default, which would skip the window
                    // glow and caption transitions.
                    tx.animated();
                } else {
                    tx.live_only();
                }
            }
            Phase::Up => {
                let target = s.drop_target_at(d.window_point());
                if d.cancelled() {
                    s.reset_drag();
                } else if target == DropTarget::OutsideWindow {
                    s.clear_loaded(tx);
                } else if target == DropTarget::Folder || s.drag.is_over_folder() {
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
    let clearing = s.drag.is_outside_window();
    let active = s.drag.is_dragging() && !clearing;
    let over_folder = s.drag.is_over_folder();
    let arrow_color = if active { p.arrow_active } else { p.arrow_idle };

    let mut arrow_col = col()
        .key("center-arrow-column")
        .w(ARROW_COL_W)
        .items_center()
        .gap(8.0)
        .child(
            el()
                .key("curved-arrow-wrap")
                .size(84.0, SLOT_TOP_H)
                .center()
                .scale(if over_folder {
                    1.09
                } else if active {
                    1.05
                } else {
                    1.0
                })
                .motion(motion::SNAPPY)
                .child(icon(&CURVED_ARROW_ICON, 72.0).color(arrow_color)),
        );

    if clearing {
        arrow_col = arrow_col.child(
            el()
                .key("release-to-clear-caption")
                .px(8.0)
                .py(3.5)
                .radius(4.0)
                .fill(p.danger_fill)
                .border_gradient(1.0, p.accent_rim_top, p.accent_rim_bottom)
                .transition(Transition::scale(0.92).combined(Transition::opacity()))
                .child(
                    text("Release to clear")
                        .font(TextStyle::new(11.0, 550.0))
                        .color(Color::WHITE),
                ),
        );
    } else if active {
        arrow_col = arrow_col.child(
            text("Drop to install")
                .key("arrow-drag-cue")
                .font(TextStyle::new(10.5, 550.0))
                .color(p.arrow_active)
                .transition(Transition::scale(0.92).combined(Transition::opacity())),
        );
    }

    arrow_col
}

fn destination_folder_slot(s: &AppState, dark: bool, p: Palette) -> El {
    let dragging = s.drag.is_dragging() && !s.drag.is_outside_window();
    let over_folder = s.drag.is_over_folder();
    let dark_f = if dark { 1.0 } else { 0.0 };
    let folder_art = if over_folder {
        &FOLDER_ACTIVE_ICON
    } else if dark {
        &FOLDER_DARK_ICON
    } else {
        &FOLDER_ICON
    };

    let folder_reticle = el()
        .key("folder-icon-wrap")
        .size(104.0, SLOT_TOP_H)
        .scale(if over_folder { 1.07 } else { 1.0 })
        .motion(motion::SNAPPY)
        .child(
            fx_slot(
                FX_FOLDER_GLOW,
                [
                    if dragging { 1.0 } else { 0.0 },
                    if over_folder { 1.0 } else { 0.0 },
                    dark_f,
                    0.0,
                ],
            )
            .absolute(0.0, 0.0)
            .size(104.0, SLOT_TOP_H)
            .radius(10.0)
            .effect_bleed(28.0),
        )
        .child(
            fx_slot(
                FX_FOLDER_PULSE,
                [if over_folder { 1.0 } else { 0.0 }, dark_f, 0.0, 0.0],
            )
            .absolute(0.0, 0.0)
            .size(104.0, SLOT_TOP_H)
            .radius(10.0)
            .effect_bleed(24.0),
        )
        .child(
            el()
                .size(104.0, SLOT_TOP_H)
                .radius(10.0)
                .fill(if over_folder {
                    p.accent_tint
                } else {
                    Color::TRANSPARENT
                })
                .border(
                    if over_folder { 1.5 } else { 0.0 },
                    if over_folder {
                        p.accent
                    } else {
                        Color::TRANSPARENT
                    },
                )
                .motion(motion::SNAPPY)
                .center()
                .child(icon(folder_art, 84.0)),
        );

    let caption = if over_folder {
        el()
            .key("folder-release-caption")
            .px(8.0)
            .py(3.5)
            .radius(4.0)
            .fill(p.accent)
            .border_gradient(1.0, p.accent_rim_top, p.accent_rim_bottom)
            .transition(Transition::scale(0.92).combined(Transition::opacity()))
            .child(
                text("Release to install")
                    .font(TextStyle::new(11.0, 550.0))
                    .color(Color::WHITE),
            )
    } else if s.editing_target_dir {
        let input = text_input(&s.target_dir_edit, TextStyle::new(11.0, 500.0).mono())
            .key("input-target-dir")
            .label("Destination folder path")
            .single_line()
            .placeholder("~/Applications", p.placeholder)
            .color(p.text)
            .w(182.0)
            .px(7.0)
            .py(4.0)
            .radius(5.0)
            .fill(p.input_bg)
            .border(1.0, p.accent_border)
            .on_edit(|s: &mut AppState| &mut s.target_dir_edit)
            .on_submit(|s: &mut AppState, _| s.commit_target_dir_edit());

        let mut presets = row().key("folder-presets").gap(5.0).items_center();
        for preset in FOLDER_PRESETS {
            let active = s.target_dir_display() == preset;
            presets = presets.child(
                el()
                    .key(format!("preset-{preset}"))
                    .role("button")
                    .label(format!("Use {preset} folder"))
                    .focusable(true)
                    .cursor(Cursor::Pointer)
                    .px(5.0)
                    .py(2.0)
                    .radius(4.0)
                    .fill(if active {
                        p.accent_tint
                    } else {
                        Color::TRANSPARENT
                    })
                    .border(
                        1.0,
                        if active { p.accent_border } else { p.border },
                    )
                    .hover(p.control_hover)
                    .on_press(move |s: &mut AppState| s.set_target_dir_raw(preset))
                    .child(
                        text(preset)
                            .font(TextStyle::new(9.5, 550.0).mono())
                            .color(if active {
                                p.accent_text
                            } else {
                                p.text_secondary
                            }),
                    ),
            );
        }

        let mut actions = row().gap(8.0).items_center().child(
            el()
                .key("btn-choose-folder")
                .role("button")
                .label("Choose destination folder")
                .focusable(true)
                .cursor(Cursor::Pointer)
                .px(4.0)
                .py(1.5)
                .radius(3.0)
                .hover(p.control_hover)
                .on_press(|s: &mut AppState, tx: &mut Tx| open_folder_picker(s, tx))
                .child(
                    text("Browse")
                        .font(TextStyle::new(10.0, 500.0).mono())
                        .color(p.text_secondary),
                ),
        );

        if s.is_custom_target_dir() {
            actions = actions.child(
                el()
                    .key("btn-set-default-dir")
                    .role("button")
                    .label("Set current folder as default")
                    .focusable(true)
                    .cursor(Cursor::Pointer)
                    .px(4.0)
                    .py(1.5)
                    .radius(3.0)
                    .hover(p.control_hover)
                    .on_press(|s: &mut AppState| s.save_target_as_default())
                    .child(
                        text("Set default")
                            .font(TextStyle::new(10.0, 550.0).mono())
                            .color(p.accent_text),
                    ),
            );
        }

        actions = actions.child(
            el()
                .key("btn-done-folder")
                .role("button")
                .label("Apply folder path")
                .focusable(true)
                .cursor(Cursor::Pointer)
                .px(7.0)
                .py(2.0)
                .radius(4.0)
                .fill(p.accent)
                .hover(p.accent_hover)
                .on_press(|s: &mut AppState| s.commit_target_dir_edit())
                .child(
                    text("Done")
                        .font(TextStyle::new(10.0, 600.0).mono())
                        .color(Color::WHITE),
                ),
        );

        col()
            .items_center()
            .gap(5.0)
            .child(input)
            .child(presets)
            .child(actions)
    } else {
        let path_btn = el()
            .key("btn-edit-target-path")
            .role("button")
            .label("Edit destination folder path")
            .focusable(true)
            .cursor(Cursor::Pointer)
            .px(5.0)
            .py(2.0)
            .radius(4.0)
            .hover(p.control_hover)
            .on_press(|s: &mut AppState| {
                s.target_dir_edit = rune::TextEdit::new(s.target_dir_display());
                s.editing_target_dir = true;
            })
            .child(
                text(s.target_dir_display())
                    .key("target-folder-path")
                    .font(TextStyle::new(12.5, 600.0).mono())
                    .color(p.text)
                    .truncate()
                    .max_w(156.0),
            );

        let picker_btn = el()
            .key("btn-choose-folder")
            .role("button")
            .label("Choose destination folder")
            .focusable(true)
            .cursor(Cursor::Pointer)
            .size(20.0, 20.0)
            .radius(4.0)
            .border(1.0, p.border)
            .fill(Color::TRANSPARENT)
            .hover(p.control_hover)
            .press(p.control_press)
            .center()
            .on_press(|s: &mut AppState, tx: &mut Tx| open_folder_picker(s, tx))
            .child(icon(&FOLDER_SMALL_ICON, 11.0).color(p.text_secondary));

        let mut stack = col().items_center().gap(4.0).child(
            row()
                .items_center()
                .gap(5.0)
                .child(path_btn)
                .child(picker_btn),
        );

        if s.is_custom_target_dir() {
            stack = stack.child(
                el()
                    .key("btn-set-default-dir")
                    .role("button")
                    .label("Set current folder as default")
                    .focusable(true)
                    .cursor(Cursor::Pointer)
                    .px(4.0)
                    .py(1.0)
                    .radius(3.0)
                    .hover(p.control_hover)
                    .on_press(|s: &mut AppState| s.save_target_as_default())
                    .child(
                        text("set default")
                            .font(TextStyle::new(10.0, 500.0).mono())
                            .color(p.accent_text),
                    ),
            );
        }

        if s.has_conflict {
            let overwrite = s.conflict_policy == ConflictPolicy::Overwrite;
            stack = stack.child(
                row()
                    .key("conflict-pill")
                    .role("button")
                    .label("Toggle overwrite or keep both for existing file")
                    .focusable(true)
                    .cursor(Cursor::Pointer)
                    .items_center()
                    .gap(4.0)
                    .px(6.0)
                    .py(2.0)
                    .radius(4.0)
                    .fill(p.warning_bg)
                    .border(1.0, p.warning_border)
                    .on_press(|s: &mut AppState| {
                        s.conflict_policy = match s.conflict_policy {
                            ConflictPolicy::Overwrite => ConflictPolicy::KeepBoth,
                            _ => ConflictPolicy::Overwrite,
                        };
                    })
                    .child(
                        text(if overwrite {
                            "Exists · Overwrite"
                        } else {
                            "Exists · Keep both"
                        })
                        .font(TextStyle::new(10.5, 550.0))
                        .color(p.warning_text),
                    ),
            );
        }

        stack
    };

    col()
        .key("drop-folder-slot")
        .w(COL_W)
        .items_center()
        .gap(10.0)
        .on_layout(|s: &mut AppState, rect| s.folder_rect = Some(rect))
        .child(folder_reticle)
        .child(caption)
}

fn dmg_stage(s: &AppState, dark: bool, p: Palette) -> El {
    let left_slot = match &s.stage {
        Stage::Loaded(app) => loaded_source_slot(s, app, p),
        _ => empty_source_slot(s, dark, p),
    };

    let columns = row()
        .key("stage-columns")
        .w(STAGE_INNER_W)
        .items_start()
        .justify_between()
        .child(left_slot)
        .child(center_arrow(s, p))
        .child(destination_folder_slot(s, dark, p));

    let mut stage_inner = el()
        .key("stage-inner")
        .w(STAGE_INNER_W)
        .on_layout(|s: &mut AppState, rect| s.stage_rect = Some(rect))
        .child(columns);

    // Mount draggable app icon last so it paints cleanly over the arrow and destination folder
    // while keeping continuous spring state mounted across drag transitions.
    if let Stage::Loaded(app) = &s.stage {
        stage_inner = stage_inner.child(draggable_app_icon(s, app, p));
    }

    let grain_amount = if dark { 0.014 } else { 0.009 };

    el()
        .key("dmg-stage")
        .w_full()
        .grow(1.0)
        .child(
            fx_slot(FX_STAGE_GRAIN, [grain_amount, 0.0, 0.0, 0.0])
                .absolute(0.0, 0.0)
                .w_full()
                .h_full(),
        )
        .child(
            el()
                .w_full()
                .h_full()
                .py(if s.customize_open { 16.0 } else { 24.0 })
                .center()
                .child(stage_inner),
        )
}

/// Corner radius Rune gives the floating Wayland window frame. The glow follows the same contour.
const WINDOW_CORNER_RADIUS: f32 = 10.0;

fn window_corner_radius(cx: &Cx<AppState>) -> f32 {
    let square = cx.is_maximized()
        || cx.is_full_screen()
        || cx.decoration_mode() == DecorationMode::Server
        || cx.tiled_edges().is_some_and(|edges| edges.any());
    if square { 0.0 } else { WINDOW_CORNER_RADIUS }
}

/// The glow sweeps in from just beyond the window edges, and leaves the same way but quicker.
const GLOW_OVERSCAN: f32 = 1.12;
const GLOW_SPRINGS: SpringPair = SpringPair::new(Spring::new(0.55, 0.0), Spring::new(0.35, 0.0));

/// Rim light and inward glow along all four window edges. Mount it last in the root so the title
/// bar and bottom bar cannot cover it.
fn window_glow(key: &'static str, color: Color, strength: f32, radius: f32) -> El {
    let inner_glow = |blur: f32, spread: f32, alpha: f32| Shadow {
        x: 0.0,
        y: 0.0,
        blur,
        spread,
        color: color.alpha(alpha * strength),
        inset: true,
    };
    el()
        .key(key)
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(radius)
        .border(1.5, color.alpha(0.9))
        .box_shadow(inner_glow(14.0, 1.0, 0.55))
        .box_shadow(inner_glow(52.0, 4.0, 0.42))
        .transition(Transition::scale(GLOW_OVERSCAN).springs(GLOW_SPRINGS))
        .inert()
        .a11y_hidden()
}

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let dark = s.theme_override.unwrap_or_else(|| cx.system_dark());
    let p = palette(dark);

    let mut root = col()
        .key("root")
        .w_full()
        .h_full()
        .fill(p.canvas)
        .on_layout(|s: &mut AppState, rect| s.window_rect = Some(rect))
        .accepts_drag(|_: &AppState, paths| {
            paths
                .iter()
                .any(|path| is_likely_appimage(path) || path.extension().is_none())
        })
        .on_drop_hover(|s: &mut AppState, over, tx: &mut Tx| {
            s.os_drop_hover = over;
            // The drag belongs to another app, so ask for motion rather than rely on Rune
            // counting it as this window's input.
            tx.animated();
        })
        .on_drop_files(|s: &mut AppState, files, tx: &mut Tx| {
            s.os_drop_hover = false;
            tx.animated();
            if let Some(path) = files
                .iter()
                .find(|p| is_likely_appimage(p))
                .or_else(|| files.first())
            {
                s.load_appimage_path(path.clone());
            }
        })
        .child(unified_titlebar(s, cx, p));

    if let Some(banner) = banners(s, p) {
        root = root.child(banner);
    }

    match &s.stage {
        Stage::Installed(installed) => {
            root = root.child(installed_view(s, installed, dark, p));
        }
        Stage::Empty => {
            root = root
                .child(dmg_stage(s, dark, p))
                .child(bottom_utility_bar(s, dark, p));
        }
        Stage::Loaded(app) => {
            if s.customize_open {
                let expanded_body = col()
                    .key("expanded-body")
                    .w_full()
                    .child(dmg_stage(s, dark, p))
                    .child(customize_drawer(s, app, p));

                let scroll = el()
                    .key("body-scroll")
                    .w_full()
                    .grow(1.0)
                    .shrink()
                    .min_h(0.0)
                    .scroll(ScrollSpec::default())
                    .child(expanded_body);

                root = root.child(scroll).child(bottom_utility_bar(s, dark, p));
            } else {
                root = root
                    .child(dmg_stage(s, dark, p))
                    .child(bottom_utility_bar(s, dark, p));
            }
        }
    }

    // Dark canvases swallow translucent color, so the glow runs a little stronger there.
    let strength = if dark { 1.0 } else { 0.8 };
    if s.drag.is_outside_window() {
        root = root.child(window_glow(
            "window-glow-clear",
            p.error,
            strength,
            window_corner_radius(cx),
        ));
    } else if s.os_drop_hover {
        root = root.child(window_glow(
            "window-glow-drop",
            p.accent,
            strength,
            window_corner_radius(cx),
        ));
    }

    root
}
