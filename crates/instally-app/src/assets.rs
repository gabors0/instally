use instally_core::{ExtractedIcon, IconFormat};
use rune::{Icon, ImageLimits, Pixels, SvgRasterOptions, raster_rgba_contain, svg_rgba_with_options};

/// Instally brand logo badge: `#6f55a5` plate with crisp white symmetric circular-top arc arrow.
pub static LOGO_BADGE_ICON: Icon = Icon::svg(
    "instally-logo",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <rect x="6" y="6" width="116" height="116" rx="22" fill="#6f55a5"/>
  <g fill="none" stroke="#ffffff" stroke-width="8.4" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 28.5 74.5 A 50.0 50.0 0 0 1 95.5 74.5"/>
    <path d="M 92.2 53.6 L 95.5 74.5 L 74.6 77.2"/>
  </g>
</svg>"##,
);

/// Center DMG stage curved arrow: clean symmetric circular-top arc in `currentColor`.
pub static CURVED_ARROW_ICON: Icon = Icon::svg(
    "instally-stage-arrow",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 72">
  <g fill="none" stroke="currentColor" stroke-width="4.4" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 22.0 49.0 A 58.0 58.0 0 0 1 100.0 49.0"/>
    <path d="M 95.5 31.5 L 100.0 49.0 L 82.0 51.8"/>
  </g>
</svg>"#,
);

/// Industrial matte steel-graphite Applications folder (light mode).
pub static FOLDER_ICON: Icon = Icon::svg(
    "instally-folder-industrial-light",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <path d="M 14 34 C 14 29 18 25 23 25 L 49 25 C 52.5 25 55.6 26.8 57.6 29.6 L 62 36 L 105 36 C 110 36 114 40 114 45 L 114 98 C 114 103 110 107 105 107 L 23 107 C 18 107 14 103 14 98 Z" fill="#4f525c"/>
  <rect x="14" y="42" width="100" height="65" rx="7" fill="#6d717d"/>
  <rect x="15" y="43" width="98" height="2" rx="1" fill="#8b909d" opacity="0.75"/>
  <rect x="14.75" y="42.75" width="98.5" height="63.5" rx="6.5" fill="none" stroke="#3c3f48" stroke-width="1.5" opacity="0.45"/>
  <g fill="#454852" opacity="0.88">
    <rect x="46" y="61" width="15" height="15" rx="2.5"/>
    <rect x="67" y="61" width="15" height="15" rx="2.5"/>
    <rect x="46" y="81" width="15" height="15" rx="2.5"/>
    <rect x="67" y="81" width="15" height="15" rx="2.5"/>
  </g>
</svg>"##,
);

/// Industrial matte graphite-slate Applications folder (dark mode).
pub static FOLDER_DARK_ICON: Icon = Icon::svg(
    "instally-folder-industrial-dark",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <path d="M 14 34 C 14 29 18 25 23 25 L 49 25 C 52.5 25 55.6 26.8 57.6 29.6 L 62 36 L 105 36 C 110 36 114 40 114 45 L 114 98 C 114 103 110 107 105 107 L 23 107 C 18 107 14 103 14 98 Z" fill="#3a3d46"/>
  <rect x="14" y="42" width="100" height="65" rx="7" fill="#525663"/>
  <rect x="15" y="43" width="98" height="2" rx="1" fill="#777c8c" opacity="0.6"/>
  <rect x="14.75" y="42.75" width="98.5" height="63.5" rx="6.5" fill="none" stroke="#898e9e" stroke-width="1.2" opacity="0.22"/>
  <g fill="#2d3038" opacity="0.92">
    <rect x="46" y="61" width="15" height="15" rx="2.5"/>
    <rect x="67" y="61" width="15" height="15" rx="2.5"/>
    <rect x="46" y="81" width="15" height="15" rx="2.5"/>
    <rect x="67" y="81" width="15" height="15" rx="2.5"/>
  </g>
</svg>"##,
);

