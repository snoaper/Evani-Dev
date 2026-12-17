//! Near black foreground cutouts, mist layered ruins and isolated amber lights.
use evani_core::{
    effects::StyleClasses,
    plugin::{LookContext, LookPlugin, PluginError},
};
use evani_render::{mesh::MeshId, world::MeshInstance};
use evani_world_engram::style::{
    self, Day, District, Interpretation, Role as R, beam, block, orb, place,
};
type Parts = Vec<MeshInstance>;
mod frontage;

#[cfg(feature = "sculpt")]
mod coupe;
#[cfg(feature = "sculpt")]
mod forest;
#[cfg(feature = "sculpt")]
mod surface_mesh;

/// Steep abutments, a pierced lantern room, and loose ivy on the eaves.
pub fn roadside(
    o: &mut Vec<MeshInstance>,
    _: &mut evani_render::mesh::MeshLibrary,
    _: &evani_world_engram::Definition,
    h: &evani_world_engram::building::House,
) -> Option<[f32; 2]> {
    let top = 2.69 + f32::from(h.tiers() - 1) * 1.51;
    frontage::belfry(o, h.width, top, h.tiers());
    let eave = h.width * 0.47;
    for s in [-1., 1.] {
        for z in [-1.579, 1.579] {
            beam(
                o,
                R::Ink,
                [s * (eave + 0.233), 0.019, z],
                [s * (eave - 0.094), top + 0.42, z],
                0.321,
                0.339,
            );
            place(
                o,
                MeshId::CONE,
                R::Ink,
                [s * (eave - 0.094), top + 0.829, z],
                [0.434, 1.082, 0.426],
                0.824,
            );
            vine(o, [s * eave, top - 0.009, z], 1.55, 2.46 * s + z);
        }
        let x = h.width * 0.494 * s;
        for u in [-1., 1.] {
            let z = 0.82 * u;
            place(
                o,
                MeshId::BEVEL_CUBE,
                R::Glow,
                [x, 1.641, z],
                [0.136, 1.203, 0.314],
                0.411,
            );
            block(o, R::Ink, [x + s * 0.075, 1.513, z], [0.083, 0.062, 0.409]);
        }
    }
    if h.tiers() == 3 {
        let roof = top + h.width * 0.385;
        for x in [-0.59, 0.59] {
            for z in [-0.59, 0.59] {
                block(o, R::Ink, [x, roof + 0.256, z], [0.186, 2.377, 0.19]);
            }
        }
        orb(o, R::Glow, [0., roof + 0.643, 0.], [0.723, 1.25, 0.741]);
        for y in [roof, roof + 1.249] {
            block(o, R::Ink, [0., y, 0.], [1.779, 0.21, 1.863]);
        }
        place(
            o,
            MeshId::CONE,
            R::Roof,
            [0., roof + 2.068, 0.],
            [2.409, 1.741, 2.37],
            0.691,
        );
        beam(
            o,
            R::Ink,
            [0., roof + 2.518, 0.],
            [0., roof + 3.711, 0.],
            0.075,
            0.074,
        );
    }
    None
}

