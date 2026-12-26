//! The lamp proof (sandbox feature `lamps-proof`; never in evani.toml or
//! `default`, so the default and ship builds are unchanged): a yard at night
//! with no sun, lit by a street lamp, a bare bulb behind bars and a torch, all
//! of them casting shadows. Crates and posts (meshes), a coated ball (a model
//! on the lit surface pass, so it shows the lamps' highlights) and the
//! skinning proof's posed rigs stand in the light; a small cube circles the
//! street lamp, so its map is drawn again every frame while the bulb's six
//! are not.
//!
//! The page address picks what shows:
//!
//! * `&view=0..3`: the yard, the foot of the crates, the bulb, the rigs in the
//!   torch's beam;
//! * `&shadow=0`: the same lamps without shadows, `&plain=1`: as plain lights;
//! * `&shine=<n>`: how strong the lamps' highlights are (1 is the default);
//! * `&hold=<tick>`: stop the motion there; `&tier=<id>`: that quality tier.
//!
//! The page title carries the numbers (`lamps ...`).

use evani_core::camera::CameraPose;
use evani_core::ecs::{Stage, SystemDesc, World};
use evani_core::effects::StyleClasses;
use evani_core::params::{ParamRegistry, ParamValue};
use evani_core::plugin::{LookContext, LookData, LookPlugin, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_core::time::Time;
use evani_render::lamp::{Lamp, LampStats};
use evani_render::light::Light;
use evani_render::math::quat_axis_angle;
use evani_render::model::{ModelHandle, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

use crate::proof_skin::{ProofSkin, Z};

/// The proof's state (a world resource; tests insert one with what they want).
#[derive(Debug, Clone, Default)]
pub struct ProofLamps {
    pub view: usize,
    pub no_shadow: bool,
    pub plain: bool,
    pub hold: Option<u64>,
    pub shine: Option<f32>,
    pub tier: Option<String>,
    /// Lights, lamps, the map faces those ask for and models, last frame.
    pub drawn: [u32; 4],
    frames: u64,
    ball: Option<ModelHandle>,
}

impl ProofLamps {
    /// What a page address asks for.
    pub fn from_url(url: Option<&str>) -> Self {
        let q = |key: &str| {
            let q = url?.split_once('?')?.1;
            q.split('#').next()?.split('&').find_map(|kv| kv.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v))
        };
        Self {
            view: q("view").and_then(|v| v.parse().ok()).unwrap_or(0usize).min(VIEWS.len() - 1),
            no_shadow: q("shadow") == Some("0"),
            plain: q("plain") == Some("1"),
            hold: q("hold").and_then(|v| v.parse().ok()),
            shine: q("shine").and_then(|v| v.parse().ok()),
            tier: q("tier").map(str::to_owned),
            ..Self::default()
        }
    }
}

const fn camera(eye: [f32; 3], target: [f32; 3], fov_y_deg: f32) -> CameraPose {
    CameraPose { eye, target, up: [0.0, 1.0, 0.0], fov_y_deg }
}

/// The views: the yard, the foot of the crates, the bulb, the rigs.
pub const VIEWS: [CameraPose; 4] = [
    camera([0.0, 3.4, Z - 9.5], [0.0, 0.9, Z + 0.5], 52.0),
    camera([2.2, 1.1, Z - 3.4], [3.9, 0.25, Z - 0.6], 40.0),
    camera([-3.0, 2.6, Z - 3.6], [-3.9, 0.7, Z + 0.4], 50.0),
    camera([0.3, 1.6, Z - 4.6], [0.0, 1.2, Z + 1.0], 50.0),
];

/// The street lamp (its shade opens downwards), the bulb and the hand that
/// holds the torch.
pub const STREET: [f32; 3] = [4.2, 4.2, Z - 0.6];
pub const BULB: [f32; 3] = [-3.9, 1.1, Z + 0.4];
pub const HAND: [f32; 3] = [0.9, 1.5, Z - 6.5];

/// The lamps at a time in seconds: the torch sweeps across the rigs.
pub fn lamps(t: f32) -> [Lamp; 3] {
    let street = Light::new(STREET, [1.0, 0.72, 0.42], 11.0, 30.0);
    let bulb = Light::new(BULB, [1.0, 0.86, 0.66], 9.0, 5.0);
    let torch = Light::new(HAND, [0.86, 0.93, 1.0], 26.0, 90.0);
    let aim = [(t * 0.7).sin() * 0.22 - 0.14, -0.06, 1.0];
    [
        Lamp::spot(street, [-0.1, -1.0, 0.05], 58.0).size(0.15).shadow(),
        Lamp::round(bulb).size(0.05).shadow(),
        Lamp::torch(torch, aim, 30.0),
    ]
}

/// Highlights for the lit surface pass: the usual roughness and metalness
/// lobe (GGX), as a physically based look sets it.
const SPECULAR: &str = "    let a = max(roughness * roughness, 0.003);
    let a2 = a * a;
    let d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    let k = a * 0.5;
    let vis = 0.25 / max((n_dot_l * (1.0 - k) + k) * (n_dot_v * (1.0 - k) + k), 1e-4);
    let e = 1.0 - clamp(n_dot_v, 0.0, 1.0);
    let f0 = mix(vec3<f32>(0.04), base, metal);
    let f = f0 + (vec3<f32>(1.0) - f0) * (e * e * e * e * e);
    return f * min(a2 / (3.14159265 * d * d) * vis, 64.0) * n_dot_l;";

/// The proof look: the basic look by its own name, with highlights.
pub struct ProofLook;

impl LookPlugin for ProofLook {
    fn name(&self) -> &'static str {
        "basic"
    }
    fn points(&self) -> u32 {
        1
    }
    fn styles(&self) -> StyleClasses {
        StyleClasses::THREE_D
    }
    fn build(&self, look: &mut LookContext) -> Result<(), PluginError> {
        look.shader_slot("specular", SPECULAR)?;
        Ok(())
    }
}

