//! Restrained GPU effect compositor for Instally powered by `rune-fx`.
//!
//! Keeps the flat industrial DMG aesthetic intact while adding tactile GPU polish:
//! - Whisper-subtle static surface grain on the open canvas (zero idle animation cost)
//! - Magnetic brand-violet glow & single radar pulse on the destination folder during drag
//! - Soft breathing halo on the empty drop reticle during OS file drag-hover
//! - Subtle hover glow & diagonal sheen on enabled primary action buttons
//! - Static emerald halo on the installed checkmark + one-shot celebration sparkle burst
//!
//! When no effect is actively warming, cooling, or pulsing, `Compositor::animating` returns
//! `false` so the window stays completely idle.

use rune::compose::{Compositor, DeviceKey, Frame};
use rune::render::KIND_EFFECT;
use rune::{El, el};
use rune_fx::{
    Fx, FxFrame, FxLayer, FxOptions, FxRenderer, FxSlot, GlowParams, GlowStyle, GrainParams, Heat,
    PulseParams, PulseStyle, Shape, ShimmerParams, SparkleParams, rgb,
};

use crate::state::{AppState, Stage};

/// Static anodized/graphite surface grain over the main stage canvas.
/// `data = [amount, 0, 0, 0]`
pub const FX_STAGE_GRAIN: u32 = 1;

/// Magnetic glow on the destination folder reticle during drag.
/// `data = [dragging (0/1), over_folder (0/1), dark (0/1), 0]`
pub const FX_FOLDER_GLOW: u32 = 2;

/// Single subtle expanding radar ring when hovering the destination folder mid-drag.
/// `data = [over_folder (0/1), dark (0/1), 0, 0]`
pub const FX_FOLDER_PULSE: u32 = 3;

/// Soft breathing halo on the empty drop reticle when dragging an AppImage from the OS.
/// `data = [active (0/1), dark (0/1), 0, 0]`
pub const FX_DROP_HALO: u32 = 4;

/// Subtle diagonal sheen on hovered primary action buttons (`Install →` / `Launch`).
/// `data = [hovered (0/1), dark (0/1), 0, 0]`
pub const FX_BUTTON_SHIMMER: u32 = 5;

/// Soft brand-violet ambient glow behind hovered primary action buttons.
/// `data = [hovered (0/1), dark (0/1), 0, 0]`
pub const FX_BUTTON_GLOW: u32 = 6;

/// Quiet static emerald halo behind the installed checkmark badge.
/// `data = [dark (0/1), 0, 0, 0]`
pub const FX_INSTALLED_CHECK_GLOW: u32 = 7;

/// One-shot celebratory sparkle burst around the installed hero icon.
/// `data = [dark (0/1), 0, 0, 0]`
pub const FX_INSTALLED_SPARKLES: u32 = 8;

/// Convenience helper to mount a non-interactive `El::effect` slot tagged with `mark`.
pub fn fx_slot(mark: u32, data: [f32; 4]) -> El {
    el().effect(mark).effect_data(data).a11y_hidden()
}

struct FxCache {
    device_key: DeviceKey,
    format: rune::wgpu::TextureFormat,
    fx: FxRenderer,
    compiled_pipelines: usize,
}

pub struct InstallyFx {
    cache: Option<FxCache>,
    folder_heat: Heat,
    drag_ambient_heat: Heat,
    button_heat: Heat,
    install_burst_t0: Option<f32>,
    has_rendered: bool,
    animating: bool,
}

impl Default for InstallyFx {
    fn default() -> Self {
        Self {
            cache: None,
            folder_heat: Heat::new(0.14, 0.34),
            drag_ambient_heat: Heat::new(0.18, 0.28),
            button_heat: Heat::new(0.14, 0.28),
            install_burst_t0: None,
            has_rendered: false,
            animating: false,
        }
    }
}

