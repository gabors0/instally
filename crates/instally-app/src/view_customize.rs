use instally_core::{ConflictPolicy, DesktopEntryConflict};
use rune::tok::motion;
use rune::{
    Color, Cursor, El, TextEdit, TextStyle, Transition, Tx, col, el, icon, row, text, text_input,
};

use crate::assets::{CHEVRON_DOWN_ICON, CHEVRON_RIGHT_ICON};
use crate::fx::{FX_BUTTON_GLOW, FX_BUTTON_SHIMMER, fx_slot};
use crate::state::{AppState, LoadedApp, STANDARD_CATEGORIES, Stage};
use crate::theme::Palette;

pub fn switch_control(
    key: &'static str,
    label: &'static str,
    mono_label: bool,
    checked: bool,
    p: Palette,
    on_toggle: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let track_fill = if checked { p.accent } else { p.switch_off };
    let knob_x = if checked { 14.0 } else { 2.0 };
    let knob = el()
        .key(format!("{key}-knob"))
        .absolute(knob_x, 2.0)
        .size(10.0, 10.0)
        .radius(2.0)
        .fill(p.switch_knob)
        .motion(motion::SNAPPY);

    let track = el()
        .key(format!("{key}-track"))
        .size(26.0, 14.0)
        .radius(3.5)
        .fill(track_fill)
        .motion(motion::SNAPPY)
        .child(knob);

    let style = if mono_label {
        TextStyle::new(11.5, 550.0).mono()
    } else {
        TextStyle::new(11.5, 550.0)
    };

    row()
        .key(key)
        .role("switch")
        .label(label)
        .checked(checked)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .items_center()
        .gap(7.0)
        .py(2.0)
        .on_press(on_toggle)
        .child(track)
        .child(text(label).font(style).color(p.text))
}

