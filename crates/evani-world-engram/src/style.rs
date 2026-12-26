//! Material roles and primitive interpretation. Each executable supplies one
//! palette, lighting model and silhouette vocabulary through its LookPlugin.
use evani_core::{
    effects::StyleClasses,
    plugin::{LookContext, MaterialDesc, PluginError},
};
use evani_render::{
    math::quat_axis_angle,
    mesh::{Mesh, MeshId},
    world::MeshInstance,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Role {
    Ground,
    Leaf,
    Wood,
    Wall,
    Roof,
    Trim,
    Road,
    Ink,
    Glass,
    Cloth,
    Accent,
    Water,
    Rock,
    Mist,
    Glow,
    Skin,
}
impl Role {
    pub const NAMES: [&'static str; 16] = [
        "ground", "leaf", "wood", "wall", "roof", "trim", "road", "ink", "glass", "cloth",
        "accent", "water", "rock", "mist", "glow", "skin",
    ];
}

pub struct Day {
    pub palette: [u32; 16],
    pub sky: u32,
    pub sun: [f32; 3],
    pub ambient: [f32; 3],
    pub light: [f32; 3],
    pub intensity: f32,
    pub saturation: f32,
    pub shadow: [f32; 3],
    pub shadow_strength: f32,
    pub ramp: &'static str,
    pub fog: &'static str,
    pub tone: &'static str,
    pub rim: &'static str,
}

pub fn linear(rgb: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| {
        let v = ((rgb >> s) & 255) as f32 / 255.0;
        if v < 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
}

pub fn register(look: &mut LookContext, id: &str, day: Day) -> Result<(), PluginError> {
    let colors = day.palette.map(|rgb| {
        let [r, g, b] = linear(rgb);
        [r, g, b, 1.0]
    });
    look.palette(id, &colors);
    for (i, color) in colors.into_iter().enumerate() {
        let mut m = MaterialDesc::new(Role::NAMES[i], color);
        m.roughness = if i == Role::Trim as usize { 0.39 } else { 0.84 };
        if i == Role::Glow as usize || i == Role::Mist as usize {
            m.unlit = true;
            if i == Role::Glow as usize {
                m.emissive = [0.35, 0.18, 0.03];
            }
        }
        look.material(m);
    }
    look.shader_slot("toon_ramp", day.ramp)?;
    look.shader_slot("fog", day.fog)?;
    look.shader_slot("tonemap", day.tone)?;
    look.shader_slot("rim", day.rim)?;
    for (name, value) in [
        ("render.clear_color", linear(day.sky)),
        ("render.ambient", day.ambient),
        ("render.light.direction", day.sun),
        ("render.light.color", day.light),
        ("render.shadow_tint", day.shadow),
    ] {
        look.post_param(name, serde_json::json!(value));
    }
    for (name, value) in [
        ("render.light.intensity", day.intensity),
        ("render.saturation", day.saturation),
        ("render.shadow_tint_strength", day.shadow_strength),
    ] {
        look.post_param(name, serde_json::json!(value));
    }
    look.post_effect("shadows", true);
    Ok(())
}

pub fn classes() -> StyleClasses {
    StyleClasses::THREE_D
}

/// Optional, independently reusable neighbourhood accents, placed in world units.
/// A district describes a part of the world, never a camera or a screenshot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum District {
    Overlook,
    Bend,
    Crossing,
    Market,
}

/// Walk contacts emitted alongside bespoke meshes. The kit consumes them
/// only after the look confirms that the geometry was installed.
pub enum Contact {
    Block([f32; 3], [f32; 3]),
    Trunk([f32; 3], f32, f32),
    Rail([f32; 3], [f32; 3], f32),
}

/// Eastbound asphalt from Sunbend to the island boundary. Allow room for
/// the footprint of a verge plant or guard post when testing its centre.
pub fn sunbend_outlet(x: f32, z: f32, padding: f32) -> bool {
    (39. - padding..=52. + padding).contains(&x) && z.abs() <= 3.5 + padding
}

/// Keep the two foot entrances on the first straight. Cut the outside of
/// the eastern bend only, using the same opening for rails and contacts.
pub fn road_access([x, _, z]: [f32; 3]) -> bool {
    ((19.5..23.6).contains(&x) && ((z + 18.68).abs() < 1.04 || (z + 9.60).abs() < 1.32))
        || (x >= 40.5 && sunbend_outlet(x, z, 0.45))
}

/// Index ranges of the visible portions of a sampled guardrail, including
/// the end vertices. A closed rail repeats its first vertex at the end.
pub fn guard_runs(points: &[[f32; 3]]) -> Vec<std::ops::Range<usize>> {
    let mut runs = Vec::new();
    let mut start = 0;
    for (i, p) in points.iter().enumerate() {
        if road_access(*p) {
            if i >= start + 2 {
                runs.push(start..i);
            }
            start = i + 1;
        }
    }
    if points.len() >= start + 2 {
        runs.push(start..points.len());
    }
    runs
}

pub trait Interpretation {
    /// Return true only if this district has been fully assembled. Use the
    /// standard builder otherwise. Each hook runs once, before the first frame.
    fn sculpt(
        _out: &mut Vec<MeshInstance>,
        _library: &mut evani_render::mesh::MeshLibrary,
        _district: District,
        _world: &crate::Definition,
    ) -> bool {
        false
    }
    fn sculpt_with_contacts(
        parts: &mut Vec<MeshInstance>,
        library: &mut evani_render::mesh::MeshLibrary,
        district: District,
        world: &crate::Definition,
        _contacts: &mut Vec<Contact>,
    ) -> bool {
        Self::sculpt(parts, library, district, world)
    }
    /// Full articulated assembly in the same local coordinates as dress().
    fn sculpt_actor(
        _out: &mut Vec<MeshInstance>,
        _library: &mut evani_render::mesh::MeshLibrary,
        _jump: f32,
    ) -> bool {
        false
    }
    /// Local car assembly. Wheels and shell share the +Z chassis transform.
    fn sculpt_vehicle(
        _out: &mut Vec<MeshInstance>,
        _library: &mut evani_render::mesh::MeshLibrary,
    ) -> bool {
        false
    }
    /// Optional kit_data record for the XZ metre offset of the current
    /// floating origin. Reserve its first two lanes for world-space patterns.
    const PATTERN_ORIGIN: Option<usize> = None;

    /// Optional local pivot and rolling radius of a sculpted wheel part.
    /// Positive Z is the steerable front axle.
    fn wheel_axis(_index: usize) -> Option<([f32; 3], f32)> {
        None
    }
    /// Return true to replace roadside rails, markers and trees. Each sample
    /// provides X, Z, tangent X and tangent Z. The track mesh stays drivable.
    fn verge(
        _out: &mut Vec<MeshInstance>,
        _library: &mut evani_render::mesh::MeshLibrary,
        _samples: &[[f32; 4]],
        _height: &dyn Fn(f32, f32) -> f32,
    ) -> bool {
        false
    }
    fn verge_with_contacts(
        out: &mut Vec<MeshInstance>,
        lib: &mut evani_render::mesh::MeshLibrary,
        samples: &[[f32; 4]],
        height: &dyn Fn(f32, f32) -> f32,
        _contacts: &mut Vec<Contact>,
    ) -> bool {
        Self::verge(out, lib, samples, height)
    }
    /// Return true to supply bespoke foreground planting and horizon landmarks.
    /// The winding trail, bridge, ground and playing areas remain shared.
    fn landscape(
        _out: &mut Vec<MeshInstance>,
        _library: &mut evani_render::mesh::MeshLibrary,
        _world: &crate::Definition,
        _height: &dyn Fn(f32, f32) -> f32,
    ) -> bool {
        false
    }
    fn landscape_with_contacts(
        out: &mut Vec<MeshInstance>,
        lib: &mut evani_render::mesh::MeshLibrary,
        world: &crate::Definition,
        height: &dyn Fn(f32, f32) -> f32,
        _contacts: &mut Vec<Contact>,
    ) -> bool {
        Self::landscape(out, lib, world, height)
    }
    /// Added finished surfaces can raise the bare terrain below them.
    fn walk_floor(_x: f32, _z: f32, terrain: f32) -> f32 {
        terrain
    }
    const CUSTOM_BODY: bool = false;
    fn details(_parts: &mut Vec<MeshInstance>, _district: District, _world: &crate::Definition) {}
    fn details_with_contacts(
        parts: &mut Vec<MeshInstance>,
        district: District,
        world: &crate::Definition,
        _contacts: &mut Vec<Contact>,
    ) {
        Self::details(parts, district, world);
    }
    const ID: &'static str;
    const GALLERY: &'static str;
    const BLOCKS: bool = false;
    const SCARF: bool = true;
    const FOUNTAIN: bool = false;
    const BRIDGE_ROLE: Role = Role::Wall;
    const CANOPY: Role = Role::Leaf;
    const CAVE: bool = false;
    const RUINS: bool = false;
    const HAZE: bool = false;
    const PAINTED_SKY: bool = false;
    /// Static assemblies may constrain the final pose to a construction grid.
    /// Moving actors and vehicles keep continuous orientation.
    fn anchor(parts: &mut [MeshInstance], position: [f32; 3], yaw: f32, scale: f32) {
        transform(parts, position, yaw, scale);
    }
    fn finish(_m: &mut MeshInstance) {}
    fn terrain(mesh: Mesh) -> Mesh {
        mesh
    }
    fn dress(out: &mut Vec<MeshInstance>, size: f32);
    fn tree(out: &mut Vec<MeshInstance>, size: f32, seed: u32);
    fn landmark(out: &mut Vec<MeshInstance>, size: f32);
    fn car(out: &mut Vec<MeshInstance>, size: f32);
}

pub fn place(
    out: &mut Vec<MeshInstance>,
    id: MeshId,
    role: Role,
    p: [f32; 3],
    size: [f32; 3],
    tint: f32,
) {
    out.push(MeshInstance {
        material: role as u32,
        color: [tint, tint, tint, 1.0],
        scale: size,
        ..MeshInstance::new(id, p)
    });
}
pub fn block(o: &mut Vec<MeshInstance>, role: Role, p: [f32; 3], size: [f32; 3]) {
    place(o, MeshId::BEVEL_CUBE, role, p, size, 1.0);
}
pub fn orb(o: &mut Vec<MeshInstance>, role: Role, p: [f32; 3], size: [f32; 3]) {
    place(o, MeshId::SPHERE, role, p, size, 1.0);
}
pub fn beam(
    out: &mut Vec<MeshInstance>,
    role: Role,
    a: [f32; 3],
    b: [f32; 3],
    width: f32,
    depth: f32,
) {
    let delta = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let flat = delta[0].hypot(delta[2]);
    let (sy, cy) = (delta[0].atan2(delta[2]) * 0.5).sin_cos();
    let (sp, cp) = (-delta[1].atan2(flat) * 0.5).sin_cos();
    let mut m = MeshInstance::new(
        MeshId::BEVEL_CUBE,
        std::array::from_fn(|i| (a[i] + b[i]) * 0.5),
    );
    m.material = role as u32;
    m.rotation = [cy * sp, sy * cp, -sy * sp, cy * cp];
    m.scale = [width, depth, flat.hypot(delta[1]).max(0.001)];
    out.push(m);
}
pub fn arc(
    out: &mut Vec<MeshInstance>,
    r: Role,
    [x, y, z]: [f32; 3],
    radius: f32,
    rise: f32,
    thickness: f32,
    depth: f32,
) {
    let count = 16;
    for i in 0..count {
        let a = std::f32::consts::PI * (i as f32 + 0.5) / count as f32;
        let (s, c) = a.sin_cos();
        let mut part = MeshInstance::new(MeshId::BEVEL_CUBE, [x + radius * c, y + rise * s, z]);
        part.material = r as u32;
        part.scale = [thickness, (radius * s).hypot(rise * c) * 0.206, depth];
        part.rotation = quat_axis_angle([0.0, 0.0, 1.0], (radius * s).atan2(rise * c));
        out.push(part);
    }
}
/// Transform an assembly from local coordinates, preserving every part's rotation.
pub fn transform(parts: &mut [MeshInstance], [x, y, z]: [f32; 3], yaw: f32, scale: f32) {
    let (s, c) = yaw.sin_cos();
    let (sy, cy) = (yaw * 0.5).sin_cos();
    for m in parts {
        let [u, v, w] = m.position;
        m.position = [
            x + (u * c + w * s) * scale,
            y + v * scale,
            z + (w * c - u * s) * scale,
        ];
        m.scale = m.scale.map(|v| v * scale);
        let [a, b, d, e] = m.rotation;
        m.rotation = [
            cy * a + sy * d,
            cy * b + sy * e,
            cy * d - sy * a,
            cy * e - sy * b,
        ];
    }
}

/// Keep painted patterns fixed as the floating origin moves. A gallery can
/// also run without the `painting` feature and its material buffer.
pub fn update_pattern_origin(
    world: &evani_core::ecs::World,
    slot: Option<usize>,
    origin: impl FnOnce() -> [f32; 2],
) {
    #[cfg(not(feature = "painting"))]
    let _ = (world, slot, origin);

    #[cfg(feature = "painting")]
    if let Some(slot) = slot
        && let Some(mut surface) = world.try_res_mut::<evani_render::kit_material::KitMaterial>()
        && surface.has_code()
    {
        let origin = origin();
        if surface.data().len() <= slot {
            surface.data_mut().resize(slot + 1, [0.; 4]);
        }
        if surface.data()[slot][..2] != origin {
            surface.data_mut()[slot][..2].copy_from_slice(&origin);
        }
    }
}

#[test]
fn pattern_origin_needs_a_painted_surface() {
    let world = evani_core::ecs::World::new();
    update_pattern_origin(&world, Some(0), || panic!("no material installed"));
}

#[cfg(all(test, feature = "painting"))]
#[test]
fn pattern_origin_preserves_other_lanes_and_only_updates_on_change() {
    use evani_render::kit_material::{DEFAULT_WGSL, KitMaterial};

    let mut world = evani_core::ecs::World::new();
    world.insert_resource(KitMaterial::default());
    update_pattern_origin(&world, Some(0), || panic!("no surface shader installed"));
    world.res_mut::<KitMaterial>().set_wgsl(DEFAULT_WGSL);
    update_pattern_origin(&world, None, || panic!("no pattern slot reserved"));
    update_pattern_origin(&world, Some(8), || [10., -4.]);
    assert_eq!(world.res::<KitMaterial>().data()[8], [10., -4., 0., 0.]);
    world.res_mut::<KitMaterial>().data_mut()[8][2..].copy_from_slice(&[1., 2.]);
    update_pattern_origin(&world, Some(8), || [11., 6.]);
    assert_eq!(world.res::<KitMaterial>().data()[8], [11., 6., 1., 2.]);
    let before = world.res::<KitMaterial>().generations();
    update_pattern_origin(&world, Some(8), || [11., 6.]);
    assert_eq!(world.res::<KitMaterial>().generations(), before);
}
