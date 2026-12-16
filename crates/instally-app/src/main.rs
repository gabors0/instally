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
    AppState, WINDOW_HEIGHT_COMPACT, WINDOW_WIDTH, scene_customize, scene_dragging, scene_empty,
    scene_installed, scene_loaded, scene_loaded_dark,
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
            ("customize", scene_customize),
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

    #[test]
    fn version_label_drops_only_a_zero_patch() {
        use crate::titlebar::version_label;
        assert_eq!(version_label("1.0.0"), "v1.0");
        assert_eq!(version_label("1.0.1"), "v1.0.1");
        assert_eq!(version_label("1.10.0"), "v1.10");
    }
}
