use rune::tok::motion;
use rune::{
    Color, Cursor, El, TextEdit, TextStyle, Tx, col, el, icon, row, text, text_input,
};

use crate::assets::{CHEVRON_DOWN_ICON, CHEVRON_UP_ICON};
use crate::state::{AppState, LoadedApp, STANDARD_CATEGORIES, Stage};
use crate::theme::Palette;

pub fn switch_control(
    key: &'static str,
    label: &'static str,
    checked: bool,
    p: Palette,
    on_toggle: impl Fn(&mut AppState, &mut Tx) + 'static,
) -> El {
    let track_fill = if checked { p.accent } else { p.switch_off };
    let knob_x = if checked { 16.0 } else { 2.0 };
    let knob = el()
        .key(format!("{key}-knob"))
        .absolute(knob_x, 2.0)
        .size(16.0, 16.0)
        .radius(8.0)
        .fill(p.switch_knob)
        .shadow(1.0, 3.0, Color::BLACK.alpha(0.22))
        .motion(motion::SNAPPY);

    let track = el()
        .key(format!("{key}-track"))
        .size(34.0, 20.0)
        .radius(10.0)
        .fill(track_fill)
        .motion(motion::SNAPPY)
        .child(knob);

    row()
        .key(key)
        .role("switch")
        .label(label)
        .checked(checked)
        .focusable(true)
        .cursor(Cursor::Pointer)
        .items_center()
        .gap(8.0)
        .py(3.0)
        .on_press(on_toggle)
        .child(track)
        .child(text(label).font(TextStyle::new(12.5, 500.0)).color(p.text))
}

pub fn control_strip(s: &AppState, p: Palette) -> El {
    let desktop_toggle = switch_control(
        "toggle-desktop-entry",
        "Create .desktop entry",
        s.create_desktop_entry,
        p,
        |s: &mut AppState, _| {
            s.create_desktop_entry = !s.create_desktop_entry;
        },
    );

    let seg_btn = |key: &'static str, title: &'static str, active: bool, set_move: bool| {
        el()
            .key(key)
            .role("button")
            .label(format!("{title} AppImage"))
            .focusable(true)
            .cursor(Cursor::Pointer)
            .px(11.0)
            .py(4.0)
            .radius(7.0)
            .fill(if active {
                p.surface_elevated
            } else {
                Color::TRANSPARENT
            })
            .border(
                if active { 1.0 } else { 0.0 },
                if active { p.border } else { Color::TRANSPARENT },
            )
            .shadow(
                if active { 1.0 } else { 0.0 },
                if active { 3.0 } else { 0.0 },
                if active {
                    p.shadow_card
                } else {
                    Color::TRANSPARENT
                },
            )
            .hover(if active {
                Color::TRANSPARENT
            } else {
                p.control_hover
            })
            .on_press(move |s: &mut AppState| s.move_file = set_move)
            .child(
                text(title)
                    .font(TextStyle::new(12.0, if active { 600.0 } else { 500.0 }))
                    .color(if active { p.text } else { p.text_secondary }),
            )
    };

    let move_copy_segment = row()
        .key("move-copy-toggle")
        .padding(2.0)
        .gap(2.0)
        .radius(9.0)
        .fill(p.control_bg)
        .border(1.0, p.border_subtle)
        .child(seg_btn("mode-move", "Move", s.move_file, true))
        .child(seg_btn("mode-copy", "Copy", !s.move_file, false));

    let has_loaded = matches!(s.stage, Stage::Loaded(_));
    let chevron = if s.customize_open {
        &CHEVRON_UP_ICON
    } else {
        &CHEVRON_DOWN_ICON
    };

    let mut customize_btn = row()
        .key("toggle-customize")
        .role("button")
        .label("Customize desktop entry")
        .focusable(has_loaded)
        .items_center()
        .gap(5.0)
        .px(10.0)
        .py(5.0)
        .radius(8.0)
        .fill(if s.customize_open {
            p.accent_soft
        } else {
            p.control_bg
        })
        .border(
            1.0,
            if s.customize_open {
                p.accent_border
            } else {
                p.control_border
            },
        )
        .child(
            text("Customize entry")
                .font(TextStyle::new(12.0, 550.0))
                .color(if !has_loaded {
                    p.text_muted
                } else if s.customize_open {
                    p.accent_text
                } else {
                    p.text
                }),
        )
        .child(icon(chevron, 13.0).color(if !has_loaded {
            p.text_muted
        } else if s.customize_open {
            p.accent
        } else {
            p.text_secondary
        }));

    if has_loaded {
        customize_btn = customize_btn
            .cursor(Cursor::Pointer)
            .hover(p.control_hover)
            .press(p.control_press)
            .on_press(|s: &mut AppState, tx: &mut Tx| s.toggle_customize(tx));
    } else {
        customize_btn = customize_btn.opacity(0.6);
    }

    row()
        .key("control-strip")
        .w_full()
        .px(14.0)
        .py(9.0)
        .radius(12.0)
        .continuous_corners()
        .fill(p.surface)
        .border(1.0, p.border)
        .items_center()
        .justify_between()
        .gap(10.0)
        .child(desktop_toggle)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(move_copy_segment)
                .child(customize_btn),
        )
}