/// Active drag-over Applications folder: tilted open front plate with crisp `#6f55a5` highlight.
pub static FOLDER_ACTIVE_ICON: Icon = Icon::svg(
    "instally-folder-industrial-active",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <path d="M 14 32 C 14 27 18 23 23 23 L 49 23 C 52.5 23 55.6 24.8 57.6 27.6 L 62 34 L 105 34 C 110 34 114 38 114 43 L 114 98 C 114 103 110 107 105 107 L 23 107 C 18 107 14 103 14 98 Z" fill="#4f3b7a"/>
  <path d="M 11 47 C 11 42.5 14.5 39 19 39 L 109 39 C 113.5 39 117 42.5 117 47 L 113.5 100 C 113.1 104 109.7 107 105.7 107 L 22.3 107 C 18.3 107 14.9 104 14.5 100 Z" fill="#6f55a5"/>
  <rect x="16" y="40.5" width="96" height="2" rx="1" fill="#a890dc" opacity="0.72"/>
  <g fill="#f4f2fa" opacity="0.94">
    <rect x="46" y="59" width="15" height="15" rx="2.5"/>
    <rect x="67" y="59" width="15" height="15" rx="2.5"/>
    <rect x="46" y="79" width="15" height="15" rx="2.5"/>
    <rect x="67" y="79" width="15" height="15" rx="2.5"/>
  </g>
</svg>"##,
);

/// Crisp neutral fallback AppImage icon when an AppImage has no embedded icon.
pub static FALLBACK_APP_ICON: Icon = Icon::svg(
    "instally-fallback-app",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <rect x="4" y="4" width="120" height="120" rx="22" fill="#dcdce1"/>
  <rect x="4" y="4" width="120" height="120" rx="22" fill="none" stroke="#9e9ea8" stroke-width="2.5"/>
  <g fill="none" stroke="#3c3c44" stroke-width="5.5" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 64 28 L 96 46 L 96 82 L 64 100 L 32 82 L 32 46 Z"/>
    <path d="M 32 46 L 64 64 L 96 46"/>
    <path d="M 64 64 L 64 100"/>
  </g>
</svg>"##,
);

/// Minimal crisp crosshair / plus reticle mark for empty drop state (`currentColor`).
pub static PLUS_RETICLE_ICON: Icon = Icon::svg(
    "instally-plus-reticle",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
  <g fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="square">
    <path d="M 16 7 L 16 25"/>
    <path d="M 7 16 L 25 16"/>
  </g>
</svg>"#,
);

pub static CHECK_ICON: Icon = Icon::svg(
    "instally-check",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 5 12.5 L 10 17.5 L 19 7.5" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#,
);

pub static CLOSE_ICON: Icon = Icon::svg(
    "instally-close",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 6.5 6.5 L 17.5 17.5 M 17.5 6.5 L 6.5 17.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>
</svg>"#,
);

/// Crisp symbolic fallback icons for custom title bar window controls when an OS icon theme
/// does not provide `window-*-symbolic` icons.
pub static WIN_MINIMIZE_ICON: Icon = Icon::svg(
    "instally-win-minimize",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M 3.5 8.5 L 12.5 8.5" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/>
</svg>"#,
);

pub static WIN_MAXIMIZE_ICON: Icon = Icon::svg(
    "instally-win-maximize",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <rect x="3.5" y="3.5" width="9" height="9" rx="1.4" fill="none" stroke="currentColor" stroke-width="1.35"/>
</svg>"#,
);

pub static WIN_RESTORE_ICON: Icon = Icon::svg(
    "instally-win-restore",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <rect x="3.2" y="5.2" width="7.6" height="7.6" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.3"/>
  <path d="M 5.6 5.2 V 4.2 C 5.6 3.55 6.15 3.0 6.8 3.0 H 11.8 C 12.45 3.0 13.0 3.55 13.0 4.2 V 9.2 C 13.0 9.85 12.45 10.4 11.8 10.4 H 10.8" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>
</svg>"#,
);