pub const ID: &str = "silhouette-atmosphere";
#[derive(Default, Debug, Clone, Copy)]
pub struct SilhouetteAtmosphereLook;
impl LookPlugin for SilhouetteAtmosphereLook {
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
const LAMP: [f32; 2] = [10.95, 29.0];
#[cfg(feature = "sculpt")]
const LENS: [f32; 3] = [0.075, 0.075, 0.042];
#[cfg(not(feature = "sculpt"))]
const LENS: [f32; 3] = [0.127, 0.127, 0.072];

#[cfg(feature = "surface")]
pub fn surface(app: &mut evani_core::App) {
    surface_at(app, |_| [0.; 2]);
}
#[cfg(feature = "surface")]
pub fn surface_at(app: &mut evani_core::App, offset: fn(&evani_core::ecs::World) -> [f32; 2]) {
    use evani_core::ecs::{Stage, SystemDesc};
    use evani_render::kit_material::KitMaterial;
    {
        let mut mat = app.world.res_mut::<KitMaterial>();
        mat.set_wgsl(include_str!("surface.wgsl"));
        mat.data_mut().resize(6, [0.; 4]);
        mat.data_mut()[4] = [LAMP[0], LAMP[1], 0., 0.];
    }
    app.context(ID).system(
        SystemDesc::new("silhouette.reflections", Stage::Frame, move |world| {
            let origin = offset(world);
            reflections(world, origin);
        })
        .order(-45),
    );
}

// After gallery assembly the rear lenses carry the actual kart transform.
// The shadow pass and the forward material receive the same world positions.
#[cfg(feature = "surface")]
fn reflections(world: &mut evani_core::ecs::World, [ox, oz]: [f32; 2]) {
    use evani_render::{kit_material::KitMaterial, world::RenderWorld};
    let scene = world.res::<RenderWorld>();
    let Some(houses) = world.try_res::<evani_world_engram::Definition>() else {
        return;
    };
    let mut mat = world.res_mut::<KitMaterial>();
    let data = mat.data_mut();
    data.clear();
    for m in scene
        .meshes
        .iter()
        .rev()
        .filter(|m| m.material == R::Glow as u32 && m.mesh == MeshId::SPHERE && m.scale == LENS)
        .take(4)
    {
        let [_, y, _, w] = m.rotation;
        data.push([
            m.position[0],
            m.position[2],
            -2.0 * y * w,
            2.0 * y * y - 1.0,
        ]);
    }
    let complete = if data.len() == 4 { 1. } else { 0. };
    data.resize(4, [0.; 4]);
    data.push([
        LAMP[0] + ox,
        LAMP[1] + oz,
        complete,
        houses.buildings.len() as f32,
    ]);
    // Keep the lamp and building records contiguous. Both depth and colour
    // passes read the same eye to calculate reflected and transmitted light.
    let [x, y, z] = scene.camera.eye;
    data.extend(
        houses
            .buildings
            .iter()
            .map(|h| [h.at[0] + ox, h.at[1] + oz - 1.85, 0., -1.]),
    );
    #[cfg(feature = "sculpt")]
    let eye = data.len();
    data.push([x, y, z, 0.]);
    #[cfg(feature = "sculpt")]
    {
        // The gallery's road mesh has one pair of shoulders per sample.
        // Derive the transverse coordinate from this same strip so wet
        // tracks follow the driving line even as the route changes.
        if let Some(library) = world.try_res::<evani_render::mesh::MeshLibrary>()
            && let Some(strip) = scene
                .meshes
                .iter()
                .filter(|m| m.material == R::Road as u32)
                .filter_map(|m| library.get(m.mesh))
                .find(|m| {
                    m.vertices.len() >= 32 && m.vertices.iter().all(|v| (v[1] - 0.08).abs() < 0.001)
                })
        {
            for pair in strip.vertices.as_chunks::<2>().0.iter().step_by(2) {
                let (a, b) = (pair[0], pair[1]);
                let dx = a[0] - b[0];
                let dz = a[2] - b[2];
                let length = dx.hypot(dz).max(0.0001);
                data.push([
                    (a[0] + b[0]) * 0.5 + ox,
                    (a[2] + b[2]) * 0.5 + oz,
                    dx / length,
                    dz / length,
                ]);
            }
            data[eye][3] = (data.len() - eye - 1) as f32;
        }
    }
}

pub fn day() -> Day {
    Day {
        palette: [
            0x39383f, 0x19181c, 0x161518, 0x454246, 0x17171a, 0x433e3c, 0x4c494a, 0x100f12,
            0x554f51, 0x201e21, 0x282327, 0x807d7d, 0x242325, 0xcac8c7, 0xffdba3, 0x211d20,
        ],
        sky: if cfg!(feature = "sculpt") {
            0xbfbfc4
        } else {
            0xc9c6c5
        },
        sun: [-0.29, 0.31, 0.90],
        ambient: [0.24, 0.24, 0.25],
        light: [0.909, 0.90, 0.88],
        intensity: 0.64,
        saturation: 0.71,
        shadow: [0.22, 0.22, 0.23],
        shadow_strength: 0.23,
        ramp: "return smoothstep(-0.21,0.82,n_dot_l);",
        rim: "return vec3<f32>(0.055,0.053,0.051)*smoothstep(0.9,1.0,1.0-n_dot_v)*smoothstep(0.08,0.55,n_dot_l);",
        fog: if cfg!(feature = "sculpt") {
            "if(distance>276.0){return 0.0;}
             let t = max(0.0, distance - 5.3);
             let low = 1.0 - smoothstep(0.1, 5.6, height);
             let floor_haze = 0.017 * low * smoothstep(0.0, 9.0, t);
             let upper = 0.34 + 0.63 * exp(-max(height - 2.0, 0.0)*0.073);
             let air = 1.0 - exp(-0.00037 * t*t - 0.000000092 * t*t*t*t);
             return min(0.93, floor_haze + upper * air + 0.064*smoothstep(0.0,8.0,t));"
        } else {
            "if(distance>276.0){return 0.0;}
            let f=max(distance-5.8,0.0);
            let low=1.0-smoothstep(0.0,7.6,height);
            let valley=0.19*low*smoothstep(0.0,19.0,f);
            let veil=0.50*(1.0-exp(-f*f*0.00225));
            let far_layer=0.30*(1.0-exp(-f*f*0.00028));
            return min(0.91, valley+veil+far_layer);"
        },
        tone: "return clamp(color*0.979+vec3<f32>(0.003),vec3<f32>(0.0),vec3<f32>(1.0));",
    }
}

impl Interpretation for SilhouetteAtmosphereLook {
    const ID: &'static str = ID;
    const PAINTED_SKY: bool = cfg!(feature = "surface");
    const GALLERY: &'static str = "WK22";
    const HAZE: bool = true;
    const BRIDGE_ROLE: R = R::Wood;
    const CUSTOM_BODY: bool = true;

