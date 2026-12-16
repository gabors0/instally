#![forbid(unsafe_code)]

mod assets;
mod fx;
mod state;
mod theme;
mod view;
mod view_customize;
mod view_installed;

use rune::{App, AppSpec, ColorScheme};

use crate::fx::InstallyFx;
use crate::state::{
    AppState, WINDOW_HEIGHT_COMPACT, WINDOW_WIDTH, scene_customize, scene_dragging, scene_empty,
    scene_installed, scene_loaded, scene_loaded_dark,
};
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
        .compositor(InstallyFx::default())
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
}
