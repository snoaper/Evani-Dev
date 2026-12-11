// evani-block mod: feature = "sky-rain"
//! Rain in the Gothic Hand-Drawn art style (`sky-rain`, style `WK16`;
//! Evani.commons column 185): steady rain drawn as a pen draws it, by one
//! full-screen game pass after the opaque 3D. Cinematic Realism keeps the
//! asset's own streak mesh (sky.rs), exactly as before; this pass draws
//! nothing in any other style.
//!
//! What the reference shows, and how each part is made:
//! - **Streaks in depth.** Fine pale strokes, all leaning a little the same
//!   way, from a few long ones close by to a dense fine hatching against the
//!   dark distance. The pass lays [`LAYERS`] sheets of strokes on cylinders
//!   round the eye, from [`NEAR`] to [`FAR`] metres out, spaced evenly in
//!   the log of the distance. Each sheet is a grid in metres (strokes
//!   [`SPACING`] apart, each [`LENGTH`] long and [`WIDTH`] wide, falling at
//!   [`SPEED`]), so the farther sheets crowd together on screen by
//!   perspective alone. A sheet shows only in front of the scene (the depth
//!   buffer), so rain falls in front of a hill and never through it. A
//!   stroke finer than a pixel fades to its mean tone instead of flickering.
//! - **The rain's veil.** Beyond the sheets, the falling rain greys the far
//!   ground and hills ([`VEIL`]), as a curtain of rain does.
//! - **Wet, shining ground.** Ground that faces up catches the pale sky at a
//!   low angle ([`SHEEN`]), in broken patches, as wet earth and stone do;
//!   the normal comes from the depth buffer.
//! - **Rings where the drops land.** On water (the sheets a game names with
//!   [`RainWater`], such as a dirt road's puddles, found by [`water_sheets`])
//!   each drop leaves a ring, then a second inside it, widening and fading
//!   ([`RINGS`] per square metre per second, [`RING_SIZE`] across); on other
//!   ground near the eye a drop shows only as a brief pale fleck.
//!
//! [`RainPass`] is hosted by the procedural module whenever the asset is
//! compiled in, so a game in the Gothic style that lists the asset and places
//! it once gets the rain. Its CPU output in this
//! style is [`Output::Module`]: the pass draws it.
//!
//! Written fresh. The ideas are the usual ones in games: rain as layers of
//! streaks at fixed distances round the camera, occluded by the scene's
//! depth; ripples as rings that grow from random drop points in cells, two
//! per drop at offset times; the wet look as a grazing reflection on ground
//! that faces up.

use evani_core::ecs::World;
use evani_core::params::{ParamId, ParamRegistry};
use evani_core::plugin::{EngineModule, PluginContext, PluginError};
use evani_procedural::{Output, ProcScene, Registry};
use evani_render::game_pass::{self, GamePass, GamePasses, PassParam, Stage};

/// The asset's feature.
pub const FEATURE: &str = "sky-rain";
/// The pass; its live params are `procedural.rain.*`.
pub const PASS: &str = "procedural.rain";
/// The Gothic Hand-Drawn art style's id.
pub const GOTHIC: &str = "WK16";
/// The styles the rain builds natively: Cinematic Realism (the streak mesh,
/// sky.rs) and Gothic Hand-Drawn (this pass).
pub const STYLES: &[&str] = &[evani_procedural::style::REALISM, GOTHIC];

// The pass's defaults: the steady rain of the column's locked reference, seen
// from a standing eye, 60 degrees across, under an overcast sky.