/// Single-line edge-to-edge industrial bottom utility bar replacing both the old
/// floating control card and the separate footer row.
pub fn bottom_utility_bar(s: &AppState, dark: bool, p: Palette) -> El {
    let dark_f = if dark { 1.0 } else { 0.0 };
    let desktop_toggle = switch_control(
        "toggle-desktop-entry",
        ".desktop",
        true,
        s.create_desktop_entry,
        p,
        |s: &mut AppState, _| s.toggle_desktop_entry(),
    );

    let seg_btn = |key: &'static str, title: &'static str, active: bool, set_move: bool| {
        let mut btn = el()
            .key(key)
            .role("button")
            .label(format!("{title} AppImage"))
            .focusable(true)
            .cursor(Cursor::Pointer)
            .radius(3.5)
            .hover(if active {
                Color::TRANSPARENT
            } else {
                p.control_hover
            })
            .on_press(move |s: &mut AppState| s.move_file = set_move);

        if active {
            btn = btn.child(
                el()
                    .key(format!("{key}-pill"))
                    .matched("move-copy-pill")
                    .matched_in_place()
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .radius(3.5)
                    .fill(p.control_active)
                    .border(1.0, p.border)
                    .a11y_hidden(),
            );
        }

        btn.child(
            el().px(9.0).py(3.0).child(
                text(title)
                    .font(TextStyle::new(11.5, if active { 600.0 } else { 500.0 }))
                    .color(if active { p.text } else { p.text_secondary }),
            ),
        )
    };

    let move_copy_segment = row()
        .key("move-copy-toggle")
        .padding(2.0)
        .gap(2.0)
        .radius(5.0)
        .fill(p.control_bg)
        .border(1.0, p.border)
        .child(seg_btn("mode-move", "Move", s.move_file, true))
        .child(seg_btn("mode-copy", "Copy", !s.move_file, false));

    let has_loaded = matches!(s.stage, Stage::Loaded(_));
    let chevron = if s.customize_open {
        &CHEVRON_DOWN_ICON
    } else {
        &CHEVRON_RIGHT_ICON
    };

    let mut entry_btn = row()
        .key("toggle-customize")
        .role("button")
        .label("Customize desktop entry")
        .focusable(has_loaded)
        .items_center()
        .gap(4.0)
        .px(8.0)
        .py(4.0)
        .radius(5.0)
        .fill(if s.customize_open {
            p.accent_tint
        } else {
            Color::TRANSPARENT
        })
        .border(
            1.0,
            if s.customize_open {
                p.accent_border
            } else {
                p.border
            },
        )
        .child(
            text("Entry")
                .font(TextStyle::new(11.5, 550.0))
                .color(if !has_loaded {
                    p.text_muted
                } else if s.customize_open {
                    p.accent_text
                } else {
                    p.text_secondary
                }),
        )
        .child(icon(chevron, 11.0).color(if !has_loaded {
            p.text_muted
        } else if s.customize_open {
            p.accent
        } else {
            p.text_secondary
        }));

    if has_loaded {
        entry_btn = entry_btn
            .cursor(Cursor::Pointer)
            .hover(p.control_hover)
            .press(p.control_press)
            .on_press(|s: &mut AppState, tx: &mut Tx| s.toggle_customize(tx));
    } else {
        entry_btn = entry_btn.opacity(0.5);
    }

    let hovered_f = if has_loaded && s.primary_btn_hovered {
        1.0
    } else {
        0.0
    };

    let mut install_btn = el()
        .key("btn-install")
        .role("button")
        .label("Install AppImage")
        .focusable(has_loaded)
        .radius(6.0)
        .fill(if has_loaded { p.accent } else { p.control_bg });

    if has_loaded {
        install_btn = install_btn
            .border_gradient(1.0, p.accent_rim_top, p.accent_rim_bottom)
            .cursor(Cursor::Pointer)
            .hover(p.accent_hover)
            .press(p.accent_press)
            .press_scale(0.98)
            .on_hover_change(|s: &mut AppState, over, _| {
                s.primary_btn_hovered = over;
            })
            .on_press(|s: &mut AppState, tx: &mut Tx| s.run_install(tx))
            .child(
                fx_slot(FX_BUTTON_GLOW, [hovered_f, dark_f, 0.0, 0.0])
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .radius(6.0)
                    .effect_bleed(22.0),
            );
    } else {
        install_btn = install_btn.border(1.0, p.border);
    }

    install_btn = install_btn.child(
        row()
            .items_center()
            .gap(4.0)
            .px(14.0)
            .py(5.5)
            .child(
                text("Install →")
                    .font(TextStyle::new(12.0, 600.0))
                    .color(if has_loaded {
                        Color::WHITE
                    } else {
                        p.text_muted
                    }),
            ),
    );

    if has_loaded {
        install_btn = install_btn.child(
            fx_slot(FX_BUTTON_SHIMMER, [hovered_f, dark_f, 0.0, 0.0])
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(6.0),
        );
    }

    row()
        .key("bottom-utility-bar")
        .w_full()
        .px(14.0)
        .py(8.0)
        .fill(p.chrome)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.hairline)
        .items_center()
        .justify_between()
        .gap(10.0)
        .child(
            row()
                .items_center()
                .gap(10.0)
                // .desktop switch and its settings sit together, then the AppImage move/copy mode.
                .child(desktop_toggle_group(s, desktop_toggle, p))
                .child(entry_btn)
                .child(
                    el()
                        .key("bottom-bar-separator")
                        .w(1.0)
                        .h(18.0)
                        .fill(p.border)
                        .a11y_hidden(),
                )
                .child(move_copy_segment),
        )
        .child(install_btn)
}

