//! Which lamps get shadow maps, what each map face sees and when it must be
//! drawn again (feature `lamp-shadows`). Plain data, tested natively; the
//! passes are `gpu/frame/lamps.rs`, the lookup shaders/lamp_shadows.wgsl.

use evani_core::params::{F32Param, ParamDef, ParamError, ParamRegistry};
use evani_core::plugin::PluginContext;
use evani_core::tiers::TierPreset;

use super::{LAMP_WORDS, Lamp, MAX_SPOT_DEG};
use crate::cull::{Planes, inside, planes};
use crate::math::{Mat4, normalize};

#[cfg(any(test, target_arch = "wasm32"))]
mod batch;
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) use batch::FaceBatch;

/// This face cannot shadow any receiver this frame. It has no physical map.
const NO_MAP: u32 = u32::MAX;

/// Defaults of the `render.lamp_shadows.*` params.
pub const DISTANCE: f32 = 40.0;
pub const FADE: f32 = 6.0;
pub const STRENGTH: f32 = 1.0;
pub const SOFTNESS: f32 = 1.0;
pub const BIAS: f32 = 0.015;
pub const NORMAL_OFFSET: f32 = 1.2;

/// Map texels the soft filter reaches past its middle at softness 1, with the
/// half texel the comparison sampler blends over.
const FILTER_REACH: f32 = 3.0;

/// Register the `render.lamp_shadows.*` params.
pub(super) fn register(ctx: &mut PluginContext) -> Result<(), ParamError> {
    let mut add = |name, default, (lo, hi), step, unit, text| ctx.param_f32(ParamDef::f32(name, default).range(lo, hi).step(step).unit(unit).describe(text).gpu());
    add("render.lamp_shadows.distance", DISTANCE, (4.0, 200.0), 1.0, "m", "Lamps further than this from the camera cast no shadow")?;
    add("render.lamp_shadows.fade", FADE, (0.5, 40.0), 0.5, "m", "Distance over which a lamp's shadow fades out before it is dropped, so it never pops")?;
    add("render.lamp_shadows.strength", STRENGTH, (0.0, 1.0), 0.01, "", "How dark lamp shadows are (0 = off, and no map is drawn)")?;
    add("render.lamp_shadows.softness", SOFTNESS, (0.5, 3.0), 0.05, "x", "Width of the soft edge of lamp shadows")?;
    add("render.lamp_shadows.bias", BIAS, (0.0, 0.3), 0.001, "m", "How far a surface is moved towards the lamp before the shadow test (more hides speckle, too much loses contact)")?;
    add("render.lamp_shadows.normal_offset", NORMAL_OFFSET, (0.0, 6.0), 0.1, "texels", "How far a surface is moved out along its normal before the shadow test, in map texels")?;
    Ok(())
}

/// Handles of the `render.lamp_shadows.*` params, looked up once.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShadeParams([Option<F32Param>; 6]);

impl ShadeParams {
    pub fn lookup(reg: &ParamRegistry) -> Self {
        Self(
            [
                "render.lamp_shadows.distance",
                "render.lamp_shadows.fade",
                "render.lamp_shadows.strength",
                "render.lamp_shadows.softness",
                "render.lamp_shadows.bias",
                "render.lamp_shadows.normal_offset",
            ]
            .map(|n| reg.f32_handle(n)),
        )
    }
}

/// This frame's shadow settings: the tier's maps and the params.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setup {
    /// Map faces the lamps share.
    pub faces: u32,
    /// Texels a side.
    pub res: u32,
    pub distance: f32,
    pub fade: f32,
    pub strength: f32,
    pub softness: f32,
    pub bias: f32,
    pub normal_offset: f32,
}

impl Setup {
    /// `None` when the tier has no lamp maps or the strength is 0. `max_dim`
    /// caps the map size, `max_layers` the faces.
    pub fn read(reg: &ParamRegistry, p: &ShadeParams, tier: &TierPreset, max_dim: u32, max_layers: u32) -> Option<Self> {
        let v = |i: usize, d: f32| p.0[i].map_or(d, |h| reg.f32(h));
        let s = Self {
            faces: tier.lamp_shadow_faces.min(max_layers),
            res: tier.lamp_shadow_size.min(max_dim),
            distance: v(0, DISTANCE),
            fade: v(1, FADE).max(0.01),
            strength: v(2, STRENGTH).clamp(0.0, 1.0),
            softness: v(3, SOFTNESS).clamp(0.25, 4.0),
            bias: v(4, BIAS).max(0.0),
            normal_offset: v(5, NORMAL_OFFSET).max(0.0),
        };
        (s.faces > 0 && s.res >= 64 && s.strength > 0.0).then_some(s)
    }

