use rune::Color;

fn rgb(v: u32) -> Color {
    Color::srgb_u8(
        ((v >> 16) & 0xff) as u8,
        ((v >> 8) & 0xff) as u8,
        (v & 0xff) as u8,
    )
}

/// Primary Instally brand purple (`#6f55a5`) and harmonized tints/shades.
fn brand() -> Color {
    rgb(0x6f55a5)
}
fn brand_dark() -> Color {
    rgb(0x583f8c)
}
fn brand_light() -> Color {
    rgb(0x8c73bf)
}
fn brand_soft() -> Color {
    rgb(0xd8ccfa)
}

/// Complete visual palette for Light (default) and Dark modes, harmonized with `#6f55a5`.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub stage_top: Color,
    pub stage_bottom: Color,
    pub card: Color,
    pub card_muted: Color,
    pub border: Color,
    pub border_subtle: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_press: Color,
    pub accent_soft: Color,
    pub accent_border: Color,
    pub accent_text: Color,
    pub arrow_idle: Color,
    pub arrow_active: Color,
    pub control_bg: Color,
    pub control_border: Color,
    pub control_hover: Color,
    pub control_press: Color,
    pub input_bg: Color,
    pub input_border: Color,
    pub input_placeholder: Color,
    pub switch_off: Color,
    pub switch_knob: Color,
    pub pill_bg: Color,
    pub pill_text: Color,
    pub success: Color,
    pub warning: Color,
    pub warning_soft: Color,
    pub warning_border: Color,
    pub warning_text: Color,
    pub error: Color,
    pub error_soft: Color,
    pub error_border: Color,
    pub error_text: Color,
    pub shadow_card: Color,
    pub shadow_lift: Color,
    pub shadow_glow: Color,
    pub code_bg: Color,
    pub code_border: Color,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg: rgb(0x16141d),
            surface: rgb(0x1e1b28),
            surface_elevated: rgb(0x262233),
            stage_top: rgb(0x211d2c),
            stage_bottom: rgb(0x1a1724),
            card: rgb(0x252132),
            card_muted: rgb(0x1d1a27),
            border: Color::WHITE.alpha(0.11),
            border_subtle: Color::WHITE.alpha(0.065),
            text: rgb(0xf4f2fa),
            text_secondary: rgb(0xb6aec9),
            text_muted: rgb(0x887fa0),
            accent: brand_light(),
            accent_hover: rgb(0x9d86cc),
            accent_press: brand(),
            accent_soft: brand().alpha(0.24),
            accent_border: brand_light().alpha(0.60),
            accent_text: rgb(0xe7defa),
            arrow_idle: rgb(0x52486b),
            arrow_active: brand_soft(),
            control_bg: rgb(0x2b2638),
            control_border: Color::WHITE.alpha(0.12),
            control_hover: Color::WHITE.alpha(0.06),
            control_press: Color::WHITE.alpha(0.10),
            input_bg: rgb(0x181521),
            input_border: Color::WHITE.alpha(0.14),
            input_placeholder: rgb(0x706887),
            switch_off: rgb(0x3a344c),
            switch_knob: Color::WHITE,
            pill_bg: rgb(0x2e2840),
            pill_text: rgb(0xcfc5e8),
            success: rgb(0x34d399),
            warning: rgb(0xfbbf24),
            warning_soft: rgb(0xfbbf24).alpha(0.15),
            warning_border: rgb(0xfbbf24).alpha(0.42),
            warning_text: rgb(0xfde68a),
            error: rgb(0xf87171),
            error_soft: rgb(0xf87171).alpha(0.16),
            error_border: rgb(0xf87171).alpha(0.45),
            error_text: rgb(0xfecaca),
            shadow_card: Color::BLACK.alpha(0.40),
            shadow_lift: Color::BLACK.alpha(0.55),
            shadow_glow: brand_light().alpha(0.38),
            code_bg: rgb(0x13111a),
            code_border: Color::WHITE.alpha(0.09),
        }
    } else {
        Palette {
            bg: rgb(0xf5f3fa),
            surface: Color::WHITE,
            surface_elevated: Color::WHITE,
            stage_top: Color::WHITE,
            stage_bottom: rgb(0xf8f6fc),
            card: Color::WHITE,
            card_muted: rgb(0xf2eef9),
            border: rgb(0x3b1e7a).alpha(0.12),
            border_subtle: rgb(0x3b1e7a).alpha(0.075),
            text: rgb(0x1f1930),
            text_secondary: rgb(0x5e5575),
            text_muted: rgb(0x847b99),
            accent: brand(),
            accent_hover: rgb(0x624997),
            accent_press: brand_dark(),
            accent_soft: rgb(0xede7f9),
            accent_border: brand().alpha(0.45),
            accent_text: rgb(0x4b357a),
            arrow_idle: rgb(0xc6bae3),
            arrow_active: brand(),
            control_bg: rgb(0xf4f1fa),
            control_border: rgb(0x3b1e7a).alpha(0.13),
            control_hover: rgb(0x6f55a5).alpha(0.08),
            control_press: rgb(0x6f55a5).alpha(0.15),
            input_bg: Color::WHITE,
            input_border: rgb(0x3b1e7a).alpha(0.18),
            input_placeholder: rgb(0x9a91b0),
            switch_off: rgb(0xd5cde6),
            switch_knob: Color::WHITE,
            pill_bg: rgb(0xefeaf9),
            pill_text: rgb(0x523c82),
            success: rgb(0x16a34a),
            warning: rgb(0xd97706),
            warning_soft: rgb(0xf59e0b).alpha(0.13),
            warning_border: rgb(0xd97706).alpha(0.36),
            warning_text: rgb(0x92400e),
            error: rgb(0xdc2626),
            error_soft: rgb(0xdc2626).alpha(0.09),
            error_border: rgb(0xdc2626).alpha(0.32),
            error_text: rgb(0x991b1b),
            shadow_card: rgb(0x2c1b54).alpha(0.08),
            shadow_lift: rgb(0x2c1b54).alpha(0.24),
            shadow_glow: brand().alpha(0.28),
            code_bg: rgb(0xf8f6fc),
            code_border: rgb(0x3b1e7a).alpha(0.11),
        }
    }
}
