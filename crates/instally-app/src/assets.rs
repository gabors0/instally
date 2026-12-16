use instally_core::{ExtractedIcon, IconFormat};
use rune::{Icon, ImageLimits, Pixels, SvgRasterOptions, raster_rgba_contain, svg_rgba_with_options};

/// Instally brand logo badge: `#6f55a5` squircle with crisp white symmetric circular-top arc arrow.
pub static LOGO_BADGE_ICON: Icon = Icon::svg(
    "instally-logo",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <rect x="6" y="6" width="116" height="116" rx="28" fill="#6f55a5"/>
  <g fill="none" stroke="#ffffff" stroke-width="7.8" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 28.5 74.5 A 50.0 50.0 0 0 1 95.5 74.5"/>
    <path d="M 92.2 53.6 L 95.5 74.5 L 74.6 77.2"/>
  </g>
</svg>"##,
);

/// Center DMG stage curved arrow: sleek symmetric top-of-a-circle arc in `currentColor`.
pub static CURVED_ARROW_ICON: Icon = Icon::svg(
    "instally-stage-arrow",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 80">
  <g fill="none" stroke="currentColor" stroke-width="5.2" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 24.0 53.0 A 58.0 58.0 0 0 1 98.0 53.0"/>
    <path d="M 93.2 35.0 L 98.0 53.0 L 79.8 56.0"/>
  </g>
</svg>"#,
);

/// Stylized modern Applications folder icon harmonized with `#6f55a5` purple-lavender.
pub static FOLDER_ICON: Icon = Icon::svg(
    "instally-folder",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <path d="M 16 34 C 16 26.5 22 21 29.5 21 L 51 21 C 55.5 21 59.5 23.2 62 27 L 67 34 L 98.5 34 C 106 34 112 40 112 47.5 L 112 96 C 112 103.5 106 109.5 98.5 109.5 L 29.5 109.5 C 22 109.5 16 103.5 16 96 Z" fill="#5b438e"/>
  <rect x="16" y="42" width="96" height="67.5" rx="13" fill="#7c63b3"/>
  <rect x="18" y="44" width="92" height="10" rx="5" fill="#9a83cc" opacity="0.45"/>
  <g fill="#f3effc" opacity="0.92">
    <rect x="44" y="61" width="15" height="15" rx="4"/>
    <rect x="65" y="61" width="15" height="15" rx="4"/>
    <rect x="44" y="81" width="15" height="15" rx="4"/>
    <rect x="65" y="81" width="15" height="15" rx="4"/>
  </g>
</svg>"##,
);

/// Highlighted Applications folder icon while hovering a dragged AppImage over it.
pub static FOLDER_ACTIVE_ICON: Icon = Icon::svg(
    "instally-folder-active",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <path d="M 16 32 C 16 24.5 22 19 29.5 19 L 51 19 C 55.5 19 59.5 21.2 62 25 L 67 32 L 98.5 32 C 106 32 112 38 112 45.5 L 112 96 C 112 103.5 106 109.5 98.5 109.5 L 29.5 109.5 C 22 109.5 16 103.5 16 96 Z" fill="#523b84"/>
  <path d="M 14 48 C 14 41.5 19.2 36.5 25.5 36.5 L 102.5 36.5 C 108.8 36.5 114 41.5 114 48 L 111 97 C 110.5 104 105 109.5 98 109.5 L 30 109.5 C 23 109.5 17.5 104 17 97 Z" fill="#8b71c4"/>
  <rect x="20" y="40" width="88" height="8" rx="4" fill="#d8ccfa" opacity="0.55"/>
  <g fill="#ffffff" opacity="0.96">
    <rect x="44" y="59" width="15" height="15" rx="4"/>
    <rect x="65" y="59" width="15" height="15" rx="4"/>
    <rect x="44" y="79" width="15" height="15" rx="4"/>
    <rect x="65" y="79" width="15" height="15" rx="4"/>
  </g>
</svg>"##,
);

/// Crisp fallback AppImage package icon when an AppImage has no embedded icon.
pub static FALLBACK_APP_ICON: Icon = Icon::svg(
    "instally-fallback-app",
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <rect x="10" y="10" width="108" height="108" rx="24" fill="#ece6fa"/>
  <rect x="10" y="10" width="108" height="108" rx="24" fill="none" stroke="#6f55a5" stroke-width="3" opacity="0.35"/>
  <g fill="none" stroke="#6f55a5" stroke-width="6.5" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 64 28 L 96 46 L 96 82 L 64 100 L 32 82 L 32 46 Z"/>
    <path d="M 32 46 L 64 64 L 96 46"/>
    <path d="M 64 64 L 64 100"/>
  </g>
</svg>"##,
);

/// Empty drop-zone icon (monochrome `currentColor`).
pub static DROP_BOX_ICON: Icon = Icon::svg(
    "instally-drop-box",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48">
  <g fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 24 8 L 38 16 L 38 32 L 24 40 L 10 32 L 10 16 Z"/>
    <path d="M 10 16 L 24 24 L 38 16"/>
    <path d="M 24 24 L 24 40"/>
  </g>
</svg>"#,
);

pub static CHECK_ICON: Icon = Icon::svg(
    "instally-check",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 5 12.5 L 10 17.5 L 19 7.5" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#,
);

pub static SUN_ICON: Icon = Icon::svg(
    "instally-sun",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
    <circle cx="12" cy="12" r="4"/>
    <path d="M 12 2.5 L 12 5 M 12 19 L 12 21.5 M 4.9 4.9 L 6.7 6.7 M 17.3 17.3 L 19.1 19.1 M 2.5 12 L 5 12 M 19 12 L 21.5 12 M 4.9 19.1 L 6.7 17.3 M 17.3 6.7 L 19.1 4.9"/>
  </g>
</svg>"#,
);

pub static MOON_ICON: Icon = Icon::svg(
    "instally-moon",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 20 14.5 A 8.5 8.5 0 1 1 9.5 4 A 6.8 6.8 0 0 0 20 14.5 Z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#,
);

pub static CLOSE_ICON: Icon = Icon::svg(
    "instally-close",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 6.5 6.5 L 17.5 17.5 M 17.5 6.5 L 6.5 17.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"/>
</svg>"#,
);

pub static CHEVRON_DOWN_ICON: Icon = Icon::svg(
    "instally-chevron-down",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 6.5 9.5 L 12 15 L 17.5 9.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#,
);

pub static CHEVRON_UP_ICON: Icon = Icon::svg(
    "instally-chevron-up",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M 6.5 14.5 L 12 9 L 17.5 14.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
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
pub const SAMPLE_OBSIDIAN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <rect x="8" y="8" width="112" height="112" rx="26" fill="#23193b"/>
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
