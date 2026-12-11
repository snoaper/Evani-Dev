// evani-block slot: oaktree 20
// evani-block feature: forest
// evani-block run: all(feature = "forest", not(feature = "fogstage"))
// evani-block draw: feature = "forest"
// The dense forest's scene (feature `forest`, Evani.commons column 99), in
// the pine trees scene's slot (it turns on `pinetree`).

//! The dense forest's scene (feature `forest`, Evani.commons column 99,
//! 2026-11-26): the procedural library's dense forest cluster
//! (`trees-dense-forest-clusters`) as a game shows it, from a player standing
//! inside it, under its locked reference picture's framing: the forest alone
//! (no undergrowth, no open sky), a standing eye (1.7 m), level, a 70 degree
//! view, the trunks filling the frame on every side from about 2 m to the
//! far stand fading into the haze; a mid-morning sun from behind and to the
//! left falling between the trunks onto the needle floor.
//!
//! Its block, Pine trees (`catalog/procedural/blocks.json`: "the mountain
//! forest is made of conifers, tree by tree", a scatter link), is laid over
//! the stand's floor by the engine's composition (`linked::assemble`) in its
//! folded version, never drawn here; a block this build lacks is reported,
//! never faked. It rides in the pine trees scene's slot (`forest` turns
//! `pinetree` on for its modules: the bark and foliage recipes).
//!
//! The stand point is found from the trees themselves: the trunk feet of
//! the Pine trees block (its wood at breast height, as the block draws it)
//! carried to every scattered copy, then the point near the middle farthest
//! from any trunk, so the nearest trunks stand about 2 m off as in the
//! reference; `forest_stand_x`/`_z` move it by hand (metres from that point).
//!
//! `kit.proc_field.forest_view`: 0 the reference view, 1 the near trunks and
//! their lowest boughs, 2 up into the crowns overhead, 3 a plan from
//! overhead (the layout, the stand marked).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::compose::{Instance, Options};
use evani_procedural::{Output, ProcScene, Registry};
use evani_procedural_lib::linked;
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The asset the scene shows.
pub const ASSET: &str = "trees-dense-forest-clusters";
/// The block its trees are.
const TREES: &str = "trees-pine-trees";

/// A 70 degree horizontal view at the reference's 1672:941, as a vertical
/// field of view (degrees).
const FOV_Y: f32 = 43.02;

/// The player's eye over the floor (m).
const EYE: f32 = 1.7;

/// The floor round the stand beyond the cluster, a flat dark litter brown
/// (linear), so nothing pale shows past its rim.
const OUTSIDE: [f32; 4] = [0.06, 0.03, 0.014, 1.0];

/// The haze the far stand fades into (linear): the reference's soft,
/// sunlit grey-brown between the far trunks.
const HAZE: [f32; 3] = [0.105, 0.098, 0.074];

