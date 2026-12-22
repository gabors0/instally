#![forbid(unsafe_code)]

mod assets;
mod fx;
mod state;
mod theme;
mod titlebar;
mod view;
mod view_customize;
mod view_installed;

use rune::{App, AppSpec, ColorScheme, Titlebar};

use crate::fx::InstallyFx;
use crate::state::{
    AppState, WINDOW_HEIGHT_COMPACT, WINDOW_WIDTH, scene_customize, scene_desktop_conflict,
    scene_drag_out, scene_dragging, scene_drop_hover, scene_empty, scene_installed, scene_loaded,
    scene_loaded_dark,
};
use crate::titlebar::TITLEBAR_HEIGHT;
use crate::view::view;

fn main() {
    let spec = AppSpec::<AppState> {
        min_size: Some((540.0, 340.0)),
        scenes: &[
            ("empty", scene_empty),
            ("loaded", scene_loaded),
            ("loaded-dark", scene_loaded_dark),
            ("dragging", scene_dragging),
            ("drag-out", scene_drag_out),
            ("drop-hover", scene_drop_hover),
            ("customize", scene_customize),
            ("desktop-conflict", scene_desktop_conflict),
            ("installed", scene_installed),
        ],
        ..AppSpec::new(
            "Instally",
            (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT),
            AppState::new,
            view,
        )
    };

    App::new(spec)
        .app_id("io.github.gabors0.Instally")
        .color_scheme(ColorScheme::System)
        .titlebar(Titlebar::new(TITLEBAR_HEIGHT).own_frame(true).controls(false))
        .compositor(InstallyFx::default())
        .on_focus(|s, focused, _| {
            s.window_focused = focused;
            if !focused {
                s.hovered_titlebar_btn = None;
                s.brand_hovered = false;
            }
        })
        .on_open_files(|s, files, _| {
            if let Some(first) = files.first() {
                s.load_appimage_path(first.clone());
            }
        })
        .run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn runtime_for_scene(scene: fn(&mut AppState), size: (f32, f32)) -> Runtime<AppState> {
        let mut s = AppState::new();
        scene(&mut s);
        let mut rt = Runtime::new(s, view, size, Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    #[test]
    fn loaded_scene_exposes_key_controls_and_a11y_labels() {
        let rt = runtime_for_scene(scene_loaded, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        let tree = rt.accessibility_tree();

        let has_id = |id: &str| tree.nodes.iter().any(|(_, n)| n.author_id() == Some(id));
        assert!(has_id("btn-install"), "Install button must exist");
        assert!(has_id("btn-choose-folder"), "Choose folder button must exist");
        assert!(has_id("toggle-desktop-entry"), "Desktop entry switch must exist");
        assert!(has_id("toggle-customize"), "Customize toggle must exist");
        assert!(has_id("draggable-app-icon"), "Draggable app icon must exist");
    }

    #[test]
    fn customize_scene_exposes_desktop_entry_inputs_and_categories() {
        let rt = runtime_for_scene(
            scene_customize,
            (WINDOW_WIDTH, crate::state::WINDOW_HEIGHT_EXPANDED),
        );
        let tree = rt.accessibility_tree();

        let has_id = |id: &str| tree.nodes.iter().any(|(_, n)| n.author_id() == Some(id));
        assert!(has_id("input-entry-name"), "Name input must exist");
        assert!(has_id("input-entry-comment"), "Comment input must exist");
        assert!(has_id("input-extra-args"), "Extra args input must exist");
        assert!(has_id("toggle-terminal"), "Run in terminal switch must exist");
        assert!(has_id("cat-Office"), "Category chip must exist");
        assert!(has_id("input-target-dir"), "Inline target folder input must exist");
    }

    #[test]
    fn category_chip_and_folder_preset_update_state() {
        let mut rt = runtime_for_scene(
            scene_customize,
            (WINDOW_WIDTH, crate::state::WINDOW_HEIGHT_EXPANDED),
        );
        assert!(!rt.state.has_category("Development"));
        let (x, y) = rt.find("cat-Development").expect("Development chip");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.has_category("Development"));

        let (px, py) = rt
            .find("preset-~/.local/bin")
            .expect("~/.local/bin preset chip");
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        rt.frame(2.0 / 60.0);
        assert_eq!(rt.state.target_dir_display(), "~/.local/bin");
    }

    #[test]
    fn dragging_outside_folder_springs_back_without_installing() {
        let mut rt = runtime_for_scene(scene_loaded, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        // Second frame lets on_layout populate folder_rect and stage_rect.
        rt.frame(1.0 / 60.0);
        let (x, y) = rt.find("draggable-app-icon").expect("draggable app icon");
        rt.pointer_down(x, y);
        rt.pointer_move(x + 40.0, y + 10.0);
        rt.frame(2.0 / 60.0);
        assert!(rt.state.drag.is_dragging());
        assert!(!rt.state.drag.is_over_folder());

        rt.pointer_up(x + 40.0, y + 10.0);
        rt.frame(3.0 / 60.0);
        assert!(!rt.state.drag.is_dragging());
        assert!(matches!(rt.state.stage, crate::state::Stage::Loaded(_)));
        assert_eq!(rt.state.drag_offset.get(), [0.0, 0.0]);
        assert_eq!(rt.state.drag_rotation.get(), 0.0);
    }

    /// Loads the sample app and drags its icon to `point` without releasing.
    fn drag_icon_to(point: (f32, f32)) -> Runtime<AppState> {
        let mut rt = runtime_for_scene(scene_loaded, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        rt.frame(1.0 / 60.0);
        let (x, y) = rt.find("draggable-app-icon").expect("draggable app icon");
        rt.pointer_down(x, y);
        rt.pointer_move(point.0, point.1);
        rt.frame(2.0 / 60.0);
        rt
    }

    #[test]
    fn releasing_icon_outside_any_window_edge_clears_loaded_app() {
        let (mid_x, mid_y) = (WINDOW_WIDTH * 0.5, WINDOW_HEIGHT_COMPACT * 0.5);
        for (x, y) in [
            (-20.0, mid_y),
            (WINDOW_WIDTH + 20.0, mid_y),
            (mid_x, -20.0),
            (mid_x, WINDOW_HEIGHT_COMPACT + 20.0),
        ] {
            let mut rt = drag_icon_to((x, y));
            assert!(rt.state.drag.is_outside_window(), "outside at {x},{y}");
            assert!(
                matches!(rt.state.stage, crate::state::Stage::Loaded(_)),
                "must not clear before release at {x},{y}"
            );

            rt.pointer_up(x, y);
            rt.frame(3.0 / 60.0);
            assert!(
                matches!(rt.state.stage, crate::state::Stage::Empty),
                "must clear on release at {x},{y}"
            );
            assert!(!rt.state.drag.is_dragging());
            assert_eq!(rt.state.drag_offset.get(), [0.0, 0.0]);
        }
    }

    #[test]
    fn dragging_icon_out_and_back_in_keeps_loaded_app() {
        let mut rt = drag_icon_to((-20.0, 180.0));
        assert!(rt.state.drag.is_outside_window());

        let back = (WINDOW_WIDTH * 0.5, WINDOW_HEIGHT_COMPACT * 0.5);
        rt.pointer_move(back.0, back.1);
        rt.frame(3.0 / 60.0);
        assert!(rt.state.drag.is_dragging());
        assert!(!rt.state.drag.is_outside_window());

        rt.pointer_up(back.0, back.1);
        rt.frame(4.0 / 60.0);
        assert!(matches!(rt.state.stage, crate::state::Stage::Loaded(_)));
    }

    #[test]
    fn cancelling_drag_outside_window_keeps_loaded_app() {
        let mut rt = drag_icon_to((-20.0, 180.0));
        assert!(rt.state.drag.is_outside_window());

        rt.cancel_pointer();
        rt.frame(3.0 / 60.0);
        assert!(!rt.state.drag.is_dragging());
        assert!(matches!(rt.state.stage, crate::state::Stage::Loaded(_)));
    }

    /// Asserts `key` is the last thing the root paints, spans the window, and ignores the pointer.
    fn assert_window_glow(rt: &Runtime<AppState>, key: &str) {
        let elements = rt.elements();
        let glow = elements
            .iter()
            .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
            .unwrap_or_else(|| panic!("{key} must be shown"));
        assert_eq!(glow.rect, [0.0, 0.0, WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT]);
        assert!(glow.inert, "{key} must not take pointer input");
        assert_eq!(
            elements.last().and_then(|e| e.key.as_deref()),
            Some(key),
            "{key} must paint above the title bar and bottom bar"
        );
    }

    fn shows(rt: &Runtime<AppState>, key: &str) -> bool {
        rt.elements()
            .iter()
            .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
    }

    #[test]
    fn dragging_icon_outside_window_shows_clear_glow_and_label() {
        let mut rt = drag_icon_to((-20.0, 180.0));
        opacity_over(&mut rt, "window-glow-clear", 90);
        assert_window_glow(&rt, "window-glow-clear");
        assert!(shows(&rt, "release-to-clear-caption"));
        assert!(!shows(&rt, "arrow-drag-cue"));

        rt.pointer_move(WINDOW_WIDTH * 0.5, WINDOW_HEIGHT_COMPACT * 0.5);
        rt.frame(4.0 / 60.0);
        assert!(!shows(&rt, "window-glow-clear"));
        assert!(!shows(&rt, "release-to-clear-caption"));
        assert!(shows(&rt, "arrow-drag-cue"));
    }

    #[test]
    fn file_drop_hover_glows_around_the_whole_window() {
        let mut rt = runtime_for_scene(scene_drop_hover, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        assert_window_glow(&rt, "window-glow-drop");

        rt.update(|s, _| s.os_drop_hover = false);
        rt.frame(1.0 / 60.0);
        assert!(!shows(&rt, "window-glow-drop"));
    }

    /// Steps `frames` frames at 60 fps and returns the opacity of `key` after each, exits included.
    fn opacity_over(rt: &mut Runtime<AppState>, key: &str, frames: usize) -> Vec<f32> {
        (0..frames)
            .map(|_| {
                rt.frame(1.0 / 60.0);
                rt.elements()
                    .iter()
                    .find(|e| e.key.as_deref() == Some(key))
                    .map_or(0.0, |e| e.opacity)
            })
            .collect()
    }

    /// Both glows start from events Rune applies instantly unless the handler asks for motion.
    fn assert_fades_in(opacity: &[f32]) {
        assert!(opacity[0] < 0.2, "must not pop in: {opacity:?}");
        assert!(opacity[5] < 0.9, "must take a visible while: {opacity:?}");
        assert!(*opacity.last().unwrap() > 0.95, "must settle lit: {opacity:?}");
    }

    fn assert_fades_out(opacity: &[f32]) {
        assert!(opacity[0] > 0.6, "must not cut out: {opacity:?}");
        assert!(*opacity.last().unwrap() < 0.05, "must go away: {opacity:?}");
    }

    #[test]
    fn clear_glow_fades_in_and_out_while_dragging() {
        let inside = (200.0, 150.0);
        let outside = (-20.0, 150.0);
        let mut rt = drag_icon_to(inside);
        opacity_over(&mut rt, "window-glow-clear", 30);

        rt.pointer_move(outside.0, outside.1);
        assert_fades_in(&opacity_over(&mut rt, "window-glow-clear", 30));

        rt.pointer_move(inside.0, inside.1);
        assert_fades_out(&opacity_over(&mut rt, "window-glow-clear", 40));

        rt.pointer_move(outside.0, outside.1);
        opacity_over(&mut rt, "window-glow-clear", 30);
        rt.pointer_up(outside.0, outside.1);
        assert_fades_out(&opacity_over(&mut rt, "window-glow-clear", 40));
    }

    #[test]
    fn drop_glow_fades_in_and_out_with_a_file_drag() {
        let mut rt = runtime_for_scene(scene_empty, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        opacity_over(&mut rt, "window-glow-drop", 30);

        rt.drag_files(vec!["/tmp/App.AppImage".into()], Some((200.0, 150.0)));
        assert_fades_in(&opacity_over(&mut rt, "window-glow-drop", 30));

        rt.drag_files_leave();
        assert_fades_out(&opacity_over(&mut rt, "window-glow-drop", 40));
    }

    #[test]
    fn move_copy_segmented_control_toggles_state() {
        let mut rt = runtime_for_scene(scene_loaded, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        assert!(rt.state.move_file);
        let (cx, cy) = rt.find("mode-copy").expect("Copy segment button");
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(1.0 / 60.0);
        assert!(!rt.state.move_file);
    }

    #[test]
    fn follows_system_theme_without_manual_toggle() {
        let rt_dark = {
            let mut s = AppState::new();
            scene_empty(&mut s);
            let mut rt = Runtime::new(s, view, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT), Env::new(true, 2.0));
            rt.frame(0.0);
            rt
        };
        let tree_dark = rt_dark.accessibility_tree();
        assert!(
            !tree_dark
                .nodes
                .iter()
                .any(|(_, n)| n.author_id() == Some("btn-toggle-theme")),
            "Manual theme toggle must not exist"
        );

        let rt_light = runtime_for_scene(scene_empty, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        assert!(rt_light.find("btn-toggle-theme").is_none());
    }

    #[test]
    fn installed_scene_has_launch_reveal_and_another_buttons() {
        let rt = runtime_for_scene(scene_installed, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        let tree = rt.accessibility_tree();
        let has_id = |id: &str| tree.nodes.iter().any(|(_, n)| n.author_id() == Some(id));
        assert!(has_id("btn-launch-app"));
        assert!(has_id("btn-show-folder"));
        assert!(has_id("btn-install-another"));
    }

    #[test]
    fn unified_titlebar_places_logo_and_buttons_on_opposite_sides() {
        use crate::titlebar::{ButtonLayout, ButtonsSide, WindowButton};

        let mut rt = runtime_for_scene(scene_loaded, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        rt.update(|s, _| {
            s.titlebar_layout_override = Some(ButtonLayout {
                side: ButtonsSide::Right,
                buttons: vec![
                    WindowButton::Minimize,
                    WindowButton::Maximize,
                    WindowButton::Close,
                ],
            });
        });
        rt.frame(1.0 / 60.0);

        let (brand_x, _) = rt.find("titlebar-brand").expect("titlebar brand");
        let (controls_x, _) = rt.find("titlebar-controls").expect("titlebar controls");
        assert!(
            brand_x < controls_x,
            "With right-side buttons, logo/title ({brand_x}) must sit left of controls ({controls_x})"
        );
        assert!(rt.find("btn-window-minimize").is_some());
        assert!(rt.find("btn-window-maximize").is_some());
        assert!(rt.find("btn-window-close").is_some());

        // Flip to left-side window buttons (macOS/Ubuntu style): brand moves to the right.
        rt.update(|s, tx| {
            s.titlebar_layout_override = Some(ButtonLayout {
                side: ButtonsSide::Left,
                buttons: vec![
                    WindowButton::Close,
                    WindowButton::Minimize,
                    WindowButton::Maximize,
                ],
            });
            tx.instant();
        });
        rt.frame(2.0 / 60.0);

        let (brand_x_left, _) = rt.find("titlebar-brand").expect("titlebar brand");
        let (controls_x_left, _) = rt.find("titlebar-controls").expect("titlebar controls");
        assert!(
            controls_x_left < brand_x_left,
            "With left-side buttons, controls ({controls_x_left}) must sit left of logo/title ({brand_x_left})"
        );
    }

    #[test]
    fn titlebar_maximize_button_tracks_maximized_state_and_hides_on_server_decorations() {
        use crate::titlebar::{ButtonLayout, ButtonsSide, WindowButton};

        let mut rt = runtime_for_scene(scene_loaded, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
        rt.update(|s, _| {
            s.titlebar_layout_override = Some(ButtonLayout {
                side: ButtonsSide::Right,
                buttons: vec![
                    WindowButton::Minimize,
                    WindowButton::Maximize,
                    WindowButton::Close,
                ],
            });
        });
        rt.frame(1.0 / 60.0);

        let max_label = |rt: &Runtime<AppState>| {
            rt.accessibility_tree()
                .nodes
                .iter()
                .find(|(_, n)| n.author_id() == Some("btn-window-maximize"))
                .and_then(|(_, n)| n.label().map(str::to_owned))
        };
        assert_eq!(max_label(&rt).as_deref(), Some("Maximize window"));

        rt.set_maximized(true);
        rt.frame(2.0 / 60.0);
        assert_eq!(max_label(&rt).as_deref(), Some("Restore window"));

        // When the OS draws server-side decorations (e.g. RUNE_LINUX_FRAME=0), hide duplicate controls.
        rt.set_window_manager_state(
            rune::WindowManagerState::default().with_decoration_mode(rune::DecorationMode::Server),
        );
        rt.frame(3.0 / 60.0);
        assert!(rt.find("titlebar-brand").is_some());
        assert!(rt.find("btn-window-close").is_none());
    }

    #[test]
    fn hovering_titlebar_brand_swaps_it_for_links_and_version() {
        use crate::titlebar::{ButtonLayout, ButtonsSide, WindowButton};

        for side in [ButtonsSide::Right, ButtonsSide::Left] {
            let mut rt = runtime_for_scene(scene_empty, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT));
            rt.update(|s, tx| {
                s.titlebar_layout_override = Some(ButtonLayout {
                    side,
                    buttons: vec![WindowButton::Close],
                });
                tx.instant();
            });
            rt.frame(1.0 / 60.0);
            assert!(rt.find("brand-title").is_some());
            assert!(rt.find("link-github").is_none());

            let (x, y) = rt.find("titlebar-brand").expect("titlebar brand");
            rt.pointer_move(x, y);
            rt.frame(2.0 / 60.0);
            assert!(rt.find("brand-title").is_none());
            assert!(rt.find("brand-version").is_some());

            // Reaching either link must not swap the title back underneath the pointer.
            for key in ["link-github", "link-kofi"] {
                let (lx, ly) = rt.find(key).expect(key);
                rt.pointer_move(lx, ly);
                rt.frame(3.0 / 60.0);
                assert!(rt.find(key).is_some(), "{key} must survive being hovered");
            }

            rt.pointer_move(WINDOW_WIDTH / 2.0, WINDOW_HEIGHT_COMPACT / 2.0);
            rt.frame(4.0 / 60.0);
            assert!(rt.find("brand-title").is_some());
            assert!(rt.find("link-github").is_none());
        }
    }

    /// Loaded sample app installing into `tmp`, with a user-made `obsidian.desktop` already
    /// in `tmp`'s XDG data home and a real AppImage file to install from.
    fn runtime_with_existing_launcher(tmp: &std::path::Path) -> Runtime<AppState> {
        let data_home = tmp.join("xdg-data");
        let apps = data_home.join("applications");
        std::fs::create_dir_all(&apps).unwrap();
        std::fs::write(
            apps.join("obsidian.desktop"),
            "[Desktop Entry]\nType=Application\nName=Obsidian\nExec=obsidian\n",
        )
        .unwrap();
        let src = tmp.join("Downloads").join("Obsidian-1.7.7.AppImage");
        std::fs::create_dir_all(src.parent().unwrap()).unwrap();
        std::fs::write(&src, b"appimage").unwrap();

        let mut s = AppState::new();
        scene_loaded(&mut s);
        s.data_home_override = Some(data_home);
        s.target_dir = tmp.join("Applications");
        if let crate::state::Stage::Loaded(app) = &mut s.stage {
            app.info.source_path = src;
        }
        s.refresh_conflict();
        let mut rt = Runtime::new(s, view, (WINDOW_WIDTH, WINDOW_HEIGHT_COMPACT), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn click(rt: &mut Runtime<AppState>, key: &str, t: f64) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key} must be shown"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(t);
    }

    fn pill_label(rt: &Runtime<AppState>) -> Option<String> {
        rt.accessibility_tree()
            .nodes
            .iter()
            .find(|(_, n)| n.author_id() == Some("desktop-conflict-pill"))
            .and_then(|(_, n)| n.label().map(str::to_owned))
    }

    #[test]
    fn desktop_conflict_pill_follows_toggle_policy_and_clear() {
        use instally_core::{ConflictPolicy, DesktopEntryConflict};

        let tmp = tempfile::tempdir().unwrap();
        let mut rt = runtime_with_existing_launcher(tmp.path());
        assert_eq!(rt.state.desktop_conflict, DesktopEntryConflict::Foreign);
        let label = pill_label(&rt).expect("pill must show for an existing launcher");
        assert!(label.contains("obsidian.desktop"), "{label}");
        assert!(label.contains("not created by Instally"), "{label}");
        // Keeping the existing launcher is the default.
        assert_eq!(rt.state.desktop_conflict_policy, ConflictPolicy::KeepBoth);
        assert!(label.contains("will be kept"), "{label}");
        assert!(rt.state.desktop_preview_path().ends_with("/obsidian-2.desktop"));

        click(&mut rt, "desktop-conflict-pill", 1.0 / 60.0);
        assert_eq!(rt.state.desktop_conflict_policy, ConflictPolicy::Overwrite);
        assert!(pill_label(&rt).unwrap().contains("will be overwritten"));
        assert!(rt.state.desktop_preview_path().ends_with("/obsidian.desktop"));

        click(&mut rt, "toggle-desktop-entry", 2.0 / 60.0);
        assert!(!rt.state.create_desktop_entry);
        assert!(rt.find("desktop-conflict-pill").is_none(), "no entry, no conflict");

        click(&mut rt, "toggle-desktop-entry", 3.0 / 60.0);
        assert!(rt.find("desktop-conflict-pill").is_some());

        rt.update(|s, tx| s.clear_loaded(tx));
        rt.frame(4.0 / 60.0);
        assert_eq!(rt.state.desktop_conflict, DesktopEntryConflict::None);
        assert!(rt.find("desktop-conflict-pill").is_none());
    }

    #[test]
    fn editing_entry_name_rechecks_desktop_conflict_live() {
        let tmp = tempfile::tempdir().unwrap();
        let mut rt = runtime_with_existing_launcher(tmp.path());
        rt.update(|s, tx| {
            s.toggle_customize(tx);
            if let crate::state::Stage::Loaded(app) = &mut s.stage {
                app.name_edit = rune::TextEdit::new("");
            }
        });
        rt.frame(1.0 / 60.0);
        // An empty Name falls back to the AppImage's own name, so the conflict remains.
        assert!(rt.find("desktop-conflict-pill").is_some());

        click(&mut rt, "input-entry-name", 2.0 / 60.0);
        rt.paste("Obsidian Notes");
        rt.frame(3.0 / 60.0);
        assert!(!rt.state.desktop_conflict.is_conflict());
        assert!(rt.find("desktop-conflict-pill").is_none());
        assert!(rt.state.desktop_preview_path().ends_with("/obsidian-notes.desktop"));
    }

    #[test]
    fn keep_both_install_leaves_existing_launcher_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let mut rt = runtime_with_existing_launcher(tmp.path());
        let apps = tmp.path().join("xdg-data").join("applications");
        let original = std::fs::read_to_string(apps.join("obsidian.desktop")).unwrap();

        // Keep both is the default, so installing straight away must not replace the launcher.
        click(&mut rt, "btn-install", 1.0 / 60.0);
        let crate::state::Stage::Installed(installed) = &rt.state.stage else {
            panic!("install must succeed: {:?}", rt.state.error_banner);
        };
        assert_eq!(
            installed.result.desktop_entry_path,
            Some(apps.join("obsidian-2.desktop"))
        );
        assert_eq!(std::fs::read_to_string(apps.join("obsidian.desktop")).unwrap(), original);
        assert!(!rt.state.desktop_conflict.is_conflict());
    }

    #[test]
    fn desktop_conflict_pill_names_instally_owned_entries() {
        let tmp = tempfile::tempdir().unwrap();
        let mut rt = runtime_with_existing_launcher(tmp.path());
        let apps = tmp.path().join("xdg-data").join("applications");
        let opts = instally_core::DesktopEntryOptions {
            name: "Obsidian".into(),
            ..Default::default()
        };
        let other = tmp.path().join("Old").join("Obsidian-1.0.AppImage");
        std::fs::write(
            apps.join("obsidian.desktop"),
            instally_core::render_desktop_entry(&opts, &other, None),
        )
        .unwrap();
        rt.update(|s, _| s.refresh_conflict());
        rt.frame(1.0 / 60.0);
        assert_eq!(
            rt.state.desktop_conflict,
            instally_core::DesktopEntryConflict::Instally
        );
        assert!(pill_label(&rt).unwrap().contains("installed by Instally for another AppImage"));
    }

    #[test]
    fn version_label_drops_only_a_zero_patch() {
        use crate::titlebar::version_label;
        assert_eq!(version_label("1.0.0"), "v1.0");
        assert_eq!(version_label("1.0.1"), "v1.0.1");
        assert_eq!(version_label("1.10.0"), "v1.10");
    }
}