/// How many sheets of strokes there are.
pub const LAYERS: f32 = 12.0;
/// The nearest and farthest sheets (m from the eye).
pub const NEAR: f32 = 3.0;
pub const FAR: f32 = 160.0;
/// The strokes' spacing across a sheet (m, at the asset's default `drops`).
pub const SPACING: f32 = 0.075;
/// A stroke's length and width (m): a drop's fall blurred over a frame.
pub const LENGTH: f32 = 0.45;
pub const WIDTH: f32 = 0.0028;
/// How fast the drops fall (m/s).
pub const SPEED: f32 = 9.0;
/// How strong the strokes are near and far (0 to 1).
pub const STRENGTH: f32 = 0.45;
pub const FAR_STRENGTH: f32 = 0.4;
/// The strokes' tone (linear): a pale cold grey, the sky's light caught in
/// the drops.
pub const STREAK: [f32; 3] = [0.78, 0.82, 0.9];
/// How much the rain greys the far distance, and how far it reaches (m:
/// ~63% at this distance).
pub const VEIL: f32 = 0.22;
pub const VEIL_REACH: f32 = 420.0;
/// The veil's tone (linear).
pub const VEIL_COLOR: [f32; 3] = [0.42, 0.45, 0.52];
/// The wet sheen on ground facing up (0: dry), its tone and how far out it
/// shows (m).
pub const SHEEN: f32 = 0.8;
pub const SHEEN_COLOR: [f32; 3] = [0.62, 0.67, 0.76];
pub const SHEEN_REACH: f32 = 70.0;
/// How much wetter (darker) the ground is (0: as drawn).
pub const DARKEN: f32 = 0.3;
/// Drops landing on water: rings per m² per second, a ring's widest radius
/// (m), its line's width (m) and how bright it is.
pub const RINGS: f32 = 9.0;
pub const RING_SIZE: f32 = 0.24;
pub const RING_WIDTH: f32 = 0.011;
pub const RING_LIGHT: f32 = 0.9;
/// The flecks where drops land on other ground: how bright, and how far out
/// they show (m).
pub const FLECKS: f32 = 0.45;
pub const FLECK_REACH: f32 = 14.0;
/// The most water sheets the pass reads.
pub const MAX_WATER: usize = 48;

/// One flat water sheet the rain rings: its middle (its level is the
/// middle's y), its half-sizes along its two axes and how far it is turned
/// (radians, about y).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sheet {
    pub at: [f32; 3],
    pub half: [f32; 2],
    pub turn: f32,
}

/// The water sheets in a game the rain rings (a world resource; a game
/// fills it from its water, as [`water_sheets`] finds it in a placed block).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RainWater {
    pub sheets: Vec<Sheet>,
}

/// A plain asset that lists Gothic Hand-Drawn too: in that style the pass
/// draws it ([`Output::Module`]); in every other the asset's own streaks.
pub struct Styled(pub evani_procedural::FnAsset);

impl evani_procedural::ProcAsset for Styled {
    fn info(&self) -> &evani_procedural::AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[evani_procedural::ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        STYLES
    }