/// The `.desktop` switch, followed by a warning pill when the entry file already exists.
/// Pressing the pill flips between overwriting that entry and installing alongside it.
fn desktop_toggle_group(s: &AppState, desktop_toggle: El, p: Palette) -> El {
    let group = row()
        .key("desktop-toggle-group")
        .items_center()
        .gap(6.0)
        .child(desktop_toggle);
    let Some(existing) = s.desktop_conflict_filename() else {
        return group;
    };

    let overwrite = s.desktop_conflict_policy == ConflictPolicy::Overwrite;
    let foreign = s.desktop_conflict == DesktopEntryConflict::Foreign;
    let owner = if foreign {
        "not created by Instally"
    } else {
        "installed by Instally for another AppImage"
    };
    let action = if overwrite {
        "will be overwritten"
    } else {
        "will be kept, installing alongside it"
    };
    let label =
        format!("{existing} already exists ({owner}) and {action}. Toggle overwrite or keep both");
    let title = if overwrite {
        "Exists · Overwrite"
    } else {
        "Exists · Keep both"
    };

    group.child(
        row()
            .key("desktop-conflict-pill")
            .role("button")
            .label(label)
            .focusable(true)
            .cursor(Cursor::Pointer)
            .items_center()
            .px(6.0)
            .py(2.0)
            .radius(4.0)
            .fill(p.warning_bg)
            .border(1.0, p.warning_border)
            .on_press(|s: &mut AppState| s.toggle_desktop_conflict_policy())
            .child(
                text(title)
                    .key("desktop-conflict-text")
                    .font(TextStyle::new(10.5, 550.0))
                    .color(p.warning_text),
            ),
    )
}

fn section_label(label_text: &'static str, p: Palette) -> El {
    text(label_text)
        .font(TextStyle::new(11.0, 550.0))
        .color(p.text_muted)
}

/// A single-line drawer text input; wrap it with [`labeled_field`].
fn form_input(
    key: &'static str,
    label_text: &'static str,
    placeholder_text: &'static str,
    mono: bool,
    edit: &TextEdit,
    p: Palette,
    lens: impl for<'a> Fn(&'a mut AppState) -> Option<&'a mut TextEdit> + 'static,
) -> El {
    let input_style = if mono {
        TextStyle::new(11.5, 450.0).mono()
    } else {
        TextStyle::new(12.0, 450.0)
    };

    text_input(edit, input_style)
        .key(key)
        .label(label_text)
        .single_line()
        .placeholder(placeholder_text, p.placeholder)
        .color(p.text)
        .w_full()
        .px(8.0)
        .py(5.0)
        .radius(5.0)
        .fill(p.input_bg)
        .border(1.0, p.border)
        .on_edit_opt(lens)
}

fn labeled_field(label_text: &'static str, p: Palette, field: El) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(4.0)
        .child(section_label(label_text, p))
        .child(field)
}