    #[cfg(feature = "sculpt")]
    fn sculpt_vehicle(o: &mut Parts, lib: &mut evani_render::mesh::MeshLibrary) -> bool {
        coupe::build(o, lib)
    }
    #[cfg(feature = "sculpt")]
    fn wheel_axis(index: usize) -> Option<([f32; 3], f32)> {
        coupe::wheel_axis(index)
    }

    #[cfg(feature = "sculpt")]
    fn verge(
        o: &mut Parts,
        lib: &mut evani_render::mesh::MeshLibrary,
        samples: &[[f32; 4]],
        height: &dyn Fn(f32, f32) -> f32,
    ) -> bool {
        Self::verge_with_contacts(o, lib, samples, height, &mut Vec::new())
    }
    #[cfg(feature = "sculpt")]
    fn verge_with_contacts(
        o: &mut Parts,
        lib: &mut evani_render::mesh::MeshLibrary,
        samples: &[[f32; 4]],
        height: &dyn Fn(f32, f32) -> f32,
        contacts: &mut Vec<evani_world_engram::style::Contact>,
    ) -> bool {
        forest::build(o, lib, samples, height, contacts)
    }

    fn finish(m: &mut MeshInstance) {
        if m.material == R::Glow as u32 {
            // Dim the many lit panes, keeping the small lenses luminous.
            let intensity = if m.scale == LENS && cfg!(feature = "sculpt") {
                1.02
            } else if m.mesh == MeshId::SPHERE {
                0.62
            } else {
                0.32
            };
            m.color = [intensity, intensity, intensity, 1.0];
        }
    }