    fn generate(&self, values: &evani_procedural::Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC {
            Output::Module
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

/// The flat water in a block's output, as sheets: every part whose triangles
/// all face straight up and whose paint is glossy (a surfaced part rougher
/// than 0.35 is ground, not water), split into its separate pools, each
/// measured along its own long axis. `at`, `yaw` (radians about y) and
/// `scale` place the block, as its placement does.
pub fn water_sheets(out: &Output, at: [f32; 3], yaw: f32, scale: f32) -> Vec<Sheet> {
    let Output::Parts(parts) = out else {
        return Vec::new();
    };
    let (s, c) = yaw.sin_cos();
    let place = |v: [f32; 3]| -> [f32; 3] {
        // The placement's turn about y, as the procedural module draws it.
        let (x, z) = (v[0] * scale, v[2] * scale);
        [
            at[0] + x * c + z * s,
            at[1] + v[1] * scale,
            at[2] - x * s + z * c,
        ]
    };
    let mut out_sheets = Vec::new();
    for p in parts {
        if p.surface.as_ref().is_some_and(|s| s.roughness > 0.35) {
            continue;
        }
        let m = &p.mesh;
        if m.indices.len() < 3 * 8 {
            continue;
        }
        let tri = |t: usize| -> [[f32; 3]; 3] {
            [0, 1, 2].map(|k| {
                let v = m.vertices[m.indices[t * 3 + k] as usize];
                [v[0], v[1], v[2]]
            })
        };
        let n = m.indices.len() / 3;
        let flat = (0..n).all(|t| {
            let [a, b, cc] = tri(t);
            let (u, v) = (
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                [cc[0] - a[0], cc[1] - a[1], cc[2] - a[2]],
            );
            let nn = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let l = (nn[0] * nn[0] + nn[1] * nn[1] + nn[2] * nn[2]).sqrt();
            l < 1e-12 || nn[1].abs() / l > 0.999
        });
        if !flat {
            continue;
        }
        // Pools: triangles at one level whose middles lie close together.
        let mut pools: Vec<(f32, Vec<[f32; 3]>)> = Vec::new();
        for t in 0..n {
            let v = tri(t);
            let mid = [
                (v[0][0] + v[1][0] + v[2][0]) / 3.0,
                v[0][1],
                (v[0][2] + v[1][2] + v[2][2]) / 3.0,
            ];
            let found = pools.iter_mut().find(|(y, pts)| {
                (y - mid[1]).abs() < 0.003 && {
                    let k = pts.len() as f32;
                    let (cx, cz) = pts
                        .iter()
                        .fold((0.0, 0.0), |a, q| (a.0 + q[0] / k, a.1 + q[2] / k));
                    (cx - mid[0]).hypot(cz - mid[2]) < 2.5
                }
            });
            match found {
                Some((_, pts)) => pts.extend(v),
                None => pools.push((mid[1], v.to_vec())),
            }
        }
        for (_, pts) in pools {
            if let Some(sh) = measure(&pts.iter().map(|v| place(*v)).collect::<Vec<_>>()) {
                out_sheets.push(sh);
            }
        }
    }
    out_sheets.truncate(MAX_WATER);
    out_sheets
}

/// One pool's sheet from its points: its middle, its long axis and the
/// half-sizes along both.
fn measure(pts: &[[f32; 3]]) -> Option<Sheet> {
    if pts.len() < 3 {
        return None;
    }
    let k = pts.len() as f32;
    let (cx, cy, cz) = pts.iter().fold((0.0, 0.0, 0.0), |a, p| {
        (a.0 + p[0] / k, a.1 + p[1] / k, a.2 + p[2] / k)
    });
    let (mut sxx, mut szz, mut sxz) = (0.0f32, 0.0f32, 0.0f32);
    for p in pts {
        let (dx, dz) = (p[0] - cx, p[2] - cz);
        sxx += dx * dx;
        szz += dz * dz;
        sxz += dx * dz;
    }
    let turn = 0.5 * (2.0 * sxz).atan2(sxx - szz);
    let (s, c) = turn.sin_cos();
    let (mut hu, mut hw) = (0.0f32, 0.0f32);
    for p in pts {
        let (dx, dz) = (p[0] - cx, p[2] - cz);
        hu = hu.max((dx * c + dz * s).abs());
        hw = hw.max((-dx * s + dz * c).abs());
    }
    (hu > 0.02 && hw > 0.02).then_some(Sheet {
        at: [cx, cy, cz],
        half: [hu, hw],
        turn,
    })
}

/// The data records the pass reads before the water sheets.
const HEADER: usize = 4;

const RAIN_WGSL: &str = "
fn rn_hash(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(0.1031, 0.1030));
    q += dot(q, q.yx + 33.33);
    return fract((q.x + q.y) * q.x);
}
fn rn_hash2(p: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(rn_hash(p), rn_hash(p + vec2<f32>(19.19, 7.31)));
}
fn rn_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(rn_hash(i), rn_hash(i + vec2<f32>(1.0, 0.0)), u.x), mix(rn_hash(i + vec2<f32>(0.0, 1.0)), rn_hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
fn rn_time() -> f32 {
    return select(frame.camera.w, data[2].y, data[2].x > 0.5);
}
// A soft line: 1 within `hw` of the centre, AA over `e`; a line thinner than
// its blur keeps its mean tone (width over blur), so far strokes fade.
fn rn_line(x: f32, hw: f32, e: f32) -> f32 {
    let w = max(hw, 0.5 * e);
    return (1.0 - smoothstep(w - 0.5 * e, w + 0.5 * e, x)) * min(hw / w, 1.0);
}
// One sheet of strokes on the cylinder `d` metres round the eye: how much
// stroke covers this pixel (0 to 1).
fn rn_sheet(ro: vec3<f32>, rd: vec3<f32>, d: f32, pix: f32, k: f32) -> f32 {
    let hz = length(rd.xz);
    if (hz < 0.04) { return 0.0; }
    let t = d / hz;
    let y = ro.y + rd.y * t;
    // Metres along the sheet: across (round the eye) and down (falling).
    let spacing = param_spacing() * data[0].y;
    let v = y + param_speed() * rn_time() + k * 7.13;
    var u = atan2(rd.x, rd.z) * d + data[0].z * y + k * 3.7;
    let col = floor(u / spacing);
    let cell_h = param_length() * 2.6;
    let jit = rn_hash(vec2<f32>(col, k * 11.0));
    let row = floor(v / cell_h + jit);
    let r = rn_hash2(vec2<f32>(col, row + k * 101.0));
    // Not every cell holds a drop.
    if (r.y > 0.72) { return 0.0; }
    let cx = (col + 0.2 + 0.6 * r.x) * spacing;
    let fy = fract(v / cell_h + jit) - 0.15 - 0.3 * r.y;
    let len = param_length() / cell_h;
    // Along the stroke: tapered at both ends.
    let along = clamp(fy / len, 0.0, 1.0);
    let taper = smoothstep(0.0, 0.25, along) * (1.0 - smoothstep(0.6, 1.0, along)) * step(0.0, fy) * step(fy, len);
    let blur = d * pix * hz;
    let w = param_width() * (0.7 + 0.6 * r.x);
    return rn_line(abs(u - cx), 0.5 * w, blur) * taper;
}
// The rings and flecks: drops landing in cells of `cell` metres at a ground
// point `p` (plan x, z), each lasting one period; `ring` 1 on water.
fn rn_drops(p: vec2<f32>, ring: f32, pix_m: f32) -> f32 {
    let cell = 1.0 / sqrt(max(param_rings(), 0.1));
    let base = floor(p / cell);
    var lit = 0.0;
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let c = base + vec2<f32>(f32(i), f32(j));
            let h = rn_hash2(c + vec2<f32>(3.3, 8.8));
            let centre = (c + 0.15 + 0.7 * h) * cell;
            // Each cell's drop lands once a second, at its own moment.
            let age = fract(rn_time() + rn_hash(c + vec2<f32>(5.1, 1.7)));
            let dist = length(p - centre);
            if (ring > 0.5) {
                let rmax = param_ring_size() * (0.7 + 0.6 * h.y);
                let fade = 1.0 - age;
                let e = max(pix_m, 1e-4);
                let r1 = rn_line(abs(dist - rmax * age), 0.5 * param_ring_width(), e);
                let r2 = rn_line(abs(dist - 0.55 * rmax * age), 0.4 * param_ring_width(), e) * smoothstep(0.1, 0.3, age);
                let dot = (1.0 - smoothstep(0.004, 0.004 + e, dist)) * (1.0 - smoothstep(0.0, 0.12, age));
                lit = max(lit, max(r1, 0.7 * r2) * fade * fade + dot);
            } else {
                let fl = (1.0 - smoothstep(0.006, 0.006 + max(pix_m, 1e-4), dist)) * (1.0 - smoothstep(0.0, 0.18, age));
                lit = max(lit, fl);
            }
        }
    }
    return clamp(lit, 0.0, 1.0);
}
// The water sheet under a ground point, if any: 1 inside a pool at its level.
fn rn_on_water(p: vec3<f32>) -> f32 {
    let n = i32(data[2].z);
    for (var i = 0; i < n; i++) {
        let a = data[4 + 2 * i];
        let b = data[5 + 2 * i];
        if (abs(p.y - a.y) > 0.008) { continue; }
        let d = p.xz - a.xz;
        let cs = vec2<f32>(cos(a.w), sin(a.w));
        let q = vec2<f32>(d.x * cs.x + d.y * cs.y, -d.x * cs.y + d.y * cs.x) / max(b.xy * 0.95, vec2<f32>(1e-3));
        if (dot(q, q) < 1.0) { return 1.0; }
    }
    return 0.0;
}

fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let here = textureSampleLevel(scene, samp, uv, 0.0);
    let head = data[0];
    if (head.x < 0.5) { return here; }
    let ro = frame.camera.xyz;
    let rd = view_ray(uv);
    let pix = max(length(view_ray(uv + vec2<f32>(0.0, frame.size.w)) - rd), 1e-6);
    let dz = textureLoad(depth, vec2<i32>(px), 0);
    var lim = 1e12;
    var col = here.rgb;
    let tint = data[1].rgb;
    if (dz > 0.0) {
        let p = world_at(uv, dz);
        lim = length(p - ro);
        // The ground's normal from the depth beside this pixel.
        let px1 = vec2<i32>(px) + vec2<i32>(1, 0);
        let py1 = vec2<i32>(px) + vec2<i32>(0, 1);
        let ux = uv + vec2<f32>(frame.size.z, 0.0);
        let uy = uv + vec2<f32>(0.0, frame.size.w);
        let pxw = world_at(ux, textureLoad(depth, px1, 0));
        let pyw = world_at(uy, textureLoad(depth, py1, 0));
        var nrm = normalize(cross(pyw - p, pxw - p));
        if (dot(nrm, -rd) < 0.0) { nrm = -nrm; }
        let up = clamp(nrm.y, 0.0, 1.0);
        let pix_m = lim * pix;
        // Wet ground: darker, and shining where it faces up toward a low view.
        let wet_far = 1.0 - smoothstep(0.5 * param_sheen_reach(), param_sheen_reach(), lim);
        col *= 1.0 - param_darken() * up * wet_far;
        let fres = pow(1.0 - clamp(dot(nrm, -rd), 0.0, 1.0), 4.0);
        let patches = smoothstep(0.35, 0.75, rn_noise(p.xz * 0.9) * 0.7 + rn_noise(p.xz * 4.3) * 0.3);
        let water = rn_on_water(p);
        let sheen = param_sheen() * pow(up, 6.0) * fres * mix(patches, 1.0, water) * wet_far;
        col = mix(col, param_sheen_color(), clamp(sheen, 0.0, 0.85));
        // Drops landing: rings on water, flecks on ground near the eye.
        if (up > 0.8 && lim < 40.0) {
            if (water > 0.5) {
                let r = rn_drops(p.xz, 1.0, pix_m);
                col = mix(col, param_streak() * 1.15, param_ring_light() * r * (1.0 - smoothstep(20.0, 40.0, lim)));
            } else if (lim < param_fleck_reach()) {
                let f = rn_drops(p.xz * 1.7 + vec2<f32>(9.0, 4.0), 0.0, pix_m * 1.7);
                col = mix(col, param_streak(), param_flecks() * f * (1.0 - smoothstep(0.5 * param_fleck_reach(), param_fleck_reach(), lim)));
            }
        }
    }
    // The veil of rain in the distance.
    let veil = param_veil() * (1.0 - exp(-min(lim, 1e5) / max(param_veil_reach(), 1.0)));
    col = mix(col, param_veil_color() * tint * 2.0, veil);
    // The sheets of strokes, the farthest first, each only in front of the scene.
    let n = i32(clamp(param_layers(), 1.0, 16.0));
    let near = max(param_near(), 0.2);
    let far = max(param_far(), near * 1.01);
    for (var i = n - 1; i >= 0; i--) {
        let k = f32(i);
        let f = select(k / f32(n - 1), 0.0, n == 1);
        let d = near * pow(far / near, f) * (0.9 + 0.2 * rn_hash(vec2<f32>(k, 4.0)));
        if (d >= lim) { continue; }
        let s = rn_sheet(ro, rd, d, pix, k);
        if (s <= 0.0) { continue; }
        let strength = mix(param_strength(), param_far_strength(), f);
        let tone = max(param_streak() * tint * 2.6, col * 1.3 + vec3<f32>(0.02));
        col = mix(col, tone, s * strength);
    }
    return vec4<f32>(col, here.a);
}
";