fn form_field(
    key: &'static str,
    label_text: &'static str,
    placeholder_text: &'static str,
    edit: &TextEdit,
    p: Palette,
    lens: impl for<'a> Fn(&'a mut AppState) -> Option<&'a mut TextEdit> + 'static,
) -> El {
    let field = text_input(edit, TextStyle::new(12.5, 450.0))
        .key(key)
        .label(label_text)
        .single_line()
        .placeholder(placeholder_text, p.input_placeholder)
        .color(p.text)
        .w_full()
        .px(9.0)
        .py(6.0)
        .radius(7.0)
        .fill(p.input_bg)
        .border(1.0, p.input_border)
        .on_edit_opt(lens);

    col()
        .grow(1.0)
        .min_w(0.0)
        .gap(4.0)
        .child(
            text(label_text)
                .font(TextStyle::new(11.0, 600.0))
                .color(p.text_secondary),
        )
        .child(field)
}

pub fn customize_drawer(s: &AppState, app: &LoadedApp, p: Palette) -> El {
    let name_field = form_field(
        "input-entry-name",
        "Name",
        "Application name",
        &app.name_edit,
        p,
        |s| match &mut s.stage {
            Stage::Loaded(a) => Some(&mut a.name_edit),
            _ => None,
        },
    );

    let comment_field = form_field(
        "input-entry-comment",
        "Comment",
        "Short description",
        &app.comment_edit,
        p,
        |s| match &mut s.stage {
            Stage::Loaded(a) => Some(&mut a.comment_edit),
            _ => None,
        },
    );

    let extra_args_field = form_field(
        "input-extra-args",
        "Extra args",
        "e.g. --ozone-platform=wayland",
        &app.extra_args_edit,
        p,
        |s| match &mut s.stage {
            Stage::Loaded(a) => Some(&mut a.extra_args_edit),
            _ => None,
        },
    );

    let terminal_toggle = col()
        .gap(4.0)
        .child(
            text("Execution")
                .font(TextStyle::new(11.0, 600.0))
                .color(p.text_secondary),
        )
        .child(
            el()
                .px(10.0)
                .py(4.0)
                .radius(7.0)
                .fill(p.card_muted)
                .border(1.0, p.border_subtle)
                .child(switch_control(
                    "toggle-terminal",
                    "Run in terminal",
                    app.desktop.terminal,
                    p,
                    |s: &mut AppState, _| {
                        if let Stage::Loaded(a) = &mut s.stage {
                            a.desktop.terminal = !a.desktop.terminal;
                        }
                    },
                )),
        );

    let mut chips = row().key("category-chips").w_full().flex_wrap().gap(6.0);
    for cat in STANDARD_CATEGORIES {
        let active = s.has_category(cat);
        let chip = el()
            .key(format!("cat-{cat}"))
            .role("button")
            .label(format!("Category {cat}"))
            .checked(active)
            .focusable(true)
            .cursor(Cursor::Pointer)
            .px(9.0)
            .py(4.0)
            .radius(999.0)
            .fill(if active { p.accent } else { p.control_bg })
            .border(1.0, if active { p.accent } else { p.control_border })
            .hover(if active {
                p.accent_hover
            } else {
                p.control_hover
            })
            .on_press(move |s: &mut AppState| s.toggle_category(cat))
            .child(
                text(cat)
                    .font(TextStyle::new(11.5, if active { 600.0 } else { 500.0 }))
                    .color(if active { Color::WHITE } else { p.text_secondary }),
            );
        chips = chips.child(chip);
    }

    let custom_cat_input = text_input(&app.custom_categories_edit, TextStyle::new(12.0, 450.0))
        .key("input-custom-categories")
        .label("Additional categories")
        .single_line()
        .placeholder("Custom categories (comma-separated)", p.input_placeholder)
        .color(p.text)
        .w_full()
        .px(9.0)
        .py(5.0)
        .radius(7.0)
        .fill(p.input_bg)
        .border(1.0, p.input_border)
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
        .px(9.0)
        .py(4.0)
        .radius(6.0)
        .fill(if s.show_raw_desktop {
            p.accent_soft
        } else {
            p.control_bg
        })
        .border(
            1.0,
            if s.show_raw_desktop {
                p.accent_border
            } else {
                p.control_border
            },
        )
        .hover(p.control_hover)
        .on_press(|s: &mut AppState, tx: &mut Tx| {
            s.show_raw_desktop = !s.show_raw_desktop;
            s.sync_window_height(tx);
        })
        .child(
            text(if s.show_raw_desktop {
                "Hide .desktop"
            } else {
                "Preview .desktop"
            })
            .font(TextStyle::new(11.5, 550.0))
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
        .pt(6.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.border_subtle)
        .child(
            row()
                .grow(1.0)
                .min_w(0.0)
                .items_center()
                .gap(6.0)
                .child(
                    text("Target:")
                        .font(TextStyle::new(11.0, 600.0))
                        .color(p.text_muted),
                )
                .child(
                    text(preview_path)
                        .key("desktop-target-path")
                        .font(TextStyle::new(11.0, 500.0).mono())
                        .color(p.text_secondary)
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0),
                ),
        )
        .child(preview_btn);

    let mut drawer = col()
        .key("customize-drawer")
        .w_full()
        .padding(14.0)
        .gap(10.0)
        .radius(12.0)
        .continuous_corners()
        .fill(p.surface)
        .border(1.0, p.border)
        .child(row().w_full().gap(10.0).child(name_field).child(comment_field))
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    text("Categories")
                        .font(TextStyle::new(11.0, 600.0))
                        .color(p.text_secondary),
                )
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
                .padding(10.0)
                .radius(8.0)
                .fill(p.code_bg)
                .border(1.0, p.code_border)
                .child(
                    text(rendered)
                        .font(TextStyle::new(11.0, 400.0).mono().lh(16.0))
                        .color(p.text_secondary)
                        .wrap(),
                ),
        );
    }

    drawer
}