impl InstallyFx {
    fn build_layer(
        &self,
        kind: u32,
        d: [f32; 4],
        shape: Shape,
        t: f32,
        reduced: bool,
    ) -> Option<FxLayer> {
        let dark = d[2] > 0.5;
        let dark_d1 = d[1] > 0.5;
        let dark_d0 = d[0] > 0.5;

        let layer = match kind {
            FX_STAGE_GRAIN => {
                let amount = d[0];
                if amount <= 0.0 {
                    return None;
                }
                Fx::grain(GrainParams {
                    amount,
                    fps: 0.0,
                    feather: 0.0,
                })
                .on(shape)
                .at(t)
                .seed(17)
            }
            FX_FOLDER_GLOW => {
                let over_heat = self.folder_heat.at(t);
                let ambient_heat = self.drag_ambient_heat.at(t);
                let combined = (ambient_heat * 0.25 + over_heat * 0.75).clamp(0.0, 1.0);
                if combined <= 1.0 / 512.0 {
                    return None;
                }
                // Keep `occlusion = 1.0` and `heat = 1.0` (modulating `intensity` ourselves)
                // so sRGB-blended glows preserve Instally's exact `#6f55a5` / `#8368bd` violet
                // hue instead of shifting toward blue during cooling or partial occlusion.
                let intensity = if dark {
                    0.18 * ambient_heat + 0.44 * over_heat
                } else {
                    0.12 * ambient_heat + 0.30 * over_heat
                };
                Fx::glow(GlowParams {
                    style: GlowStyle::Soft,
                    color: if dark { rgb(0x8368bd) } else { rgb(0x6f55a5) },
                    core: if dark { rgb(0xa38ad9) } else { rgb(0x8368bd) },
                    radius: 11.0 + 5.0 * over_heat,
                    intensity,
                    inner: if dark { 0.10 * over_heat } else { 0.05 * over_heat },
                    occlusion: 1.0,
                    breathe: if over_heat > 0.5 { 0.12 } else { 0.0 },
                    breathe_period: 2.4,
                    heat: 1.0,
                    hot: if dark { 0.18 * over_heat } else { 0.08 * over_heat },
                    ..Default::default()
                })
                .on(shape)
                .at(t)
            }
            FX_FOLDER_PULSE => {
                if d[0] <= 0.5 || reduced {
                    return None;
                }
                Fx::pulse(PulseParams {
                    style: PulseStyle::Radar,
                    color: if dark_d1 { rgb(0x8368bd) } else { rgb(0x6f55a5) },
                    core: if dark_d1 { rgb(0xa38ad9) } else { rgb(0x8368bd) },
                    count: 1,
                    period: 2.0,
                    reach: 16.0,
                    width: 1.15,
                    intensity: if dark_d1 { 0.42 } else { 0.32 },
                    occlusion: 1.0,
                    ..Default::default()
                })
                .on(shape)
                .at(t)
            }
            FX_DROP_HALO => {
                if d[0] <= 0.5 {
                    return None;
                }
                Fx::pulse(PulseParams {
                    style: PulseStyle::Breathe,
                    color: if dark_d1 { rgb(0x8368bd) } else { rgb(0x6f55a5) },
                    core: if dark_d1 { rgb(0xa38ad9) } else { rgb(0x8368bd) },
                    period: 2.0,
                    reach: 18.0,
                    width: 1.4,
                    intensity: if dark_d1 { 0.48 } else { 0.34 },
                    occlusion: 1.0,
                    ..Default::default()
                })
                .on(shape)
                .at(t)
            }
            FX_BUTTON_SHIMMER => {
                if d[0] <= 0.5 || reduced {
                    return None;
                }
                Fx::shimmer(ShimmerParams {
                    color: rgb(0xffffff),
                    base_alpha: 0.0,
                    period: 1.9,
                    band: 26.0,
                    angle: 0.38,
                    intensity: if dark_d1 { 0.15 } else { 0.18 },
                    pause: 0.55,
                    ..Default::default()
                })
                .on(shape)
                .at(t)
            }
            FX_BUTTON_GLOW => {
                let heat = self.button_heat.at(t);
                if heat <= 1.0 / 512.0 {
                    return None;
                }
                Fx::glow(GlowParams {
                    style: GlowStyle::Soft,
                    color: if dark_d1 { rgb(0x8368bd) } else { rgb(0x6f55a5) },
                    core: if dark_d1 { rgb(0xa38ad9) } else { rgb(0x8368bd) },
                    radius: 11.0,
                    intensity: heat * if dark_d1 { 0.42 } else { 0.28 },
                    inner: 0.0,
                    occlusion: 1.0,
                    heat: 1.0,
                    hot: 0.15,
                    ..Default::default()
                })
                .on(shape)
                .at(t)
            }
            FX_INSTALLED_CHECK_GLOW => Fx::glow(GlowParams {
                style: GlowStyle::Soft,
                color: if dark_d0 { rgb(0x22c55e) } else { rgb(0x16a34a) },
                core: rgb(0x4ade80),
                radius: if dark_d0 { 7.0 } else { 5.5 },
                intensity: if dark_d0 { 0.36 } else { 0.22 },
                inner: 0.0,
                occlusion: 1.0,
                hot: if dark_d0 { 0.12 } else { 0.0 },
                ..Default::default()
            })
            .on(shape)
            .at(t),
            FX_INSTALLED_SPARKLES => {
                let t0 = self.install_burst_t0?;
                if reduced {
                    return None;
                }
                let params = SparkleParams {
                    color: if dark_d0 { rgb(0x86efac) } else { rgb(0x6f55a5) },
                    count: 6,
                    life: 1.1,
                    size: 4.5,
                    intensity: if dark_d0 { 0.56 } else { 0.44 },
                    margin: 13.0,
                    burst: Some(t0),
                };
                if t >= t0 + params.burst_life() {
                    return None;
                }
                Fx::sparkles(params).on(shape).at(t).seed(42)
            }
            _ => return None,
        };

        Some(layer.reduced(reduced))
    }
}