    /// 1 / tan of half the view angle that covers a cone of `edge_deg` (or a
    /// cube side) with room round it for the filter.
    fn zoom(&self, edge_deg: Option<f32>) -> f32 {
        let room = 1.0 - 2.0 * (FILTER_REACH * self.softness + 1.0) / self.res.max(1) as f32;
        room.max(0.25) / edge_deg.map_or(1.0, |d| d.to_radians().tan())
    }
}

/// A lamp that casts a shadow this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Planned {
    /// Index into the frame's lamps.
    pub lamp: usize,
    /// 0 to 1, faded near the end of its turn.
    pub strength: f32,
    /// 1 or 6.
    pub faces: u32,
}

/// Hand the tier's map faces to the lamps nearest any of `eyes` (less their
/// priority), nearest first, until the next one does not fit. A lamp's shadow
/// fades out over the last `fade` metres before the distance at which it
/// would be dropped (the limit, or the first lamp left out), so the change of
/// hands is never seen.
pub fn plan(lamps: &[(u32, Lamp)], eyes: &[[f32; 3]], s: &Setup, out: &mut Vec<Planned>) {
    out.clear();
    // At most one lamp per face fits, and the first one left out sets the
    // fade distance. Score each lamp once, keeping only that sorted prefix
    // in the reusable output. Equal scores retain submission order.
    let limit = (s.faces as usize).saturating_add(1);
    for (lamp, (_, l)) in lamps.iter().enumerate() {
        let Some(shade) = l.shadow.filter(|h| h.strength > 0.0) else { continue };
        let faces = l.faces();
        if faces > s.faces {
            continue;
        }
        let far = eyes.iter().fold(f32::MAX, |best, e| {
            let d = [0, 1, 2].map(|k| l.light.position[k] - e[k]);
            best.min((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt())
        });
        let score = far - shade.priority;
        if score >= s.distance {
            continue;
        }
        if out.len() == limit {
            if score >= out[limit - 1].strength {
                continue;
            }
            out.pop();
        }
        let slot = out.partition_point(|p| p.strength <= score);
        // The score, until the cut is known.
        out.insert(slot, Planned { lamp, strength: score, faces });
    }
    let mut left = s.faces;
    let mut cut = s.distance;
    for (i, p) in out.iter().enumerate() {
        if p.faces > left {
            cut = p.strength;
            out.truncate(i);
            break;
        }
        left -= p.faces;
    }
    for p in out.iter_mut() {
        let own = lamps[p.lamp].1.shadow.map_or(0.0, |h| h.strength.clamp(0.0, 1.0));
        p.strength = ((cut - p.strength) / s.fade).clamp(0.0, 1.0) * own * s.strength;
    }
    out.retain(|p| p.strength > 0.0);
}

/// Right, up and forward of map face `face` of a lamp (unit, right-handed:
/// right x up points back at the lamp). shaders/lamp_shadows.wgsl picks the
/// same six for a round lamp.
pub fn face_axes(l: &Lamp, face: u32) -> [[f32; 3]; 3] {
    let (fwd, up) = if l.faces() == 1 {
        let d = l.axis();
        (d, spot_up(d))
    } else {
        let mut f = [0.0; 3];
        f[(face / 2).min(2) as usize] = if face.is_multiple_of(2) { 1.0 } else { -1.0 };
        (f, if face / 2 == 1 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] })
    };
    [cross(fwd, up), up, fwd]
}

/// The up axis of a spot's map: world up, squared to the beam.
fn spot_up(d: [f32; 3]) -> [f32; 3] {
    let about = if d[1].abs() > 0.99 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    normalize(cross(normalize(cross(d, about)), d))
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The map's near plane for a lamp (its far plane is the lamp's range).
fn near(l: &Lamp) -> f32 {
    let n = l.shadow.map_or(0.05, |h| h.near);
    n.clamp(0.005, (l.light.range * 0.5).max(0.005))
}

