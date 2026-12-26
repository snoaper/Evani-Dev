//! Lamps and torches (features `lamps` and `lamp-shadows`).
//!
//! A [`Lamp`] is a point light ([`Light`]) with what a real one has: a cone
//! ([`Cone`]: a street lamp's shade, a torch's reflector), a falloff and a
//! size of its own, highlights on lit model surfaces and, with
//! `lamp-shadows`, a shadow ([`Shade`]). A kit pushes them each frame with
//! [`RenderWorld::draw_lamp`]; plain lights ([`RenderWorld::draw_light`])
//! keep working beside them and shade as they always did.
//!
//! Shadows. The tier gives a number of map faces (`lamp_shadow_faces`) of one
//! size (`lamp_shadow_size`): a lamp with a cone up to [`MAX_SPOT_DEG`] takes
//! one face, a round lamp six. [`plan`] hands them to the lamps nearest the
//! camera, and a shadow fades out before its lamp loses its faces, so nothing
//! pops as the camera walks. A face is drawn again only when something in it
//! changed ([`Layers`]): still lamps over still scenery cost one draw, then
//! nothing.
//!
//! All of this is plain data, tested natively; `gpu/lights/lamps.rs` and
//! `gpu/frame/lamps.rs` draw what it decides, and [`wgsl`] is the shader side.

use crate::light::Light;
use crate::world::RenderWorld;

/// Floats per lamp in the shader's lamp list (`LampShape` in
/// shaders/lamps.wgsl).
pub const LAMP_WORDS: usize = 28;
/// Floats before the list (`Lamps.info` and `Lamps.more`).
pub const HEAD_WORDS: usize = 8;
/// The widest half angle one square map covers well. A wider cone draws its
/// shadow on six faces, like a round lamp.
pub const MAX_SPOT_DEG: f32 = 80.0;

/// How the light spreads inside a [`Cone`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Beam {
    /// Even, fading from the inner to the outer angle: lamps and floodlights.
    #[default]
    Even,
    /// A reflector torch: a small hot core, a soft corona and a weak wide
    /// spill with a faint ring.
    Reflector,
}

/// A lamp that shines one way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone {
    /// Where it shines (any length above zero).
    pub direction: [f32; 3],
    /// Half angles: full light inside `inner_deg`, none outside `outer_deg`
    /// (up to 179).
    pub inner_deg: f32,
    pub outer_deg: f32,
    pub beam: Beam,
}

/// A lamp's shadow. Only drawn with the `lamp-shadows` feature, on tiers with
/// `lamp_shadow_faces` above 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shade {
    /// 0 (none) to 1 (as dark as the lamp being off).
    pub strength: f32,
    /// Nothing nearer the lamp than this (m) casts: its own housing, the hand
    /// that holds a torch.
    pub near: f32,
    /// How many metres nearer the camera the lamp counts when the tier's maps
    /// are handed out (the player's own torch: 100).
    pub priority: f32,
}

impl Default for Shade {
    fn default() -> Self {
        Self { strength: 1.0, near: 0.08, priority: 0.0 }
    }
}

/// One lamp for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    /// Where it is, its colour, how far it reaches and how bright it is.
    pub light: Light,
    /// `None`: a bare bulb, round.
    pub cone: Option<Cone>,
    /// How fast it dims with distance: 2 is the real inverse square, 1.5
    /// carries further.
    pub falloff: f32,
    /// Radius (m) of what glows. It keeps the light from burning out close by.
    pub size: f32,
    /// Highlight strength on lit model surfaces (`look-surface`): 1 is the
    /// look's sun highlight, 0 none.
    pub shine: f32,
    /// `None`: casts no shadow.
    pub shadow: Option<Shade>,
}

impl Lamp {
    /// A bare bulb that lights all round.
    pub fn round(light: Light) -> Self {
        Self { light, cone: None, falloff: 2.0, size: 1.0, shine: 1.0, shadow: None }
    }

    /// A lamp that shines along `direction` inside `outer_deg` (half angle),
    /// fading over the outer half of it.
    pub fn spot(light: Light, direction: [f32; 3], outer_deg: f32) -> Self {
        let cone = Cone { direction, inner_deg: outer_deg * 0.5, outer_deg, beam: Beam::Even };
        Self { cone: Some(cone), ..Self::round(light) }
    }

    /// A hand torch: a reflector beam that casts a shadow and gets its map
    /// first.
    pub fn torch(light: Light, direction: [f32; 3], outer_deg: f32) -> Self {
        let cone = Cone { direction, inner_deg: outer_deg * 0.9, outer_deg, beam: Beam::Reflector };
        Self { cone: Some(cone), size: 0.1, ..Self::round(light) }.shade(Shade { priority: 100.0, ..Shade::default() })
    }

    /// Cast a shadow with the default [`Shade`].
    pub fn shadow(self) -> Self {
        self.shade(Shade::default())
    }

    /// Cast this shadow.
    pub fn shade(mut self, s: Shade) -> Self {
        self.shadow = Some(s);
        self
    }

