use rune::Color;

fn rgb(v: u32) -> Color {
    Color::srgb_u8(
        ((v >> 16) & 0xff) as u8,
        ((v >> 8) & 0xff) as u8,
        (v & 0xff) as u8,
    )
}

/// Instally brand accent (`#6f55a5`) used sparingly for active drop targets,
/// active indicators, and the enabled primary action.
fn brand_light_mode() -> Color {
    rgb(0x6f55a5)
}

fn brand_dark_mode() -> Color {
    rgb(0x8368bd)
}

/// Industrial, neutral palette for Light (anodized aluminum) and Dark (matte graphite) modes.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub canvas: Color,
    pub chrome: Color,
    pub drawer: Color,
    pub control_bg: Color,
    pub control_active: Color,
    pub control_hover: Color,
    pub control_press: Color,
    pub input_bg: Color,
    pub code_bg: Color,

    pub hairline: Color,
    pub border: Color,
    pub border_strong: Color,
    pub surface_rim_top: Color,
    pub surface_rim_bottom: Color,

    pub text: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub placeholder: Color,

    pub accent: Color,
    pub accent_hover: Color,
    pub accent_press: Color,
    pub accent_tint: Color,
    pub accent_border: Color,
    pub accent_text: Color,
    pub accent_rim_top: Color,
    pub accent_rim_bottom: Color,

    pub arrow_idle: Color,
    pub arrow_active: Color,

    pub switch_off: Color,
    pub switch_knob: Color,

    pub success: Color,
    pub warning: Color,
    pub warning_bg: Color,
    pub warning_border: Color,
    pub warning_text: Color,
    pub error: Color,
    pub error_bg: Color,
    pub error_border: Color,
    pub error_text: Color,
    /// Solid red behind white text.
    pub danger_fill: Color,

    pub shadow_icon: Color,
    pub shadow_lift: Color,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            canvas: rgb(0x141416),
            chrome: rgb(0x1b1b1e),
            drawer: rgb(0x18181b),
            control_bg: rgb(0x232328),
            control_active: rgb(0x2f2f36),
            control_hover: Color::WHITE.alpha(0.06),
            control_press: Color::WHITE.alpha(0.11),
            input_bg: rgb(0x101012),
            code_bg: rgb(0x101012),

            hairline: Color::WHITE.alpha(0.09),
            border: Color::WHITE.alpha(0.13),
            border_strong: Color::WHITE.alpha(0.24),
            surface_rim_top: Color::WHITE.alpha(0.19),
            surface_rim_bottom: Color::WHITE.alpha(0.08),

            text: rgb(0xf2f2f4),
            text_secondary: rgb(0x9a9aa4),
            text_muted: rgb(0x666670),
            placeholder: rgb(0x55555e),

            accent: brand_dark_mode(),
            accent_hover: rgb(0x9278cb),
            accent_press: brand_light_mode(),
            accent_tint: brand_dark_mode().alpha(0.14),
            accent_border: brand_dark_mode().alpha(0.82),
            accent_text: rgb(0xc4b2ed),
            accent_rim_top: Color::WHITE.alpha(0.30),
            accent_rim_bottom: Color::BLACK.alpha(0.22),

            arrow_idle: rgb(0x4c4c56),
            arrow_active: rgb(0xa38ad9),

            switch_off: rgb(0x32323a),
            switch_knob: rgb(0xf2f2f4),

            success: rgb(0x22c55e),
            warning: rgb(0xf59e0b),
            warning_bg: rgb(0xf59e0b).alpha(0.12),
            warning_border: rgb(0xf59e0b).alpha(0.38),
            warning_text: rgb(0xfcd34d),
            error: rgb(0xef4444),
            error_bg: rgb(0xef4444).alpha(0.13),
            error_border: rgb(0xef4444).alpha(0.42),
            error_text: rgb(0xfca5a5),
            danger_fill: rgb(0xdc2626),

            shadow_icon: Color::BLACK.alpha(0.46),
            shadow_lift: Color::BLACK.alpha(0.68),
        }
    } else {
        Palette {
            canvas: rgb(0xececee),
            chrome: rgb(0xe3e3e6),
            drawer: rgb(0xe7e7ea),
            control_bg: rgb(0xdadadf),
            control_active: rgb(0xf7f7f8),
            control_hover: Color::BLACK.alpha(0.05),
            control_press: Color::BLACK.alpha(0.10),
            input_bg: rgb(0xf8f8fa),
            code_bg: rgb(0xe0e0e4),

            hairline: Color::BLACK.alpha(0.10),
            border: Color::BLACK.alpha(0.14),
            border_strong: Color::BLACK.alpha(0.26),
            surface_rim_top: Color::WHITE.alpha(0.62),
            surface_rim_bottom: Color::BLACK.alpha(0.16),

            text: rgb(0x141416),
            text_secondary: rgb(0x5c5c66),
            text_muted: rgb(0x8a8a94),
            placeholder: rgb(0x94949e),

            accent: brand_light_mode(),
            accent_hover: rgb(0x614896),
            accent_press: rgb(0x533d84),
            accent_tint: brand_light_mode().alpha(0.09),
            accent_border: brand_light_mode().alpha(0.78),
            accent_text: rgb(0x58408a),
            accent_rim_top: Color::WHITE.alpha(0.34),
            accent_rim_bottom: Color::BLACK.alpha(0.20),

            arrow_idle: rgb(0x9a9aa4),
            arrow_active: brand_light_mode(),

            switch_off: rgb(0xc3c3cc),
            switch_knob: rgb(0xfafafb),

            success: rgb(0x16a34a),
            warning: rgb(0xb45309),
            warning_bg: rgb(0xd97706).alpha(0.11),
            warning_border: rgb(0xb45309).alpha(0.36),
            warning_text: rgb(0x92400e),
            error: rgb(0xdc2626),
            error_bg: rgb(0xdc2626).alpha(0.09),
            error_border: rgb(0xdc2626).alpha(0.34),
            error_text: rgb(0x991b1b),
            danger_fill: rgb(0xdc2626),

            shadow_icon: Color::BLACK.alpha(0.17),
            shadow_lift: Color::BLACK.alpha(0.28),
        }
    }
}