    fn details(o: &mut Parts, district: District, world: &evani_world_engram::Definition) {
        Self::details_with_contacts(o, district, world, &mut Vec::new())
    }
    fn details_with_contacts(
        o: &mut Parts,
        district: District,
        world: &evani_world_engram::Definition,
        contacts: &mut Vec<evani_world_engram::style::Contact>,
    ) {
        match district {
            District::Market => market(o, world, contacts),
            District::Crossing => crossing(o),
            District::Overlook | District::Bend => {}
        }
    }

    fn dress(o: &mut Parts, k: f32) {
        // The small traveller leans into the jump. Split the silhouette at
        // the knees and elbows so the pose reads even without any fill light.
        let neck = 0.17 * k;
        orb(o, R::Cloth, [0., 0.93, neck * 0.44], [0.432, 0.62, 0.361]);
        orb(o, R::Ink, [0., 0.733, -0.032], [0.451, 0.226, 0.418]);
        orb(o, R::Ink, [0., 1.363, neck + 0.026], [0.459, 0.426, 0.424]);
        orb(o, R::Ink, [0., 1.469, neck - 0.017], [0.522, 0.363, 0.512]);
        orb(o, R::Ink, [0., 1.531, neck + 0.14], [0.42, 0.148, 0.34]);
        orb(o, R::Cloth, [0., 1.181, neck], [0.486, 0.148, 0.411]);
        for s in [-1., 1.] {
            orb(
                o,
                R::Glow,
                [s * 0.122, 1.386, neck + 0.205],
                [0.035, 0.043, 0.033],
            );
            beam(
                o,
                R::Ink,
                [s * 0.135, 1.541, neck - 0.086],
                [s * 0.208, 1.354, neck - 0.246],
                0.085,
                0.064,
            );
            let hip = [s * 0.087, 0.71, 0.];
            let knee = [
                s * 0.102,
                0.411 + k * (0.14 + 0.111 * s),
                0.042 + k * (0.065 + 0.212 * s),
            ];
            let ankle = [
                s * 0.132,
                0.11 + k * (0.223 - 0.035 * s),
                0.062 * s + k * (0.415 * s - 0.107),
            ];
            beam(o, R::Cloth, hip, knee, 0.162, 0.153);
            orb(o, R::Cloth, knee, [0.15; 3]);
            beam(o, R::Ink, knee, ankle, 0.114, 0.115);
            orb(o, R::Ink, ankle, [0.15, 0.207, 0.162]);
            orb(
                o,
                R::Ink,
                [ankle[0], ankle[1] - 0.033, ankle[2] + 0.066],
                [0.154, 0.154, 0.276],
            );
            let elbow = [s * 0.251, 0.862 + 0.035 * k, neck - 0.047 - 0.19 * s * k];
            let glove = [
                s * 0.264,
                0.684 + k * (0.256 - 0.117 * s),
                neck + 0.063 - 0.416 * s * k,
            ];
            beam(
                o,
                R::Cloth,
                [s * 0.147, 1.11, neck * 0.81],
                elbow,
                0.155,
                0.143,
            );
            orb(o, R::Cloth, elbow, [0.139; 3]);
            beam(o, R::Cloth, elbow, glove, 0.119, 0.116);
            orb(o, R::Ink, glove, [0.113, 0.135, 0.128]);
            let mut last = [s * 0.092, 1.172, neck - 0.091];
            for j in 1..=8 {
                let t = j as f32 / 8.;
                let tip = [
                    s * (0.092 + 0.104 * t) + 0.155 * t,
                    1.172
                        + t * (0.263 * k - 0.174 + s * 0.096)
                        + 0.069 * (t * 7.0 + s * 0.73).sin(),
                    neck - 0.091 - (1.031 + 0.132 * s) * t,
                ];
                beam(o, R::Cloth, last, tip, 0.115 - 0.079 * t, 0.182 - 0.131 * t);
                last = tip;
            }
        }
    }