/// View-projection of one map face: conventional depth (0 at the near plane,
/// 1 at the lamp's range), as the sun's map has it.
pub fn face_view_proj(l: &Lamp, face: u32, s: &Setup) -> Mat4 {
    let [right, up, fwd] = face_axes(l, face);
    let (n, f) = (near(l), l.light.range);
    let zoom = s.zoom(l.edge_deg().filter(|d| *d <= MAX_SPOT_DEG));
    let (a, b) = (f / (f - n), n * f / (f - n));
    let p = l.light.position;
    let along = |v: [f32; 3]| v[0] * p[0] + v[1] * p[1] + v[2] * p[2];
    let row = |v: [f32; 3], k: f32, w: f32| [v[0] * k, v[1] * k, v[2] * k, w - along(v) * k];
    let rows = [row(right, zoom, 0.0), row(up, zoom, 0.0), row(fwd, a, -b), row(fwd, 1.0, 0.0)];
    let mut m = [0.0; 16];
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            m[c * 4 + r] = *v;
        }
    }
    m
}

/// Add a planned shadow to a lamp's record ([`super::write_lamp`]): the map's
/// up axis and zoom, strength, near plane, faces and their layers.
pub fn write_shadow(out: &mut [f32; LAMP_WORDS], l: &Lamp, p: &Planned, layers: &[u32], s: &Setup) {
    if layers.iter().all(|&layer| layer == NO_MAP) {
        out[12] = 0.0;
        return;
    }
    let up = face_axes(l, 0)[1];
    out[8..12].copy_from_slice(&[up[0], up[1], up[2], s.zoom(l.edge_deg().filter(|d| *d <= MAX_SPOT_DEG))]);
    out[12..15].copy_from_slice(&[p.strength, near(l), p.faces as f32]);
    for (o, layer) in out[16..22].iter_mut().zip(layers) {
        *o = if *layer == NO_MAP { -1.0 } else { *layer as f32 };
    }
}

/// The list's header words: texel, softness, bias, normal offset, wide filter
/// and the lamps' highlight strength.
pub fn write_head(out: &mut [f32; super::HEAD_WORDS], s: Option<&Setup>, shine: f32) {
    *out = [0.0; super::HEAD_WORDS];
    if let Some(s) = s {
        out[..5].copy_from_slice(&[1.0 / s.res as f32, s.softness, s.bias, s.normal_offset, if s.res > 512 { 1.0 } else { 0.0 }]);
    }
    out[5] = shine;
}

// ---- what a face sees, and whether it changed -------------------------------

/// Fold `w` into the running hash `h`.
#[inline]
pub fn mix(h: u64, w: u64) -> u64 {
    (h ^ w).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)
}

/// Fold the bits of `words` into `h`.
#[inline]
pub fn mix_words(mut h: u64, words: &[f32]) -> u64 {
    let (pairs, rest) = words.as_chunks::<2>();
    for [a, b] in pairs {
        h = mix(h, u64::from(a.to_bits()) | u64::from(b.to_bits()) << 32);
    }
    rest.iter().fold(h, |h, w| mix(h, u64::from(w.to_bits())))
}

/// One thing that may cast: its bounding ball `[x, y, z, radius]` and a hash
/// of all its picture in a map depends on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caster {
    pub ball: [f32; 4],
    pub hash: u64,
}

impl Caster {
    /// Casts nothing (a ground plane, an unlit glow).
    pub const NONE: Self = Self { ball: [0.0, 0.0, 0.0, -1.0], hash: 0 };
}

/// One map face as this frame draws it.
#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub layer: u32,
    pub planes: Planes,
    /// The lamp's own ball: what lies outside it casts nothing it can show.
    pub ball: [f32; 4],
}

impl Face {
    pub fn new(layer: u32, vp: &Mat4, ball: [f32; 4]) -> Self {
        Self { layer, planes: planes(vp), ball }
    }

    /// Does `c` cast into this face?
    #[inline]
    pub fn sees(&self, c: &Caster) -> bool {
        c.ball[3] >= 0.0 && touch(self.ball, c.ball) && inside(&self.planes, [c.ball[0], c.ball[1], c.ball[2]], c.ball[3])
    }

    /// The face's content as one number: it changes when anything in it moves,
    /// appears or goes, in whatever order the casters come.
    pub fn content(&self, vp: &Mat4, casters: &[Caster]) -> u64 {
        self.caster_hash(mix_words(1, vp), casters).0 | 1
    }

    // An empty face needs no clear pass. Track occupancy separately from the
    // sum, since zero is a valid hash and two wrapping hashes can cancel.
    fn caster_hash(&self, seed: u64, casters: &[Caster]) -> (u64, u64) {
        casters.iter().filter(|c| self.sees(c)).fold((seed, 0), |(h, n), c| (h.wrapping_add(c.hash), n + 1))
    }
}

