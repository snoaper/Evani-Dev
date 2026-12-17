//! Stepped block terrain, catalogue stone, lanterns and a gilded mining cart.
use evani_core::{
    effects::StyleClasses,
    plugin::{LookContext, LookPlugin, PluginError},
};
use evani_render::{mesh::MeshId, world::MeshInstance};
use evani_world_engram::style::{self, Day, District, Interpretation, Role as R};
type Parts = Vec<MeshInstance>;

mod districts;
#[cfg(feature = "sculpt")]
mod market;
mod models;

/// The lane's woodwork is built on the Fine lattice used in the market.
pub fn roadside(
    o: &mut Vec<MeshInstance>,
    lib: &mut evani_render::mesh::MeshLibrary,
    w: &evani_world_engram::Definition,
    h: &evani_world_engram::building::House,
) -> Option<[f32; 2]> {
    #[cfg(feature = "sculpt")]
    {
        market::roadside(o, lib, w, h)
    }
    #[cfg(not(feature = "sculpt"))]
    {
        let _ = (o, lib, w, h);
        None
    }
}

pub const ID: &str = "voxel";
#[derive(Default, Debug, Clone, Copy)]
pub struct VoxelLook;
impl LookPlugin for VoxelLook {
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
    use evani_core::ecs::{Stage, SystemDesc};
    {
        let mut kit = app
            .world
            .res_mut::<evani_render::kit_material::KitMaterial>();
        kit.set_wgsl(include_str!("surface.wgsl"));
        kit.data_mut().resize(8, [0.; 4]);
    }
    app.context(ID)
        .system(SystemDesc::new("voxel.lamps", Stage::Frame, lamps).order(-45));
}
pub fn day() -> Day {
    Day {
        palette: [
            0x6b8033, 0x3f7044, 0x7d4829, 0xc2bba7, 0x784a36, 0xa38b52, 0xa89192, 0x463b47,
            0x9991a5, 0xa36c41, 0xc7ad93, 0x91b3c5, 0x9c8794, 0xc7bdc9, 0xc38a38, 0xb0956d,
        ],
        sky: 0xb2b0cc,
        sun: [-0.50, 0.78, 0.37],
        ambient: [0.22, 0.26, 0.42],
        light: [1., 0.866, 0.633],
        intensity: 1.05,
        saturation: 1.,
        shadow: [0.35, 0.30, 0.55],
        shadow_strength: 0.35,
        ramp: "return max(n_dot_l,0.0);",
        rim: "return vec3<f32>(0.0);",
        fog: "if(distance>276.0){return 0.0;} return min(0.73,1.0-exp(-max(distance-21.0,0.0)*0.007));",
        tone: "let c=max(color,vec3<f32>(0.0)); let peak=max(c.x,max(c.y,c.z)); if(peak<=0.76){return c;} let compressed=1.0-0.0576/(peak-0.52); let scaled=c*(compressed/peak); return mix(scaled,vec3<f32>(compressed),1.0-1.0/(1.0+0.05*max(peak-compressed-0.15,0.0)));",
    }
}
impl Interpretation for VoxelLook {
    const PATTERN_ORIGIN: Option<usize> = Some(8);
    const ID: &'static str = ID;
    const GALLERY: &'static str = "WK08";
    const PAINTED_SKY: bool = cfg!(feature = "surface");
    const BLOCKS: bool = true;
    const CAVE: bool = true;
    const SCARF: bool = false;
    const BRIDGE_ROLE: R = R::Wood;
    #[cfg(feature = "sculpt")]
    fn walk_floor(x: f32, z: f32, terrain: f32) -> f32 {
        market::paver_height(x, z).map_or(terrain, |y| terrain.max(y))
    }
    fn terrain(mesh: evani_render::mesh::Mesh) -> evani_render::mesh::Mesh {
        use evani_voxel::{Size, mesh::quad};
        let unit = Size::Medium.edge_m();
        let mut m = evani_render::mesh::Mesh::default();
        let snap = |v: f32| (v / unit).round() * unit;
        let v = &mesh.vertices;
        for cell in mesh.indices.as_chunks::<6>().0 {
            let s = v[cell[0] as usize];
            let e = v[cell[5] as usize];
            let x = snap(s[0]);
            let z = snap(s[2]);
            let u = snap(e[0]);
            let w = snap(e[2]);
            let y = snap((s[1] + e[1]) * 0.5);
            let mut face = |p, n| quad(&mut m.vertices, &mut m.indices, p, n);
            face([[x, y, z], [x, y, w], [u, y, w], [u, y, z]], [0., 1., 0.]);
            let low = y - 0.75;
            for (f, n) in [(x, -1.), (u, 1.)] {
                face(
                    [[f, y, z], [f, y, w], [f, low, w], [f, low, z]],
                    [n, 0., 0.],
                );
            }
            for (f, n) in [(z, -1.), (w, 1.)] {
                face(
                    [[x, y, f], [u, y, f], [u, low, f], [x, low, f]],
                    [0., 0., n],
                );
            }
        }
        m
    }
    fn anchor(parts: &mut [MeshInstance], position: [f32; 3], yaw: f32, scale: f32) {
        let q = std::f32::consts::FRAC_PI_2;
        let size = (scale * 2.).round().max(1.) * 0.5;
        let cell = evani_voxel::Size::Tiny.edge_m();
        let turns = (yaw / q).round();
        style::transform(parts, position, (turns % 4.) * q, size);
        for part in parts {
            let mut extent = part.scale;
            if turns as i32 % 2 != 0 {
                extent.swap(0, 2);
            }
            for (p, w) in part.position.iter_mut().zip(extent) {
                let half = w * 0.5;
                *p = ((*p - half) / cell).round() * cell + half;
            }
        }
    }
    fn finish(m: &mut MeshInstance) {
        if matches!(
            m.mesh,
            MeshId::BEVEL_CUBE | MeshId::SPHERE | MeshId::CONE | MeshId::CYLINDER
        ) {
            m.mesh = MeshId::CUBE;
            let u = evani_voxel::Size::Fine.edge_m();
            m.scale = m.scale.map(|v| (v / u).round().max(1.) * u);
            m.position = m.position.map(|v| (v / u).round() * u);
        }
    }