/// The page address (wasm; `None` natively).
fn page_url() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()?.document()?.url().ok()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

fn mesh(id: MeshId, at: [f32; 3], scale: [f32; 3], yaw_deg: f32, material: u32, color: [f32; 3]) -> MeshInstance {
    let mut m = MeshInstance::new(id, at);
    m.scale = scale;
    m.rotation = quat_axis_angle([0.0, 1.0, 0.0], yaw_deg.to_radians());
    m.material = material;
    m.color = [color[0], color[1], color[2], 1.0];
    m
}

fn draw_yard(rw: &mut RenderWorld, stone: u32, glow: u32, t: f32) {
    const WOOD: [f32; 3] = [0.55, 0.36, 0.2];
    const STEEL: [f32; 3] = [0.35, 0.37, 0.4];
    let mut put = |m| rw.draw_mesh(m);
    put(mesh(MeshId::PLANE, [0.0, 0.0, Z], [40.0, 1.0, 40.0], 0.0, stone, [0.42, 0.42, 0.44]));
    put(mesh(MeshId::CUBE, [0.0, 2.0, Z + 4.0], [18.0, 4.0, 0.3], 0.0, stone, [0.6, 0.58, 0.55]));
    // Crates under the street lamp.
    for (at, size, yaw) in [([3.7, 0.4, Z - 0.9], 0.8, 14.0), ([4.7, 0.5, Z + 0.1], 1.0, -21.0), ([3.75, 1.05, Z - 0.85], 0.5, 40.0), ([5.4, 0.25, Z - 1.4], 0.5, 5.0)] {
        put(mesh(MeshId::BEVEL_CUBE, at, [size; 3], yaw, stone, WOOD));
    }
    // Bars all round the bulb.
    for i in 0..7 {
        let (s, c) = (i as f32 * core::f32::consts::TAU / 7.0 + 0.2).sin_cos();
        put(mesh(MeshId::CYLINDER, [BULB[0] + 0.75 * s, 0.8, BULB[2] + 0.75 * c], [0.08, 1.6, 0.08], 0.0, stone, STEEL));
    }
    // The lamps themselves glow (unlit things cast nothing) and hang on things
    // that do.
    put(mesh(MeshId::SPHERE, BULB, [0.1; 3], 0.0, glow, [1.0; 3]));
    put(mesh(MeshId::CYLINDER, [BULB[0], BULB[1] * 0.45, BULB[2]], [0.06, BULB[1] * 0.9, 0.06], 0.0, stone, STEEL));
    put(mesh(MeshId::SPHERE, [STREET[0], STREET[1] + 0.05, STREET[2]], [0.2; 3], 0.0, glow, [1.0; 3]));
    put(mesh(MeshId::CYLINDER, [STREET[0] + 1.6, 2.2, STREET[2] + 0.4], [0.12, 4.4, 0.12], 0.0, stone, STEEL));
    let (s, c) = (t * 1.4).sin_cos();
    put(mesh(MeshId::CUBE, [STREET[0] - 0.4 + 0.9 * c, 2.3, STREET[2] + 0.9 * s], [0.22; 3], t * 90.0, stone, [0.8, 0.2, 0.15]));
}