/// Do two balls touch?
#[inline]
pub fn touch(a: [f32; 4], b: [f32; 4]) -> bool {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let r = a[3] + b[3];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2] <= r * r
}

/// The ball round a box (`centre`, half extents `half`, both local) under the
/// affine rows `m` (three rows of four, as the instance words hold them).
pub fn box_ball(m: &[f32], centre: [f32; 3], half: [f32; 3]) -> [f32; 4] {
    let mut c = [0.0; 3];
    let mut axes = [[0.0; 3]; 3];
    for (r, row) in m.as_chunks::<4>().0.iter().take(3).enumerate() {
        c[r] = row[0] * centre[0] + row[1] * centre[1] + row[2] * centre[2] + row[3];
        for k in 0..3 {
            axes[k][r] = row[k] * half[k];
        }
    }
    // The furthest corner: four sign pairs, the rest mirror them.
    let mut far = 0.0f32;
    for (sy, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let v = [0, 1, 2].map(|i| axes[0][i] + sy * axes[1][i] + sz * axes[2][i]);
        far = far.max(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    }
    [c[0], c[1], c[2], far.sqrt()]
}

/// Runs of neighbouring casters a face sees, as `(first, count)` within
/// `casters`: each becomes one draw.
pub fn seen_runs(face: &Face, casters: &[Caster], mut draw: impl FnMut(u32, u32)) {
    let mut from: Option<u32> = None;
    for (i, c) in casters.iter().enumerate() {
        match (face.sees(c), from) {
            (true, None) => from = Some(i as u32),
            (false, Some(f)) => {
                draw(f, i as u32 - f);
                from = None;
            }
            _ => {}
        }
    }
    if let Some(f) = from {
        draw(f, casters.len() as u32 - f);
    }
}

/// What the map's layers hold from frame to frame.
#[derive(Debug, Default)]
pub struct Layers {
    list: Vec<Layer>,
    frame: u32,
}

#[derive(Debug, Clone, Copy, Default)]
struct Layer {
    /// The lamp face it was last given to.
    key: u64,
    /// The content last drawn into it (0: nothing yet).
    content: u64,
    /// The frame it was last given to anyone.
    used: u32,
}

impl Layers {
    /// Forget everything: the map was made anew with `n` layers.
    pub fn reset(&mut self, n: u32) {
        self.list.clear();
        self.list.resize(n as usize, Layer::default());
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// An idle array may stay cached only while the current tier can use
    /// that many maps at that resolution.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn fits_tier(&self, res: u32, tier: &TierPreset) -> bool {
        res <= tier.lamp_shadow_size && self.len() as u32 <= tier.lamp_shadow_faces && tier.max_point_lights > 0
    }

    /// Give each wanted face (`keys`, one per lamp face, the same number for
    /// the same still lamp) a layer: the one it had if it still holds it, else
    /// the one longest unused. A moving lamp's key changes every frame, so it
    /// only ever takes layers nobody wants. At most [`Layers::len`] keys.
    pub fn assign(&mut self, keys: &[u64], out: &mut Vec<u32>) {
        const NONE: u32 = u32::MAX;
        self.frame = self.frame.wrapping_add(1);
        let now = self.frame;
        out.clear();
        for &key in keys {
            let had = self.list.iter_mut().enumerate().find(|(_, l)| l.key == key && l.content != 0 && l.used != now);
            out.push(had.map_or(NONE, |(i, l)| {
                l.used = now;
                i as u32
            }));
        }
        for (o, &key) in out.iter_mut().zip(keys).filter(|(o, _)| **o == NONE) {
            let oldest = self.list.iter_mut().enumerate().filter(|(_, l)| l.used != now).max_by_key(|(_, l)| now.wrapping_sub(l.used));
            if let Some((i, l)) = oldest {
                *l = Layer { key, content: 0, used: now };
                *o = i as u32;
            }
        }
    }

    /// True when `layer` does not hold `content` yet; it is taken as drawn
    /// from now on.
    pub fn stale(&mut self, layer: u32, content: u64) -> bool {
        self.list.get_mut(layer as usize).is_some_and(|l| core::mem::replace(&mut l.content, content) != content)
    }
}

/// The key of a lamp's face for [`Layers::assign`].
pub fn face_key(l: &Lamp, face: u32) -> u64 {
    let c = l.cone.map_or([0.0; 4], |c| [c.direction[0], c.direction[1], c.direction[2], c.outer_deg]);
    let p = l.light.position;
    mix(mix_words(mix_words(7, &c), &[p[0], p[1], p[2], l.light.range]), u64::from(face))
}