#[derive(Debug, Clone, Copy)]
pub struct Forest {
    view: F32Param,
    stand_x: F32Param,
    stand_z: F32Param,
    heading: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    haze_near: F32Param,
    haze_far: F32Param,
    /// The light the scene was last set up for (NaN: not yet).
    lit_for: [f32; 6],
    /// Whether the stand and its trees are placed.
    placed: bool,
    /// Frames to wait before placing, so the library's params settle first.
    wait: u32,
    /// The stand point the trees leave (x, z; before the hand offset).
    clear: [f32; 2],
    /// The heading of the most open view from it (degrees from -z towards
    /// +x; `forest_heading` turns from it).
    auto_heading: f32,
    /// The floor's height there (m).
    ground: f32,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(&format!("kit.proc_field.forest_{name}"), v)
            .range(lo, hi)
            .describe(what)
    };
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the reference view (a player standing inside the forest), 1 the near trunks and their lowest boughs, 2 up into the crowns overhead, 3 a plan from overhead (the layout)").step(1.0))?;
    let stand_x = kit.param_f32(p("stand_x", 0.0, -20.0, 20.0, "The stand moved by hand along x from the clearest point near the middle (m)"))?;
    let stand_z = kit.param_f32(p("stand_z", 0.0, -20.0, 20.0, "The stand moved by hand along z from the clearest point near the middle (m)"))?;
    let heading = kit.param_f32(p("heading", 0.0, -180.0, 180.0, "The player's heading turned from the most open view's (degrees; positive: to the right)"))?;
    let sun_az = kit.param_f32(p("sun_az", -150.0, -180.0, 180.0, "The sun's bearing from the player's heading (degrees; negative: from the left, beyond 90 from behind)"))?;
    let sun_el = kit.param_f32(p("sun_el", 34.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", 1.0, 0.05, 4.0, "The picture's exposure"))?;
    let haze_near = kit.param_f32(p("haze_near", 4.0, 0.0, 200.0, "Where the haze between the trunks starts (m)"))?;
    let haze_far = kit.param_f32(p("haze_far", 55.0, 1.0, 2000.0, "Where the far stand is all haze (m)"))?;
    kit.resource(Forest {
        view,
        stand_x,
        stand_z,
        heading,
        sun_az,
        sun_el,
        exposure,
        haze_near,
        haze_far,
        lit_for: [f32::NAN; 6],
        placed: false,
        wait: 3,
        clear: [0.0; 2],
        auto_heading: 0.0,
        ground: 0.0,
    });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg
            .value(id)
            .and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera at `eye` looking `pitch` degrees up on heading `yaw` (degrees
/// from -z towards +x), a vertical field of view `fov`.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), p.sin(), -y.cos() * p.cos()];
    CameraPose {
        eye,
        target: [
            eye[0] + d[0] * 100.0,
            eye[1] + d[1] * 100.0,
            eye[2] + d[2] * 100.0,
        ],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

/// The trunk feet of one copy of the Pine trees block, from its own wood:
/// the wood's points at breast height (1.2 to 1.5 m), gathered into heaps
/// a trunk's width apart, the three biggest heaps' middles (x, z). Empty
/// when the block draws no wood here.
pub fn trunk_feet(out: &Output) -> Vec<[f32; 2]> {
    let Output::Parts(ps) = out else { return Vec::new() };
    let Some(wood) = ps.first() else { return Vec::new() };
    let mut heaps: Vec<([f32; 2], usize)> = Vec::new();
    for v in &wood.mesh.vertices {
        if v[1] < 1.2 || v[1] > 1.5 {
            continue;
        }
        let near = heaps.iter_mut().find(|(c, n)| {
            let (cx, cz) = (c[0] / *n as f32, c[1] / *n as f32);
            (v[0] - cx).powi(2) + (v[2] - cz).powi(2) < 0.5 * 0.5
        });
        match near {
            Some((c, n)) => {
                c[0] += v[0];
                c[1] += v[2];
                *n += 1;
            }
            None => heaps.push(([v[0], v[2]], 1)),
        }
    }
    heaps.sort_by(|a, b| b.1.cmp(&a.1));
    heaps
        .iter()
        .take(3)
        .map(|(c, n)| [c[0] / *n as f32, c[1] / *n as f32])
        .collect()
}

/// Every trunk of the scattered copies: each copy's trunk feet turned by its
/// yaw (as the module turns it, about +y), scaled and moved to its spot.
pub fn trunks(feet: &[[f32; 2]], copies: &[Instance]) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(feet.len() * copies.len());
    for i in copies {
        let (sy, cy) = i.yaw.sin_cos();
        for f in feet {
            let (x, z) = (f[0] * cy + f[1] * sy, -f[0] * sy + f[1] * cy);
            out.push([
                i.position[0] + x * i.scale,
                i.position[2] + z * i.scale,
            ]);
        }
    }
    out
}

/// What stands at eye height, seen from above: a grid of [`Sight::CELL`]
/// cells over the stand, each one filled where a copy's wood or needles
/// pass through the band from [`Sight::LO`] to [`Sight::HI`] over the floor,
/// or a trunk stands.
#[derive(Debug, Clone)]
pub struct Sight {
    half: f32,
    n: usize,
    full: Vec<bool>,
}

impl Sight {
    /// The grid's cell (m).
    pub const CELL: f32 = 0.3;
    /// The eye band (m over the floor): from the knees to over the head.
    pub const LO: f32 = 0.9;
    pub const HI: f32 = 2.6;
    /// The nearest a trunk or bough in the view may stand (m).
    pub const NEAREST: f32 = 1.8;

    /// The grid over a stand of radius `r` (a margin round it).
    pub fn new(r: f32) -> Self {
        let half = r + 6.0;
        let n = ((2.0 * half / Self::CELL).ceil() as usize).max(1);
        Self { half, n, full: vec![false; n * n] }
    }

    fn cell(&self, x: f32, z: f32) -> Option<usize> {
        let i = ((x + self.half) / Self::CELL).floor();
        let j = ((z + self.half) / Self::CELL).floor();
        if i < 0.0 || j < 0.0 || i >= self.n as f32 || j >= self.n as f32 {
            return None;
        }
        Some(j as usize * self.n + i as usize)
    }

    /// Fill the cell at (x, z).
    pub fn fill(&mut self, x: f32, z: f32) {
        if let Some(k) = self.cell(x, z) {
            self.full[k] = true;
        }
    }

    /// Whether (x, z) is filled (outside the grid: open).
    pub fn full_at(&self, x: f32, z: f32) -> bool {
        self.cell(x, z).is_some_and(|k| self.full[k])
    }

    /// Fill what every copy holds at eye height: `points` are one copy's
    /// mesh points (x, y, z, the block's own frame), each copy turned by its
    /// yaw, scaled and moved as the module draws it.
    pub fn add_copies(&mut self, points: &[[f32; 3]], copies: &[Instance]) {
        for i in copies {
            let (sy, cy) = i.yaw.sin_cos();
            for p in points {
                let y = p[1] * i.scale;
                if !(Self::LO..=Self::HI).contains(&y) {
                    continue;
                }
                let (x, z) = (p[0] * cy + p[2] * sy, -p[0] * sy + p[2] * cy);
                self.fill(i.position[0] + x * i.scale, i.position[2] + z * i.scale);
            }
        }
    }

    /// How far a ray from (x, z) on heading `yaw` (radians from -z towards
    /// +x) runs open, up to `max` m.
    pub fn open(&self, x: f32, z: f32, yaw: f32, max: f32) -> f32 {
        let (dx, dz) = (yaw.sin(), -yaw.cos());
        let step = Self::CELL * 0.8;
        let mut d = step;
        while d < max {
            if self.full_at(x + dx * d, z + dz * d) {
                return d;
            }
            d += step;
        }
        max
    }

    /// The most open view within `reach` m of the middle: a stand point
    /// with open ground round the eye and a heading whose 70 degree view
    /// runs furthest before it meets a bough or a trunk (each of nine rays
    /// counted by the log of its open run, so a clear foreground and depth
    /// beyond it both count). The stand, the heading (degrees from -z
    /// towards +x) and the score.
    pub fn best_view(&self, reach: f32) -> ([f32; 2], f32, f32) {
        let mut best = ([0.0, 0.0], 0.0, f32::MIN);
        let n = reach.round() as i32;
        for j in -n..=n {
            for i in -n..=n {
                let (x, z) = (i as f32, j as f32);
                if x * x + z * z > reach * reach {
                    continue;
                }
                // Room round the eye: nothing within 0.9 m.
                let crowded = (0..8).any(|k| {
                    let a = k as f32 * std::f32::consts::FRAC_PI_4;
                    self.open(x, z, a, 0.9) < 0.9
                }) || self.full_at(x, z);
                if crowded {
                    continue;
                }
                for h in 0..24 {
                    let yaw = (h as f32 * 15.0).to_radians();
                    let runs: Vec<f32> = (0..9)
                        .map(|r| {
                            let a = yaw + ((r as f32 - 4.0) * 35.0 / 4.0).to_radians();
                            self.open(x, z, a, 40.0)
                        })
                        .collect();
                    // The nearest trunk or bough in view stands about 2 m off,
                    // as in the reference.
                    if runs.iter().any(|d| *d < Self::NEAREST) {
                        continue;
                    }
                    let score: f32 = runs.iter().map(|d| d.ln_1p()).sum();
                    if score > best.2 {
                        best = ([x, z], h as f32 * 15.0, score);
                    }
                }
            }
        }
        best
    }
}

/// One copy's mesh points (every part's vertices, the block's own frame).
pub fn copy_points(out: &Output) -> Vec<[f32; 3]> {
    let Output::Parts(ps) = out else { return Vec::new() };
    ps.iter()
        .flat_map(|p| p.mesh.vertices.iter().map(|v| [v[0], v[1], v[2]]))
        .collect()
}

/// The most open view in a stand of radius `radius` whose copies are
/// `copies` of a tree with mesh points `points` and trunk feet `feet`: what
/// stands at eye height round the stand (every copy's boughs and needles in
/// the eye band, only the points any copy's scale can bring into it, and
/// the trunks), then [`Sight::best_view`] near the middle.
pub fn view_in(points: &[[f32; 3]], feet: &[[f32; 2]], copies: &[Instance], radius: f32) -> ([f32; 2], f32, f32) {
    let mut sight = Sight::new(radius);
    let band: Vec<[f32; 3]> = points
        .iter()
        .copied()
        .filter(|p| p[1] > Sight::LO / 1.3 && p[1] < Sight::HI / 0.75)
        .collect();
    sight.add_copies(&band, copies);
    for t in trunks(feet, copies) {
        sight.fill(t[0], t[1]);
    }
    sight.best_view((radius * 0.3).clamp(2.0, 10.0))
}

/// Place the stand (its floor) and its block's copies (the engine's
/// composition of its links), and find the stand point among them.
fn place(world: &mut World, o: &mut Forest) {
    let style = world
        .try_res::<ProcScene>()
        .map(|s| s.style.clone())
        .unwrap_or_default();
    let (a, feet, points, radius, seed) = {
        let (Some(r), Some(reg)) = (
            world.try_res::<Registry>(),
            world.try_res::<ParamRegistry>(),
        ) else {
            return;
        };
        let Some(g) = r.generate(&reg, ASSET, &style) else {
            return;
        };
        let (radius, seed) = r
            .values(&reg, ASSET)
            .map_or((36.0, 1), |(v, s)| (v.f("radius"), s as u32));
        let a = linked::assemble(&r, &reg, ASSET, g.output, &style, &Options::default());
        let (feet, points) = r.generate(&reg, TREES, &style).map_or_else(
            || (Vec::new(), Vec::new()),
            |t| (trunk_feet(&t.output), copy_points(&t.output)),
        );
        (a, feet, points, radius, seed)
    };
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in a.missing.iter().filter(|m| !m.starts_with("scatter LOD")) {
            log.error(format!("dense forest's blocks: {line}"));
        }
    }
    let (p, heading, _) = view_in(&points, &feet, &a.instances, radius);
    o.clear = p;
    o.auto_heading = heading;
    o.ground = evani_procedural_lib::forest::floor_height(radius, seed, p[0], p[1]);
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        s.place(ASSET, [0.0, 0.0, 0.0]);
        a.place(&mut s, [0.0, 0.0, 0.0]);
    }
    o.placed = true;
}

pub fn draw(world: &mut World) {
    let mut o = *world.res::<Forest>();
    let (view, sx, sz, heading, sun_az, sun_el, exposure, hn, hf) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(o.view).round().clamp(0.0, 3.0),
            reg.f32(o.stand_x),
            reg.f32(o.stand_z),
            reg.f32(o.heading),
            reg.f32(o.sun_az),
            reg.f32(o.sun_el),
            reg.f32(o.exposure),
            reg.f32(o.haze_near),
            reg.f32(o.haze_far),
        )
    };
    let heading = o.auto_heading + heading;
    // The plan from overhead sees the whole stand: no haze.
    let (hn, hf) = if view == 3.0 { (20_000.0, 120_000.0) } else { (hn, hf) };
    let lit = [heading, sun_az, sun_el, exposure, hn, hf];
    if lit != o.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        // A still picture holds every effect: adaptive quality may not shed
        // the shadows on a busy machine. Dev scene only.
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors under the crowns, mid-morning: a warm sun from behind and
        // to the left, falling between the trunks; little sky light reaches
        // the floor, so the ambient is low and the shade a cool green-grey.
        let (e, az) = (sun_el.to_radians(), (heading + sun_az).to_radians());
        // The light's direction is towards the sun; the heading is from -z
        // towards +x.
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([1.0, 0.9, 0.74]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(3.6));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([0.26, 0.27, 0.23]),
        );
        set(
            &mut reg,
            "render.shadow_tint",
            ParamValue::Color([0.55, 0.62, 0.6]),
        );
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.35),
        );
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        // The sky only lights the stand (it is never seen): muted, so the
        // shade under the crowns stays green-brown, not blue.
        set(
            &mut reg,
            "render.sky.zenith",
            ParamValue::Color([0.34, 0.4, 0.4]),
        );
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.42, 0.42, 0.36]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.12, 0.08, 0.05]),
        );
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.35));
        set(&mut reg, "render.ao.strength", ParamValue::F32(1.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.15));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // The far stand fades into a soft, sunlit grey-brown haze (the
        // backdrop's colour), even in distance.
        set(&mut reg, "render.clear_color", ParamValue::Color(HAZE));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(hn));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(hf));
        set(&mut reg, "look.stylizedpbr.haze_curve", ParamValue::F32(0.0));
        // A sun through gaps in the crowns: fairly sharp patches of light.
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(1.2),
        );
        set(
            &mut reg,
            "look.stylizedpbr.pcss_search",
            ParamValue::F32(6.0),
        );
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(1.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(80.0));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.1));
        set(&mut reg, "render.camera.far", ParamValue::F32(600.0));
        drop(reg);
        o.lit_for = lit;
    }
    if !o.placed {
        if o.wait > 0 {
            o.wait -= 1;
        } else {
            place(world, &mut o);
        }
    }
    *world.res_mut::<Forest>() = o;
    let stand = [o.clear[0] + sx, o.clear[1] + sz];
    let eye = [stand[0], o.ground + EYE, stand[1]];
    let cam = match view as u32 {
        // The near trunks and their lowest boughs, a little to the right.
        1 => look(eye, heading + 30.0, 14.0, 38.0),
        // Up into the crowns overhead.
        2 => look(eye, heading, 62.0, FOV_Y),
        // A plan from overhead: the layout round the stand.
        3 => CameraPose {
            eye: [stand[0], 90.0, stand[1]],
            target: [stand[0], 0.0, stand[1] - 0.01],
            up: [0.0, 0.0, -1.0],
            fov_y_deg: 50.0,
        },
        // The reference: a standing player, level.
        _ => look(eye, heading, 0.0, FOV_Y),
    };
    let ground = RenderWorld::material(&world.res::<LookData>(), "ground");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // The ground on past the stand's rim, just under it.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.08, 0.0]);
    f.scale = [4_000.0, 1.0, 4_000.0];
    f.material = ground;
    f.color = OUTSIDE;
    rw.draw_mesh(f);
    if view == 3.0 {
        // The stand, marked.
        let mut m = MeshInstance::new(MeshId::CUBE, eye);
        m.scale = [1.0, 40.0, 1.0];
        m.color = [1.0, 0.0, 0.8, 1.0];
        rw.draw_mesh(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A copy's trunk feet follow its yaw and scale, and the clearest point
    /// keeps away from every trunk.
    #[test]
    fn a_copys_trunks_follow_its_yaw_and_scale() {
        let feet = [[0.0, 0.0], [-4.0, -2.0]];
        let copies = [Instance {
            block: TREES,
            position: [1.0, 0.0, 1.0],
            yaw: std::f32::consts::FRAC_PI_2,
            scale: 2.0,
            lod: 0.0,
            impostor: 0.0,
        }];
        let t = trunks(&feet, &copies);
        assert_eq!(t[0], [1.0, 1.0]);
        // (-4, -2) turned a quarter about +y is (-2, 4); doubled, moved.
        assert!((t[1][0] + 3.0).abs() < 1e-4 && (t[1][1] - 9.0).abs() < 1e-4, "{:?}", t[1]);
    }

    /// In a stand walled in on every side but one long open lane, the view
    /// finder stands in the lane and looks along it; a copy's points count
    /// only inside the eye band.
    #[test]
    fn the_view_looks_down_the_most_open_lane() {
        let mut s = Sight::new(20.0);
        // Filled everywhere except a lane 3 m wide along -z from z = 2.
        for j in -60..=60 {
            for i in -60..=60 {
                let (x, z) = (i as f32 * 0.3, j as f32 * 0.3);
                if !(x.abs() < 1.5 && z < 2.0) {
                    s.fill(x, z);
                }
            }
        }
        let (p, heading, _) = s.best_view(4.0);
        assert!(p[0].abs() < 1.0 && p[1] < 2.0, "stand {p:?}");
        assert!(heading.abs() < 1.0 || (heading - 360.0).abs() < 1.0, "heading {heading}");
        assert!(s.open(0.0, 0.0, 0.0, 40.0) > 10.0);
        let mut b = Sight::new(5.0);
        let one = Instance { block: TREES, position: [0.0; 3], yaw: 0.0, scale: 1.0, lod: 0.0, impostor: 0.0 };
        b.add_copies(&[[1.0, 0.2, 0.0], [2.0, 1.5, 0.0], [3.0, 5.0, 0.0]], &[one]);
        assert!(!b.full_at(1.0, 0.0) && b.full_at(2.0, 0.0) && !b.full_at(3.0, 0.0));
    }

    /// The real stand (the library's forest and its folded Pine trees): the
    /// view finder finds a stand with an open view, every ray in it running
    /// at least [`Sight::NEAREST`] before a trunk or bough.
    #[test]
    fn the_real_stand_has_an_open_view() {
        let style = evani_procedural::style::REALISM;
        let r = evani_procedural_lib::registry();
        let mut reg = ParamRegistry::default();
        assert!(r.register_params(&mut reg).is_ok());
        let Some(g) = r.generate(&reg, ASSET, style) else { panic!("compiled in") };
        let a = linked::assemble(&r, &reg, ASSET, g.output, style, &Options::default());
        let Some(t) = r.generate(&reg, TREES, style) else { panic!("its block") };
        let (feet, points) = (trunk_feet(&t.output), copy_points(&t.output));
        assert_eq!(feet.len(), 3, "the group's three trunks {feet:?}");
        let (p, h, score) = view_in(&points, &feet, &a.instances, 36.0);
        println!("stand {p:?} heading {h} score {score}, {} copies", a.instances.len());
        assert!(score > 0.0, "no open view found");
    }

    /// The trunk feet of a stand-in group: two upright tubes at breast
    /// height, found as two heaps at their middles.
    #[test]
    fn the_trunk_feet_are_the_wood_at_breast_height() {
        use evani_procedural::Part;
        use evani_procedural::geo::Mesh;
        let mut m = Mesh::default();
        for c in [[0.0f32, 0.0f32], [3.0, -1.0]] {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                for y in [1.25f32, 1.45] {
                    m.vertices.push([c[0] + 0.2 * a.cos(), y, c[1] + 0.2 * a.sin(), 1.0, 0.0, 0.0]);
                }
            }
        }
        let feet = trunk_feet(&Output::Parts(vec![Part::new(m, [0.2, 0.1, 0.05])]));
        assert_eq!(feet.len(), 2);
        assert!(feet.iter().any(|f| f[0].abs() < 1e-3 && f[1].abs() < 1e-3));
        assert!(feet.iter().any(|f| (f[0] - 3.0).abs() < 1e-3 && (f[1] + 1.0).abs() < 1e-3));
    }
}