pub static WIN_CLOSE_ICON: Icon = Icon::svg(
    "instally-win-close",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
  <path d="M 4.2 4.2 L 11.8 11.8 M 11.8 4.2 L 4.2 11.8" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round"/>
</svg>"#,
);

pub static CHEVRON_RIGHT_ICON: Icon = Icon::svg(
    "instally-chevron-right",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 9.5 6.5 L 15 12 L 9.5 17.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#,
);

pub static CHEVRON_DOWN_ICON: Icon = Icon::svg(
    "instally-chevron-down",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 6.5 9.5 L 12 15 L 17.5 9.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#,
);

pub static FOLDER_SMALL_ICON: Icon = Icon::svg(
    "instally-folder-small",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 3 7.5 C 3 6.1 4.1 5 5.5 5 L 9.5 5 L 11.5 7.5 L 18.5 7.5 C 19.9 7.5 21 8.6 21 10 L 21 17.5 C 21 18.9 19.9 20 18.5 20 L 5.5 20 C 4.1 20 3 18.9 3 17.5 Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#,
);

pub static LAUNCH_ICON: Icon = Icon::svg(
    "instally-launch",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 8 5.5 L 18.5 12 L 8 18.5 Z" fill="currentColor"/>
</svg>"#,
);

pub static WARNING_ICON: Icon = Icon::svg(
    "instally-warning",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 12 3.5 L 21 19.5 L 3 19.5 Z"/>
    <path d="M 12 9.5 L 12 13.5"/>
    <circle cx="12" cy="16.8" r="0.8" fill="currentColor"/>
  </g>
</svg>"#,
);

/// Embedded Obsidian-inspired faceted crystal SVG used in deterministic `--scene` demos.
/// Tight `viewBox="8 8 112 112"` so the squircle hugs its drop shadow cleanly with zero margin gap.
pub const SAMPLE_OBSIDIAN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="8 8 112 112">
  <rect x="8" y="8" width="112" height="112" rx="24" fill="#23193b"/>
  <polygon points="66,18 98,42 90,94 60,110 32,86 38,44" fill="#6f55a5"/>
  <polygon points="66,18 98,42 74,64 46,48" fill="#a88beb"/>
  <polygon points="98,42 90,94 74,64" fill="#8265c2"/>
  <polygon points="74,64 90,94 60,110 48,78" fill="#533b87"/>
  <polygon points="38,44 66,18 46,48 48,78 32,86" fill="#3b2669"/>
  <polygon points="46,48 74,64 48,78" fill="#c7b5f7" opacity="0.9"/>
</svg>"##;

/// Synchronously decodes an `ExtractedIcon` (SVG, PNG, ICO, etc.) into a Rune `Pixels` buffer
/// so the icon renders on the very first frame without flicker or async blank frames.
pub fn decode_extracted_icon(extracted: &ExtractedIcon) -> Option<Pixels> {
    if extracted.bytes.is_empty() {
        return None;
    }

    let decoded = match extracted.format {
        IconFormat::Svg => {
            svg_rgba_with_options(&extracted.bytes, &SvgRasterOptions::new(256)).ok()
        }
        IconFormat::Png | IconFormat::Ico | IconFormat::Other => {
            raster_rgba_contain(&extracted.bytes, 256, 256, ImageLimits::default())
                .ok()
                .or_else(|| {
                    svg_rgba_with_options(&extracted.bytes, &SvgRasterOptions::new(256)).ok()
                })
        }
    };

    decoded.and_then(|(w, h, rgba)| {
        if w > 0 && h > 0 && rgba.len() == (w as usize) * (h as usize) * 4 {
            Some(Pixels::from_rgba(w, h, rgba))
        } else {
            None
        }
    })
}