fn frame(world: &mut World) {
    let Some(mut p) = world.try_res::<ProofLamps>().map(|p| p.clone()) else { return };
    if p.frames == 0 {
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, value) in [
            ("render.light.intensity", ParamValue::F32(0.0)),
            ("render.ambient", ParamValue::Vec3([0.012, 0.014, 0.02])),
            ("render.clear_color", ParamValue::Vec3([0.004, 0.005, 0.009])),
        ] {
            // A param the build lacks is simply not there.
            let _ = reg.set_by_name(name, value);
        }
        if let Some(shine) = p.shine {
            let _ = reg.set_by_name("render.lamps.shine", ParamValue::F32(shine));
        }
    }
    p.frames += 1;
    // Held against the first run's own choice, made once the GPU is ready.
    if let Some(id) = p.tier.as_ref().filter(|id| world.res::<Tiers>().active().id != **id) {
        world.res_mut::<Tiers>().set_active(id);
        let _ = world.res_mut::<ParamRegistry>().set_by_name("aq.enabled", ParamValue::Bool(false));
    }
    let tick = p.hold.unwrap_or_else(|| world.res::<Time>().tick);
    let t = tick as f32 / 60.0;
    let (stone, glow) = {
        let look = world.res::<LookData>();
        (RenderWorld::material(&look, "stone"), RenderWorld::material(&look, "glow"))
    };
    {
        let mut rw = world.res_mut::<RenderWorld>();
        rw.meshes.clear();
        rw.decals.clear();
        rw.blobs.clear();
        rw.sprites.clear();
        rw.camera = VIEWS[p.view];
        draw_yard(&mut rw, stone, glow, t);
        for l in lamps(t) {
            match (p.plain, p.no_shadow) {
                (true, _) => rw.draw_light(l.light),
                (_, true) => rw.draw_lamp(Lamp { shadow: None, ..l }),
                _ => rw.draw_lamp(l),
            }
        }
        p.drawn = [rw.lights.len() as u32, rw.lamps.len() as u32, rw.lamps.iter().map(|(_, l)| l.faces()).sum(), 0];
    }
    let rigs = world.try_res::<ProofSkin>().and_then(|p| p.models);
    if let Some(mut models) = world.try_res_mut::<Models>() {
        // The skinning proof's rigs stay; the sandbox's own models go.
        models.draws.retain(|d| rigs.is_some_and(|(skinned, _)| d.model == skinned));
        let h = *p.ball.get_or_insert_with(|| models.handle("layer-coat"));
        if let Some(id) = models.resolve(h) {
            models.draw(ModelInstance::new(id, [2.35, 0.0, Z - 0.4]));
        }
        p.drawn[3] = models.draws.len() as u32;
    }
    if p.frames.is_multiple_of(10) {
        let s = *world.res::<LampStats>();
        set_title(&format!(
            "lamps tier={} frames={} lamps={} shadowed={} faces={} redrawn={} tick={tick}",
            world.res::<Tiers>().active().id,
            p.frames,
            s.lamps,
            s.shadowed,
            s.faces,
            s.redrawn
        ));
    }
    *world.res_mut::<ProofLamps>() = p;
}

fn set_title(title: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(d) = web_sys::window().and_then(|w| w.document()) {
        d.set_title(title);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = title;
}

/// Registered last, so the scene replaces what the kit and the other proofs
/// drew.
pub fn install(ctx: &mut PluginContext) {
    ctx.resource(ProofLamps::from_url(page_url().as_deref()));
    ctx.system(SystemDesc::new("sandbox.proof_lamps", Stage::Frame, frame));
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::overlay::ErrorLog;

    #[test]
    fn the_address_picks_the_view() {
        let p = ProofLamps::from_url(Some("http://x/?view=2&shadow=0&hold=90&tier=high#top"));
        assert_eq!((p.view, p.no_shadow, p.plain, p.hold, p.tier.as_deref()), (2, true, false, Some(90), Some("high")));
        let p = ProofLamps::from_url(None);
        assert_eq!((p.view, p.no_shadow, p.hold), (0, false, None));
        assert_eq!(ProofLamps::from_url(Some("http://x/?view=99")).view, VIEWS.len() - 1);
    }

    /// The yard draws with its three lamps, the rigs and the ball, and logs
    /// nothing.
    #[test]
    fn the_yard_draws() {
        let mut app = crate::build_app();
        app.run_headless(8, 1000.0 / 60.0);
        assert_eq!(app.world.res::<ErrorLog>().error_count(), 0, "{:?}", app.world.res::<ErrorLog>());
        assert_eq!(app.world.res::<ProofLamps>().drawn, [3, 3, 8, 4], "three lamps with one, six and one faces; three rigs and the ball");
        assert_eq!(app.world.res::<RenderWorld>().camera, VIEWS[0]);
    }
}
