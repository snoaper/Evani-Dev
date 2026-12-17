//! Pearl ramparts and indigo foliage. Cel bands, fine gold edging and blue aerial perspective.
use evani_core::{
    effects::StyleClasses,
    plugin::{LookContext, LookPlugin, PluginError},
};
use evani_render::{
    math::{quat_axis_angle, quat_mul},
    mesh::MeshId,
    world::MeshInstance,
};
use evani_world_engram::style::{
    self, Day, District, Interpretation, Role as R, beam, block, orb, place,
};
type Parts = Vec<MeshInstance>;
mod frontage;

/// Iris district eaves, braided copper finials and hanging wisteria.
pub fn roadside(
    o: &mut Vec<MeshInstance>,
    _: &mut evani_render::mesh::MeshLibrary,
    _: &evani_world_engram::Definition,
    h: &evani_world_engram::building::House,
) -> Option<[f32; 2]> {
    let y = 2.69 + f32::from(h.tiers() - 1) * 1.51;
    frontage::dress(o, h.width, y, h.tiers());
    let ridge = y + h.width * 0.387;
    let span = h.width * 0.598;
    for s in [-1., 1.] {
        for z in [-2.114, 2.114] {
            let at = [s * span, y - 0.113, z];
            let to = [s * (span + 0.379), y + 0.278, z];
            beam(o, R::Roof, at, to, 0.214, 0.189);
            beam(
                o,
                R::Trim,
                [at[0], at[1] - 0.098, z],
                [to[0], to[1] - 0.075, z],
                0.05,
                0.075,
            );
            orb(o, R::Trim, to, [0.11, 0.187, 0.136]);
        }
        let x = s * (h.width * 0.5 - 0.231);
        beam(
            o,
            R::Trim,
            [x, y - 0.233, -1.89],
            [s * (span + 0.054), y - 0.081, -1.89],
            0.053,
            0.091,
        );
        for j in 0..3 {
            let z = -1.623 + j as f32 * 1.521;
            let root = [s * (span - 0.189), y - 0.186, z];
            let tip = [root[0], y - 0.579, z];
            rod(o, R::Wood, root, tip, 0.037);
            wisteria::spray(o, tip, 0.596 + 0.084 * j as f32, (j as f32 + 1.) * s);
        }
    }
    beam(
        o,
        R::Trim,
        [0., ridge + 0.117, -2.16],
        [0., ridge + 0.117, 2.16],
        0.082,
        0.085,
    );
    if h.tiers() >= 3 {
        for v in [-1., 1.] {
            for u in [-1., 1.] {
                let x = v * 1.024;
                let z = u * 0.721;
                point(
                    o,
                    R::Wall,
                    [x, y - 0.214, z],
                    [x, y + 1.891, z],
                    0.312,
                    0.345,
                );
                rod(o, R::Trim, [x, y + 1.878, z], [x, y + 2.298, z], 0.041);
            }
        }
        point(
            o,
            R::Roof,
            [0., ridge + 0.081, 0.],
            [0., ridge + 1.934, 0.],
            1.031,
            1.072,
        );
        orb(o, R::Trim, [0., ridge + 1.753, 0.], [0.181, 0.244, 0.181]);
    }
    None
}

pub const ID: &str = "anime";
#[derive(Default, Debug, Clone, Copy)]
pub struct AnimeLook;
impl LookPlugin for AnimeLook {
    fn name(&self) -> &'static str {
        ID
    }
    fn version(&self) -> Option<&'static str> {
        Some(env!("CARGO_PKG_VERSION"))
    }
    fn points(&self) -> u32 {
        2
    }
    fn styles(&self) -> StyleClasses {
        StyleClasses::THREE_D
    }
    fn build(&self, l: &mut LookContext) -> Result<(), PluginError> {
        l.post_effect("bloom", true);
        style::register(l, ID, day())
    }
}
#[cfg(feature = "surface")]
pub fn surface(app: &mut evani_core::App) {
    app.world
        .res_mut::<evani_render::kit_material::KitMaterial>()
        .set_wgsl(include_str!("surface.wgsl"));
}

mod city;
mod racer;
#[cfg(feature = "sculpt")]
mod sculpt;
mod traveller;
mod wisteria;