    fn tree(o: &mut Parts, scale: f32, seed: u32) {
        // Vary the trunk bends, crown shape and branching rhythm separately.
        let mut state = seed.wrapping_mul(2654435761);
        let mut sample = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 8) as f32 / 16777216.0
        };
        let h = 3.41 + sample() * 1.97;
        let tilt = sample() * 1.36 - 0.68;
        let elbow = [tilt * 0.52, h * 0.32, 0.13];
        let fork = [tilt, h * 0.51, -0.024];
        beam(o, R::Wood, [0., -0.29, 0.], elbow, 0.491, 0.472);
        beam(o, R::Wood, elbow, fork, 0.367, 0.354);
        orb(o, R::Wood, elbow, [0.48; 3]);
        let span = 1.38 + sample() * 1.027;
        let branches = if scale >= 1.0 { 8 } else { 5 + (seed % 3) };
        for j in 0..branches {
            let angle = 2.4 * j as f32 + sample() * 0.821;
            let (s, c) = angle.sin_cos();
            let rise = 0.63 + 0.38 * j as f32 / branches as f32 + sample() * 0.055;
            let length = span * (1.63 - rise) * (0.72 + 0.57 * sample());
            let tip = [tilt + c * length, h * rise, s * length];
            let bend = [
                tilt + c * length * 0.61,
                h * (rise - 0.153),
                s * length * 0.42,
            ];
            beam(o, R::Wood, fork, bend, 0.207, 0.182);
            beam(o, R::Wood, bend, tip, 0.118, 0.124);
            for k in 0..5 {
                let (u, v) = (angle + 2.42 * k as f32).sin_cos();
                let r = 0.356 + 0.435 * sample();
                let base = [
                    tip[0] + u * r,
                    tip[1] + 0.72 * (sample() - 0.48),
                    tip[2] + v * r,
                ];
                beam(o, R::Wood, tip, base, 0.052, 0.047);
                let mass = 0.52 + 0.43 * sample();
                place(
                    o,
                    MeshId::LOW_SPHERE,
                    R::Leaf,
                    base,
                    [mass, 0.42 * mass, 0.81 * mass],
                    0.81,
                );
                if scale >= 1.0 {
                    if scale > 1.15 && k == 0 && j % 2 == 0 {
                        vine(o, base, 0.61 + 0.7 * sample(), angle);
                    }
                    let end = [
                        base[0] + u * 0.53,
                        base[1] - 0.29 * sample(),
                        base[2] + v * 0.53,
                    ];
                    beam(o, R::Wood, base, end, 0.026, 0.021);
                    for side in [-1., 1.] {
                        let sprig = [
                            end[0] + 0.119 * v * side + u * 0.09,
                            end[1] + sample() * 0.24 - 0.11,
                            end[2] - 0.119 * u * side + v * 0.09,
                        ];
                        leaf(o, end, sprig, 0.108);
                    }
                }
            }
        }
    }

    fn landmark(o: &mut Parts, _s: f32) {
        block(o, R::Wall, [0., 2.045, 0.], [1.68, 4.105, 1.533]);
        block(o, R::Wood, [0., 4.046, 0.], [1.98, 0.182, 1.847]);
        block(o, R::Ink, [0., 4.627, 0.], [1.21, 1.105, 1.16]);
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                block(
                    o,
                    R::Wall,
                    [s * 0.733, 4.643, t * 0.659],
                    [0.219, 1.16, 0.217],
                );
            }
            block(o, R::Glow, [s * 0.21, 4.676, -0.591], [0.131, 0.456, 0.038]);
        }
        block(o, R::Wood, [0., 5.214, 0.], [1.99, 0.18, 1.836]);
        place(
            o,
            MeshId::CONE,
            R::Roof,
            [0., 6.021, 0.],
            [2.43, 1.61, 2.38],
            1.,
        );
        place(
            o,
            MeshId::CONE,
            R::Ink,
            [0., 6.883, 0.],
            [1.01, 1.94, 1.01],
            1.,
        );
        orb(o, R::Ink, [0., 7.867, 0.], [0.146; 3]);
        block(o, R::Ink, [0., 7.991, 0.], [0.04, 0.522, 0.04]);
    }

    fn car(o: &mut Parts, _s: f32) {
        block(o, R::Ink, [0., 0.477, 0.], [1.608, 0.465, 2.158]);
        orb(o, R::Ink, [0., 0.695, 0.009], [1.71, 0.384, 2.344]);
        // Open rear glass between roof and parcel shelf, with two headrests.
        orb(o, R::Ink, [0., 1.142, 0.026], [1.099, 0.136, 1.104]);
        block(o, R::Wood, [0., 0.789, -0.59], [1.35, 0.104, 0.52]);
        for s in [-1., 1.] {
            orb(o, R::Ink, [s * 0.667, 0.613, -0.67], [0.571, 0.445, 0.929]);
            orb(o, R::Ink, [s * 0.663, 0.613, 0.65], [0.548, 0.438, 0.91]);
            block(o, R::Ink, [s * 0.31, 0.857, 0.017], [0.222, 0.213, 0.186]);
            for end in [-1., 1.] {
                beam(
                    o,
                    R::Ink,
                    [s * 0.651, 0.76, end * 0.766],
                    [s * 0.433, 1.15, end * 0.241],
                    0.097,
                    0.112,
                );
            }
            beam(
                o,
                R::Wood,
                [s * 0.611, 0.785, -0.801],
                [s * 0.707, 0.915, -0.905],
                0.069,
                0.09,
            );
            block(o, R::Ink, [s * 0.829, 0.962, -0.912], [0.044, 0.21, 0.273]);
            block(
                o,
                R::Wood,
                [s * 0.565, 0.596, -1.083],
                [0.417, 0.207, 0.083],
            );
            for x in [0.469, 0.648] {
                orb(o, R::Ink, [s * x, 0.594, -1.121], [0.168, 0.168, 0.072]);
                orb(o, R::Glow, [s * x, 0.594, -1.151], LENS);
            }
            orb(o, R::Trim, [s * 0.495, 0.31, -1.066], [0.156, 0.142, 0.162]);
            orb(o, R::Ink, [s * 0.495, 0.31, -1.113], [0.113, 0.091, 0.097]);
        }
        block(o, R::Ink, [0., 0.943, -0.89], [1.698, 0.064, 0.226]);
        block(o, R::Wood, [0., 0.44, -1.082], [1.61, 0.053, 0.106]);
    }
}