/// Draws the placed rain in the Gothic style (hosted by the procedural
/// module whenever the asset is compiled in).
#[derive(Debug, Default)]
pub struct RainPass {
    /// Whether the pass is in (a build or app without the render module has
    /// none, and nothing is drawn).
    ready: bool,
    /// The rain's own params (only their changes remake the data).
    ids: Vec<ParamId>,
    /// The param revision, placed, Gothic, the held clock and the water the
    /// data was made for.
    made_at: Option<(u64, bool, bool, Option<f64>, usize)>,
}

impl RainPass {
    pub fn new() -> Self {
        Self::default()
    }
}

/// The pass's data for rain placed (`on`) in the Gothic style, held at
/// `held` seconds or falling with the frame's clock, and the water it rings.
fn data(world: &World, on: bool, held: Option<f64>) -> Vec<[f32; 4]> {
    let mut d = vec![[0.0; 4]; HEADER];
    if let (true, Some(registry), Some(reg)) = (
        on,
        world.try_res::<Registry>(),
        world.try_res::<ParamRegistry>(),
    ) && registry.is_on(&reg, FEATURE)
        && let Some((v, _)) = registry.values(&reg, FEATURE)
    {
        // `drops` (400 at the default) sets how close the strokes stand.
        let spread = (400.0 / v.f("drops").max(20.0)).sqrt();
        let c = v.color("color");
        d[0] = [1.0, spread, v.f("slant").clamp(0.0, 1.0) * 0.4, 0.0];
        d[1] = [c[0], c[1], c[2], 0.0];
        let water: Vec<Sheet> = world
            .try_res::<RainWater>()
            .map(|w| w.sheets.clone())
            .unwrap_or_default();
        let n = water.len().min(MAX_WATER);
        d[2] = [
            if held.is_some() { 1.0 } else { 0.0 },
            held.unwrap_or(0.0) as f32,
            n as f32,
            0.0,
        ];
        for s in water.iter().take(n) {
            d.push([s.at[0], s.at[1], s.at[2], s.turn]);
            d.push([s.half[0], s.half[1], 0.0, 0.0]);
        }
    }
    d
}