    pub fn falloff(mut self, exponent: f32) -> Self {
        self.falloff = exponent;
        self
    }

    pub fn size(mut self, metres: f32) -> Self {
        self.size = metres;
        self
    }

    pub fn shine(mut self, strength: f32) -> Self {
        self.shine = strength;
        self
    }

    /// The cone's edge as a half angle, or `None` for a round lamp.
    fn edge_deg(&self) -> Option<f32> {
        self.cone.map(|c| c.outer_deg.clamp(0.5, 179.0))
    }

    /// Where it shines (unit), straight down for a round lamp or a zero
    /// direction.
    fn axis(&self) -> [f32; 3] {
        let d = self.cone.map_or([0.0; 3], |c| crate::math::normalize(c.direction));
        if d == [0.0; 3] { [0.0, -1.0, 0.0] } else { d }
    }

    /// Map faces its shadow needs: 1 or 6.
    pub fn faces(&self) -> u32 {
        if self.edge_deg().is_some_and(|d| d <= MAX_SPOT_DEG) { 1 } else { 6 }
    }

    /// The smallest ball round everything it can light, `[x, y, z, radius]`.
    pub fn ball(&self) -> [f32; 4] {
        let (p, r) = (self.light.position, self.light.range);
        let Some(deg) = self.edge_deg().filter(|d| *d < 90.0) else {
            return [p[0], p[1], p[2], r];
        };
        let (s, c) = deg.to_radians().sin_cos();
        let (along, radius) = if deg <= 45.0 { (r / (2.0 * c), r / (2.0 * c)) } else { (r * c, r * s) };
        let d = self.axis();
        [p[0] + d[0] * along, p[1] + d[1] * along, p[2] + d[2] * along, radius]
    }
}

impl RenderWorld {
    /// A lamp for this frame. Lamps with no range or no intensity are dropped,
    /// as [`RenderWorld::draw_light`] drops lights.
    pub fn draw_lamp(&mut self, l: Lamp) {
        let at = self.lights.len();
        self.draw_light(l.light);
        if self.lights.len() > at {
            self.lamps.push((at as u32, l));
        }
    }
}

/// The lamp drawn as light `light`, if it is one (`lamps` is in light order).
pub fn lamp_of(lamps: &[(u32, Lamp)], light: usize) -> Option<usize> {
    lamps.binary_search_by_key(&light, |l| l.0 as usize).ok()
}

/// One lamp as the shader reads it (`LampShape`), without its shadow
/// ([`write_shadow`] adds that).
pub fn write_lamp(out: &mut [f32; LAMP_WORDS], l: &Lamp) {
    let d = l.axis();
    let (edge, scale, spread) = match l.cone {
        None => (-2.0, 0.0, 0.0),
        Some(c) => {
            let outer = c.outer_deg.clamp(0.5, 179.0);
            let edge = outer.to_radians().cos();
            let inner = c.inner_deg.clamp(0.0, outer).to_radians().cos();
            let spread = if c.beam == Beam::Reflector { 1.0 / outer.min(MAX_SPOT_DEG).to_radians().tan() } else { 0.0 };
            (edge, 1.0 / (inner - edge).max(1e-4), spread)
        }
    };
    *out = [0.0; LAMP_WORDS];
    out[..4].copy_from_slice(&[d[0], d[1], d[2], edge]);
    out[4..8].copy_from_slice(&[scale, l.falloff.clamp(0.1, 8.0) * 0.5, (l.size * l.size).max(1e-4), l.shine.max(0.0)]);
    out[15] = spread;
    out[24..].copy_from_slice(&l.ball());
}

/// Lamps, their shadows and what was drawn, last frame (a world resource).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LampStats {
    /// Lamps pushed with [`RenderWorld::draw_lamp`].
    pub lamps: u32,
    /// Lamps granted a share of the tier's shadow budget.
    pub shadowed: u32,
    /// Logical map faces granted, including empty or offscreen faces that
    /// need no physical depth layer this frame.
    pub faces: u32,
    /// Faces drawn again this frame.
    pub redrawn: u32,
}

/// The highlight strength of every lamp together.
pub const SHINE: f32 = 1.0;

/// Register the lamp parameters (render module build).
pub(crate) fn register(ctx: &mut evani_core::plugin::PluginContext) -> Result<(), evani_core::params::ParamError> {
    use evani_core::params::ParamDef;
    ctx.resource(LampStats::default());
    ctx.param_f32(
        ParamDef::f32("render.lamps.shine", SHINE)
            .range(0.0, 8.0)
            .step(0.05)
            .unit("x")
            .describe("Strength of the highlights lamps make on lit model surfaces")
            .gpu(),
    )?;
    #[cfg(feature = "lamp-shadows")]
    shadow::register(ctx)?;
    Ok(())
}

#[cfg(feature = "lamp-shadows")]
pub mod shadow;
#[cfg(feature = "lamp-shadows")]
pub use shadow::{Layers, plan, write_shadow};

pub mod wgsl;

#[cfg(test)]
mod tests;