// Orient each small leaf along its tip instead of aligning it to the axes.
fn leaf(o: &mut Parts, a: [f32; 3], b: [f32; 3], width: f32) {
    beam(o, R::Leaf, a, b, width, width * 0.72);
    if let Some(m) = o.last_mut() {
        m.mesh = MeshId::LOW_SPHERE;
        m.scale[2] *= 1.115;
    }
}

fn vine(o: &mut Parts, start: [f32; 3], length: f32, phase: f32) {
    let mut prev = start;
    for j in 1..=7 {
        let t = j as f32 / 7.0;
        let angle = phase + t * 6.44;
        let p = [
            start[0] + 0.109 * angle.sin() * t,
            start[1] - length * t,
            start[2] + 0.063 * angle.cos(),
        ];
        beam(o, R::Wood, prev, p, 0.028 - 0.014 * t, 0.022);
        let dir = if j % 2 == 0 { 1. } else { -1. };
        if j != 6 {
            leaf(
                o,
                p,
                [
                    p[0] + dir * (0.092 + 0.048 * angle.sin()),
                    p[1] - 0.129,
                    p[2] + 0.041,
                ],
                0.074,
            );
        }
        prev = p;
    }
}

fn crossing(o: &mut Parts) {
    // Root curtains and wind-bent grass at the lip of the two ledges.
    for (x0, x1) in [(-13.1, -7.24), (-3.88, 1.14)] {
        for j in 0..18 {
            let f = j as f32;
            let x = x0 + (x1 - x0) * (f + 0.54 + 0.19 * (f * 1.67).cos()) / 18.;
            let z = 19.61 + 0.41 * (f * 3.86).sin();
            let h = 0.19 + 0.115 * (f * 2.39).cos();
            for s in [-1.0_f32, 0., 1.] {
                leaf(
                    o,
                    [x, 0.592, z],
                    [
                        x + h * (s + 0.39),
                        0.61 + h * (1. - 0.28 * s.abs()),
                        z - 0.13 * s,
                    ],
                    0.066,
                );
            }
            if j % 3 != 0 {
                let p = [x, 0.513, 20.938];
                beam(o, R::Leaf, [x, 0.609, 20.39], p, 0.047, 0.059);
                vine(o, p, 0.781 + 0.392 * (f * 2.016).cos(), f);
            }
        }
    }
}