impl EngineModule for RainPass {
    fn id(&self) -> &'static str {
        "evani.module.procedural.rain"
    }

    fn label(&self) -> &'static str {
        "procedural-rain"
    }

    fn build(&mut self, ctx: &mut PluginContext) -> Result<(), PluginError> {
        if ctx.world.try_res::<GamePasses>().is_none() {
            return Ok(());
        }
        game_pass::add(
            ctx,
            GamePass::fullscreen(PASS, RAIN_WGSL)
                .at(Stage::AfterOpaque)
                .reads("scene", "hdr")
                .reads_depth("depth")
                .param(
                    PassParam::f32("layers", LAYERS, 1.0, 16.0)
                        .describe("How many sheets of strokes the rain is drawn in, near to far"),
                )
                .param(
                    PassParam::f32("near", NEAR, 0.2, 20.0)
                        .describe("The nearest sheet of strokes (m from the eye)"),
                )
                .param(
                    PassParam::f32("far", FAR, 5.0, 2000.0)
                        .describe("The farthest sheet of strokes (m from the eye)"),
                )
                .param(
                    PassParam::f32("spacing", SPACING, 0.02, 2.0)
                        .describe("How far apart the strokes stand across a sheet (m)"),
                )
                .param(
                    PassParam::f32("length", LENGTH, 0.05, 3.0)
                        .describe("A stroke's length (m): a drop's fall blurred over a frame"),
                )
                .param(
                    PassParam::f32("width", WIDTH, 0.0005, 0.05).describe("A stroke's width (m)"),
                )
                .param(
                    PassParam::f32("speed", SPEED, 0.0, 30.0)
                        .describe("How fast the drops fall (m/s)"),
                )
                .param(
                    PassParam::f32("strength", STRENGTH, 0.0, 1.0)
                        .describe("How strong the nearest strokes are"),
                )
                .param(
                    PassParam::f32("far_strength", FAR_STRENGTH, 0.0, 1.0)
                        .describe("How strong the farthest strokes are"),
                )
                .param(PassParam::color("streak", STREAK).describe("The strokes' tone (linear)"))
                .param(
                    PassParam::f32("veil", VEIL, 0.0, 1.0)
                        .describe("How much the rain greys the far distance"),
                )
                .param(
                    PassParam::f32("veil_reach", VEIL_REACH, 10.0, 20000.0)
                        .describe("How far the rain's veil reaches (m: about 63% there)"),
                )
                .param(
                    PassParam::color("veil_color", VEIL_COLOR).describe("The veil's tone (linear)"),
                )
                .param(
                    PassParam::f32("sheen", SHEEN, 0.0, 2.0).describe(
                        "How much the wet ground facing up shines at a low view (0: dry)",
                    ),
                )
                .param(
                    PassParam::color("sheen_color", SHEEN_COLOR)
                        .describe("The wet sheen's tone (linear): the sky caught in the wet"),
                )
                .param(
                    PassParam::f32("sheen_reach", SHEEN_REACH, 5.0, 2000.0)
                        .describe("How far out the wet sheen and darkening show (m)"),
                )
                .param(
                    PassParam::f32("darken", DARKEN, 0.0, 0.6)
                        .describe("How much darker the wet ground is"),
                )
                .param(
                    PassParam::f32("rings", RINGS, 0.5, 100.0)
                        .describe("Drops landing: per m² per second"),
                )
                .param(
                    PassParam::f32("ring_size", RING_SIZE, 0.02, 1.0)
                        .describe("How wide a drop's ring grows on water (m)"),
                )
                .param(
                    PassParam::f32("ring_width", RING_WIDTH, 0.0005, 0.05)
                        .describe("A ring's line width (m)"),
                )
                .param(
                    PassParam::f32("ring_light", RING_LIGHT, 0.0, 1.0)
                        .describe("How bright the rings are"),
                )
                .param(
                    PassParam::f32("flecks", FLECKS, 0.0, 1.0)
                        .describe("How bright the flecks are where drops land on other ground"),
                )
                .param(
                    PassParam::f32("fleck_reach", FLECK_REACH, 1.0, 60.0)
                        .describe("How far out the flecks show (m)"),
                ),
        )?;
        if ctx.world.try_res::<RainWater>().is_none() {
            ctx.world.insert_resource(RainWater::default());
        }
        self.ready = true;
        Ok(())
    }

    fn frame(&mut self, world: &mut World) {
        if !self.ready {
            return;
        }
        if self.ids.is_empty()
            && let (Some(registry), Some(reg)) = (
                world.try_res::<Registry>(),
                world.try_res::<ParamRegistry>(),
            )
        {
            self.ids = registry
                .param_names(FEATURE)
                .iter()
                .filter_map(|n| reg.id(n))
                .collect();
        }
        // A held clock stands the drops still; else they fall with time.
        let held = crate::clock::held(world);
        let water = world
            .try_res::<RainWater>()
            .map_or(0, |w| w.sheets.len() + 1);
        let (rev, changed, on, gothic) = {
            let Some(scene) = world.try_res::<ProcScene>() else {
                return;
            };
            let reg = world.res::<ParamRegistry>();
            let on = scene.placements.iter().any(|p| p.feature == FEATURE);
            let changed = self
                .made_at
                .is_none_or(|(r, _, _, _, _)| reg.any_changed_since(&self.ids, r));
            (reg.revision(), changed, on, scene.style == GOTHIC)
        };
        if changed
            || self
                .made_at
                .is_none_or(|(_, o, g, h, w)| o != on || g != gothic || h != held || w != water)
        {
            let d = data(world, on && gothic, held);
            if let Some(mut gp) = world.try_res_mut::<GamePasses>()
                && let Some(slot) = gp.data_mut(PASS)
            {
                slot.clone_from(&d);
            }
            self.made_at = Some((rev, on, gothic, held, water));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_procedural::Part;
    use evani_procedural::geo::Mesh;

    fn app() -> evani_core::App {
        let mut a = evani_core::App::new("t")
            .with_module(evani_render::RenderModule::new())
            .with_module(crate::module());
        a.start();
        a
    }

    /// The gate for game passes: the pass is accepted and its whole WGSL
    /// module compiles.
    #[test]
    fn the_rain_pass_checks_clean() {
        let a = app();
        let n = game_pass::check(&a.world);
        assert!(matches!(n, Ok(k) if k >= 1), "{n:?}");
        assert!(a.world.res::<GamePasses>().pass(PASS).is_some());
    }

    /// Realism keeps the streak mesh exactly; Gothic is drawn by the pass;
    /// any other style falls back to Realism.
    #[test]
    fn each_style_draws_as_it_should() {
        let lib = crate::registry();
        let a = app();
        let p = a.world.res::<ParamRegistry>();
        let Some(real) = lib.generate(&p, FEATURE, evani_procedural::REALISM) else {
            panic!("no realism")
        };
        let Some(goth) = lib.generate(&p, FEATURE, GOTHIC) else {
            panic!("no gothic")
        };
        let Some(other) = lib.generate(&p, FEATURE, "WK08") else {
            panic!("no fallback")
        };
        assert!(real.output.is_valid() && real.output.triangles() > 0 && !real.fallback);
        assert_eq!(goth.output, Output::Module);
        assert!(!goth.fallback && goth.style == GOTHIC);
        assert!(other.fallback && other.output == real.output);
    }

    /// Placed in the Gothic style the pass gets the rain's numbers and the
    /// water; not placed, or in another style, nothing.
    #[test]
    fn the_pass_draws_only_placed_gothic_rain() {
        let mut a = app();
        assert!(data(&a.world, false, None).iter().all(|r| *r == [0.0; 4]));
        a.world.insert_resource(RainWater {
            sheets: vec![Sheet {
                at: [1.0, 0.1, -2.0],
                half: [0.6, 1.2],
                turn: 0.1,
            }],
        });
        let d = data(&a.world, true, Some(3.0));
        assert_eq!(d[0][0], 1.0);
        assert!(
            (d[0][1] - 1.0).abs() < 1e-5,
            "the default drops: the default spacing"
        );
        assert_eq!(d[2], [1.0, 3.0, 1.0, 0.0]);
        assert_eq!(d.len(), HEADER + 2);
        assert_eq!(d[HEADER], [1.0, 0.1, -2.0, 0.1]);
        assert!(RAIN_WGSL.contains("select(frame.camera.w, data[2].y, data[2].x > 0.5)"));
    }

    /// The water in a block's output: a flat glossy pool is found and
    /// measured along its long axis; sloped or rough parts are not water.
    #[test]
    fn water_sheets_finds_flat_glossy_pools() {
        let fan = |cx: f32, cz: f32, rx: f32, rz: f32, y: f32| -> Mesh {
            let mut m = Mesh::default();
            m.vertices.push([cx, y, cz, 0.0, 1.0, 0.0]);
            for i in 0..24 {
                let a = i as f32 / 24.0 * std::f32::consts::TAU;
                m.vertices
                    .push([cx + a.cos() * rx, y, cz + a.sin() * rz, 0.0, 1.0, 0.0]);
            }
            for i in 0..24u32 {
                m.indices.extend([0, 1 + (i + 1) % 24, 1 + i]);
            }
            m
        };
        let mut pools = fan(0.0, 0.0, 0.5, 1.2, 0.1);
        let far = fan(6.0, 3.0, 0.4, 0.4, 0.05);
        let base = pools.vertices.len() as u32;
        pools.vertices.extend(far.vertices);
        pools.indices.extend(far.indices.iter().map(|i| i + base));
        let mut slope = fan(0.0, 0.0, 1.0, 1.0, 0.0);
        slope.vertices[1][1] = 0.5;
        let out = Output::Parts(vec![Part::new(pools, [0.2; 3]), Part::new(slope, [0.3; 3])]);
        let s = water_sheets(&out, [10.0, 0.0, 0.0], 0.0, 1.0);
        assert_eq!(s.len(), 2, "{s:?}");
        assert!((s[0].at[0] - 10.0).abs() < 1e-3 && (s[0].at[1] - 0.1).abs() < 1e-5);
        let long = s[0].half[0].max(s[0].half[1]);
        let short = s[0].half[0].min(s[0].half[1]);
        assert!(
            (long - 1.2).abs() < 0.02 && (short - 0.5).abs() < 0.02,
            "{s:?}"
        );
        // Turned a quarter about y, the pool's middle turns with it.
        let t = water_sheets(&out, [0.0; 3], std::f32::consts::FRAC_PI_2, 1.0);
        assert!(
            t.iter()
                .any(|s| (s.at[0] - 3.0).abs() < 0.01 && (s.at[2] + 6.0).abs() < 0.01),
            "{t:?}"
        );
    }
}