impl Compositor<AppState> for InstallyFx {
    fn animating(&self) -> bool {
        self.animating
    }

    fn release_gpu(&mut self) {
        self.cache = None;
    }

    fn render(&mut self, f: &mut Frame<'_, AppState>) {
        let t = f.rt.t as f32;
        let reduced = f.rt.reduced_motion();

        // Synchronize compositor-owned smooth heat and one-shot burst clocks from app state.
        {
            let st = &mut f.rt.state;
            let dragging = st.drag.is_dragging() && !st.drag.is_outside_window();
            let over_folder = st.drag.is_over_folder();
            let primary_hovered = st.primary_btn_hovered;

            if !self.has_rendered {
                // On frame 0 (including headless `--scene` snapshots), start already-active
                // indicators warm so static renders capture the settled glow cleanly.
                if dragging {
                    self.drag_ambient_heat.set(t - 1.0, true);
                }
                if over_folder {
                    self.folder_heat.set(t - 1.0, true);
                }
                if primary_hovered {
                    self.button_heat.set(t - 1.0, true);
                }
                self.has_rendered = true;
            } else {
                self.drag_ambient_heat.set(t, dragging);
                self.folder_heat.set(t, over_folder);
                self.button_heat.set(t, primary_hovered);
            }

            if !matches!(st.stage, Stage::Installed(_)) {
                self.install_burst_t0 = None;
                st.install_burst_pending = false;
                st.install_burst_snapshot = false;
            } else if st.install_burst_snapshot {
                st.install_burst_snapshot = false;
                st.install_burst_pending = false;
                // Deterministic mid-burst timestamp for `--scene installed` snapshots.
                self.install_burst_t0 = Some(t - 0.18);
            } else if st.install_burst_pending {
                st.install_burst_pending = false;
                self.install_burst_t0 = Some(t);
            }
        }

        let (device, queue, size) = (f.device, f.queue, f.size);
        let mut at: Vec<u32> = Vec::new();
        let mut layers: Vec<FxLayer> = Vec::new();
        let mut placements: Vec<FxSlot> = Vec::new();
        let mut any_animating = !reduced
            && (self.folder_heat.is_active(t)
                || self.drag_ambient_heat.is_active(t)
                || self.button_heat.is_active(t));

        {
            let paint = f.rt.paint_buffers_mut();
            for (n, inst) in paint.instances.iter().enumerate() {
                if inst.params[1] != KIND_EFFECT {
                    continue;
                }
                let kind = paint.marks.get(n).copied().unwrap_or(0) & 0xff;
                let k = inst.params[3];
                if k <= 0.0 {
                    continue;
                }
                let [x, y, w, h] = inst.rect.map(|v| v / k);
                let r = inst.radii.iter().fold(0.0f32, |a, v| a.max(v.abs())) / k;
                let Some(layer) = self.build_layer(kind, inst.uv, Shape::rounded(x, y, w, h, r), t, reduced) else {
                    continue;
                };
                any_animating |= layer.is_animating();
                at.push(n as u32);
                layers.push(layer);
                placements.push(FxSlot::default().scale(k).clip(inst.clip, inst.fade));
            }
        }
        self.animating = any_animating;

        let device_key = f.device_key();
        if self
            .cache
            .as_ref()
            .is_none_or(|c| c.device_key != device_key || c.format != f.format)
        {
            self.cache = None;
            let pcache = f.pipeline_cache();
            let fx = FxRenderer::with_pipeline_cache(
                device,
                f.format,
                FxOptions { dither: true },
                pcache.as_ref(),
            );
            self.cache = Some(FxCache {
                device_key,
                format: f.format,
                fx,
                compiled_pipelines: 0,
            });
        }

        let cache_entry = self.cache.as_mut().unwrap();
        let fx = &mut cache_entry.fx;
        fx.add_format(device, f.ui.layer_format());
        fx.set_srgb_blend(f.srgb_blend());

        if !layers.is_empty() {
            fx.prepare_with_encoder(
                device,
                queue,
                f.encoder,
                &FxFrame {
                    viewport: [size.0, size.1],
                    scale: 1.0,
                    layers: &layers,
                    backdrop: None,
                    sources: &[],
                },
                &placements,
            );
        }

        let clear = f.rt.clear_color();
        f.prepare_ui();
        if layers.is_empty() {
            f.ui.draw(f.encoder, f.target, clear);
        } else {
            f.ui.draw_with(f.encoder, f.target, clear, &mut |pass, site| {
                let Ok(idx) = at.binary_search(&site.index) else {
                    return;
                };
                fx.draw_layer_in(pass, site.format, site.origin, idx);
            });
        }

        let compiled = fx.compiled_pipeline_count();
        if compiled != cache_entry.compiled_pipelines {
            cache_entry.compiled_pipelines = compiled;
            f.note_pipeline_compiled();
        }
    }
}