fn market(
    o: &mut Parts,
    world: &evani_world_engram::Definition,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) {
    let [x, z] = LAMP;
    let post = x - 0.716;
    block(o, R::Ink, [post, 1.374, z], [0.106, 2.74, 0.106]);
    contacts.push(evani_world_engram::style::Contact::Trunk(
        [post, 0., z],
        0.06,
        2.74,
    ));
    block(o, R::Rock, [post, 0.24, z], [0.27, 0.473, 0.259]);
    block(o, R::Ink, [x - 0.333, 2.519, z], [1.159, 0.093, 0.116]);
    beam(
        o,
        R::Wood,
        [post, 2.076, z],
        [x - 0.314, 2.522, z],
        0.067,
        0.088,
    );
    orb(o, R::Ink, [post, 2.769, z], [0.156; 3]);
    beam(o, R::Ink, [x, 2.534, z], [x, 2.225, z], 0.027, 0.027);
    place(
        o,
        MeshId::CONE,
        R::Ink,
        [x, 2.18, z],
        [0.458, 0.208, 0.458],
        1.,
    );
    block(o, R::Glow, [x, 1.94, z], [0.249, 0.309, 0.241]);
    block(o, R::Ink, [x, 1.783, z], [0.305, 0.044, 0.312]);
    orb(o, R::Ink, [x, 1.738, z], [0.083, 0.132, 0.083]);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            beam(
                o,
                R::Ink,
                [x + s * 0.119, 1.767, z + t * 0.119],
                [x + s * 0.14, 2.094, z + t * 0.14],
                0.024,
                0.024,
            );
        }
    }
    // A short quay rail beside the lantern, clear of the market approach.
    for j in 0..4 {
        let f = j as f32;
        let a = [post - 0.421 * f, 0.378, z - 0.86 * f];
        let size = [0.166, 0.722, 0.166];
        block(o, R::Wood, a, size);
        contacts.push(evani_world_engram::style::Contact::Block(a, size));
        if j < 3 {
            for h in [0.29, 0.596] {
                let from = [a[0], h, a[2]];
                let to = [a[0] - 0.421, h, a[2] - 0.86];
                beam(o, R::Wood, from, to, 0.064, 0.066);
                contacts.push(evani_world_engram::style::Contact::Rail(from, to, 0.033));
            }
        }
    }
    for house in &world.buildings {
        let [cx, cz] = house.at;
        let y = 2.90 + (house.tiers() - 1) as f32 * 1.53;
        for j in 0..4 {
            let f = j as f32;
            let root = [
                cx - house.width * (0.466 - 0.045 * f),
                y + 0.061 * f,
                cz - 2.067,
            ];
            beam(
                o,
                R::Wood,
                [root[0], y - 0.067, cz - 1.665],
                root,
                0.042,
                0.04,
            );
            vine(o, root, 0.94 + 0.37 * (f * 2.69).cos(), f);
        }
    }
}