/// Full-width flat recessed drawer between the stage and the bottom utility bar.
pub fn customize_drawer(s: &AppState, app: &LoadedApp, p: Palette) -> El {
    let name_input = form_input(
        "input-entry-name",
        "Name",
        "Application name",
        false,
        &app.name_edit,
        p,
        |s| match &mut s.stage {
            Stage::Loaded(a) => Some(&mut a.name_edit),
            _ => None,
        },
    )
    // The entry Name decides the .desktop filename, so re-check for an existing one.
    .on_input_change(|s: &mut AppState, _: &mut Tx| s.refresh_conflict());
    let name_field = labeled_field("Name", p, name_input);

    let comment_input = form_input(
        "input-entry-comment",
        "Comment",
        "Short description",
        false,
        &app.comment_edit,
        p,
        |s| match &mut s.stage {
            Stage::Loaded(a) => Some(&mut a.comment_edit),
            _ => None,
        },
    );
    let comment_field = labeled_field("Comment", p, comment_input);

    let extra_args_input = form_input(
        "input-extra-args",
        "Extra args",
        "e.g. --ozone-platform=wayland",
        true,
        &app.extra_args_edit,
        p,
        |s| match &mut s.stage {
            Stage::Loaded(a) => Some(&mut a.extra_args_edit),
            _ => None,
        },
    );
    let extra_args_field = labeled_field("Extra args", p, extra_args_input);

    let terminal_toggle = col()
        .gap(4.0)
        .child(section_label("Terminal", p))
        .child(
            el()
                .px(9.0)
                .py(4.0)
                .radius(5.0)
                .fill(p.input_bg)
                .border(1.0, p.border)
                .child(switch_control(
                    "toggle-terminal",
                    "Terminal",
                    false,
                    app.desktop.terminal,
                    p,
                    |s: &mut AppState, _| {
                        if let Stage::Loaded(a) = &mut s.stage {
                            a.desktop.terminal = !a.desktop.terminal;
                        }
                    },
                )),
        );

    let mut chips = row().key("category-chips").w_full().flex_wrap().gap(5.0);
    for cat in STANDARD_CATEGORIES {
        let active = s.has_category(cat);
        let chip = el()
            .key(format!("cat-{cat}"))
            .role("button")
            .label(format!("Category {cat}"))
            .checked(active)
            .focusable(true)
            .cursor(Cursor::Pointer)
            .px(7.5)
            .py(3.0)
            .radius(4.0)
            .fill(if active { p.accent } else { p.input_bg })
            .border(1.0, if active { p.accent } else { p.border })
            .hover(if active {
                p.accent_hover
            } else {
                p.control_hover
            })
            .on_press(move |s: &mut AppState| s.toggle_category(cat))
            .child(
                text(cat)
                    .font(TextStyle::new(11.0, if active { 600.0 } else { 500.0 }))
                    .color(if active { Color::WHITE } else { p.text_secondary }),
            );
        chips = chips.child(chip);
    }

    let custom_cat_input = text_input(&app.custom_categories_edit, TextStyle::new(11.5, 450.0))
        .key("input-custom-categories")
        .label("Additional categories")
        .single_line()
        .placeholder("Additional categories (comma-separated)", p.placeholder)
        .color(p.text)
        .w_full()
        .px(8.0)
        .py(4.5)
        .radius(5.0)
        .fill(p.input_bg)
        .border(1.0, p.border)
        .on_edit_opt(|s: &mut AppState| match &mut s.stage {
            Stage::Loaded(a) => Some(&mut a.custom_categories_edit),
            _ => None,
        });

    let preview_path = s.desktop_preview_path();
    let preview_btn = el()
        .key("toggle-raw-desktop")
        .role("button")
        .label("Toggle raw desktop entry preview")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .px(8.0)
        .py(3.0)
        .radius(4.0)
        .fill(if s.show_raw_desktop {
            p.accent_tint
        } else {
            Color::TRANSPARENT
        })
        .border(
            1.0,
            if s.show_raw_desktop {
                p.accent_border
            } else {
                p.border
            },
        )
        .hover(p.control_hover)
        .on_press(|s: &mut AppState, tx: &mut Tx| {
            s.show_raw_desktop = !s.show_raw_desktop;
            s.sync_window_height(tx);
        })
        .child(
            text(if s.show_raw_desktop { "Hide" } else { "Preview" })
                .font(TextStyle::new(11.0, 550.0))
                .color(if s.show_raw_desktop {
                    p.accent_text
                } else {
                    p.text_secondary
                }),
        );

    let preview_bar = row()
        .key("desktop-preview-bar")
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .pt(8.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.hairline)
        .child(
            text(preview_path)
                .key("desktop-target-path")
                .font(TextStyle::new(10.5, 450.0).mono())
                .color(p.text_muted)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .child(preview_btn);

    let mut drawer = col()
        .key("customize-drawer")
        .w_full()
        .px(16.0)
        .py(12.0)
        .gap(10.0)
        .fill(p.drawer)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.hairline)
        .transition(Transition::opacity())
        .child(row().w_full().gap(10.0).child(name_field).child(comment_field))
        .child(
            col()
                .w_full()
                .gap(5.0)
                .child(section_label("Categories", p))
                .child(chips)
                .child(custom_cat_input),
        )
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_end()
                .child(extra_args_field)
                .child(terminal_toggle),
        )
        .child(preview_bar);

    if s.show_raw_desktop {
        let rendered = s.render_desktop_preview();
        drawer = drawer.child(
            el()
                .key("raw-desktop-preview")
                .w_full()
                .padding(9.0)
                .radius(5.0)
                .fill(p.code_bg)
                .border(1.0, p.border)
                .child(
                    text(rendered)
                        .font(TextStyle::new(10.5, 400.0).mono().lh(15.0))
                        .color(p.text_secondary)
                        .wrap(),
                ),
        );
    }

    drawer
}