    fn dress(o: &mut Parts, _jump: f32) {
        models::explorer(o);
    }
    fn tree(o: &mut Parts, s: f32, seed: u32) {
        models::pine(o, s, seed);
    }
    fn landmark(o: &mut Parts, _s: f32) {
        models::well(o);
    }
    fn car(o: &mut Parts, _s: f32) {
        models::cart(o);
    }
    #[cfg(feature = "sculpt")]
    fn sculpt(
        o: &mut Parts,
        lib: &mut evani_render::mesh::MeshLibrary,
        district: District,
        w: &evani_world_engram::Definition,
    ) -> bool {
        district == District::Market && market::build(o, lib, w)
    }
    fn details(o: &mut Parts, district: District, world: &evani_world_engram::Definition) {
        districts::build(o, district, world);
    }
}

// The fragment hook also compiles in the shadow pass, without frame uniforms.
// Pass the eye and the seven closest luminous blocks after gallery assembly.
// A negative radius selects blue crystals. The fixed table fits in 128 bytes.
#[cfg(feature = "surface")]
fn lamps(world: &mut evani_core::ecs::World) {
    use evani_render::{kit_material::KitMaterial, world::RenderWorld};
    let scene = world.res::<RenderWorld>();
    let [x, y, z] = scene.camera.eye;
    // The landscape camera aims well beyond the traveller. Restrict its focus
    // distance so the near light pool stays attached to the trail.
    let [dx, dy, dz] = std::array::from_fn(|i| scene.camera.target[i] - scene.camera.eye[i]);
    let ratio = 7.0 / dx.hypot(dy).hypot(dz).max(7.0);
    let [tx, ty, tz] = [x + ratio * dx, y + ratio * dy, z + ratio * dz];
    let mut table = [[0.; 4]; 8];
    table[0] = [x, y, z, 0.];
    let mut distances = [f32::INFINITY; 7];
    for m in &scene.meshes {
        let blue = m.material == R::Mist as u32 && m.color[2] > 1.4 && m.mesh == MeshId::CUBE;
        if !blue && m.material != R::Glow as u32 {
            continue;
        }
        let [u, v, w] = m.position;
        // Ignore small highlights such as the cap of a crystal.
        if m.scale[1] < 0.175 {
            continue;
        }
        let d = (tx - u).powi(2) + (ty - v).powi(2) + (tz - w).powi(2);
        if d >= distances[6] {
            continue;
        }
        let at = distances.partition_point(|prev| *prev <= d);
        distances.copy_within(at..6, at + 1);
        table.copy_within(at + 1..7, at + 2);
        distances[at] = d;
        table[at + 1] = [u, v, w, if blue { -2.25 } else { 2.75 }];
    }
    let mut kit = world.res_mut::<KitMaterial>();
    if kit.data()[..8] != table {
        kit.data_mut()[..8].copy_from_slice(&table);
    }
}