pub fn day() -> Day {
    Day {
        palette: [
            0x92b94a, 0x557c3b, 0x503656, 0xf6ecd9, 0x634398, 0xdea743, 0x78708a, 0x271b39,
            0x89c1dd, 0xf9f4ff, 0x9f56da, 0x69bde8, 0x938aa2, 0xf9f8ff, 0xffd579, 0xffd9bb,
        ],
        sky: 0x88b6fa,
        sun: [-0.65, 0.69, -0.31],
        ambient: [0.24, 0.225, 0.367],
        light: [1., 0.962, 0.89],
        intensity: 0.94,
        saturation: 1.01,
        shadow: [0.26, 0.21, 0.49],
        shadow_strength: 0.36,
        ramp: "return 0.08+0.29*smoothstep(-0.035,0.015,n_dot_l)+0.33*smoothstep(0.50,0.56,n_dot_l);",
        rim: "return vec3<f32>(0.062,0.046,0.088)*smoothstep(0.82,0.96,1.0-n_dot_v);",
        fog: "if(distance>276.0){return 0.0;} return min(0.81,1.0-exp(-max(distance-14.0,0.0)*0.0092));",
        tone: "let excess=max(color-vec3<f32>(0.72),vec3<f32>(0.0)); return max(color-excess+excess/(1.0+excess*3.58),vec3<f32>(0.0));",
    }
}

impl Interpretation for AnimeLook {
    const PATTERN_ORIGIN: Option<usize> = Some(0);
    const ID: &'static str = ID;
    const GALLERY: &'static str = "WK04";
    const RUINS: bool = true;
    const PAINTED_SKY: bool = cfg!(feature = "surface");
    const CANOPY: R = R::Accent;
    const CUSTOM_BODY: bool = true;
    #[cfg(feature = "sculpt")]
    fn sculpt(
        o: &mut Parts,
        lib: &mut evani_render::mesh::MeshLibrary,
        district: District,
        w: &evani_world_engram::Definition,
    ) -> bool {
        Self::sculpt_with_contacts(o, lib, district, w, &mut Vec::new())
    }
    #[cfg(feature = "sculpt")]
    fn sculpt_with_contacts(
        o: &mut Parts,
        lib: &mut evani_render::mesh::MeshLibrary,
        district: District,
        w: &evani_world_engram::Definition,
        contacts: &mut Vec<evani_world_engram::style::Contact>,
    ) -> bool {
        if district != District::Crossing {
            return false;
        }
        sculpt::crossing(o, lib, w.seed, contacts)
    }
    #[cfg(feature = "sculpt")]
    fn sculpt_actor(o: &mut Parts, lib: &mut evani_render::mesh::MeshLibrary, jump: f32) -> bool {
        sculpt::actor(o, lib, jump)
    }
    fn dress(o: &mut Parts, jump: f32) {
        traveller::draw(o, jump);
    }
    fn tree(o: &mut Parts, scale: f32, seed: u32) {
        wisteria::tree(o, scale, seed);
    }
    fn landmark(o: &mut Parts, scale: f32) {
        city::citadel(o, scale);
    }
    fn details(o: &mut Parts, district: District, world: &evani_world_engram::Definition) {
        Self::details_with_contacts(o, district, world, &mut Vec::new())
    }
    fn details_with_contacts(
        o: &mut Parts,
        district: District,
        _world: &evani_world_engram::Definition,
        contacts: &mut Vec<evani_world_engram::style::Contact>,
    ) {
        match district {
            District::Market => city::compass(o),
            District::Crossing => city::gate(o, contacts),
            District::Bend | District::Overlook => {}
        }
    }
    fn car(o: &mut Parts, _s: f32) {
        racer::draw(o);
    }
}

type Point = [f32; 3];

fn between(a: Point, b: Point, t: f32) -> Point {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

// Orient the local Y axis along the stroke while keeping X across the drape.
fn stroke(o: &mut Parts, mesh: MeshId, role: R, a: Point, b: Point, width: f32, depth: f32) {
    let [x, y, z] = std::array::from_fn(|i| b[i] - a[i]);
    let yz = y.hypot(z);
    let pitch = quat_axis_angle([1., 0., 0.], z.atan2(y));
    let tilt = quat_axis_angle([0., 0., 1.], -x.atan2(yz));
    o.push(MeshInstance {
        material: role as u32,
        scale: [width, x.hypot(yz), depth],
        rotation: quat_mul(pitch, tilt),
        ..MeshInstance::new(mesh, between(a, b, 0.5))
    });
}
fn point(o: &mut Parts, role: R, a: Point, b: Point, width: f32, depth: f32) {
    stroke(o, MeshId::CONE, role, a, b, width, depth);
}
fn rod(o: &mut Parts, role: R, a: Point, b: Point, d: f32) {
    stroke(o, MeshId::CYLINDER, role, a, b, d, d);
}
fn oval(o: &mut Parts, role: R, a: Point, b: Point, w: f32, d: f32) {
    stroke(o, MeshId::LOW_SPHERE, role, a, b, w, d);
}
