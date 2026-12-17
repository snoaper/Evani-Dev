//! Granulated pigments, chalky washes, coral blossom and blue green masonry.
use evani_core::{
    effects::StyleClasses,
    plugin::{LookContext, LookPlugin, PluginError},
};
use evani_render::{math::quat_axis_angle, mesh::MeshId, world::MeshInstance};
use evani_world_engram::style::{
    self, Day, District, Interpretation, Role as R, beam, block, orb, place,
};
type Parts = Vec<MeshInstance>;
mod frontage;
#[cfg(feature = "sculpt")]
mod sculpt;

/// The same coral brush marks and chalk-blue shutters as the hill town.
pub fn roadside(
    o: &mut Vec<MeshInstance>,
    _: &mut evani_render::mesh::MeshLibrary,
    _: &evani_world_engram::Definition,
    h: &evani_world_engram::building::House,
) -> Option<[f32; 2]> {
    let top = 2.69 + f32::from(h.tiers() - 1) * 1.51;
    frontage::veranda(o, h.width, top, h.tiers());
    for sign in [-1., 1.] {
        let q = sign * h.width * 0.32;
        for wing in [-1., 1.] {
            let x = q + wing * ((h.width * 0.2).min(1.05) * 0.58 + 0.105);
            place(
                o,
                MeshId::BEVEL_CUBE,
                R::Glass,
                [x, 1.64, -1.817],
                [0.238, 1.133, 0.096],
                0.886,
            );
            for k in 0..5 {
                block(
                    o,
                    R::Leaf,
                    [x, 1.221 + k as f32 * 0.205, -1.882],
                    [0.19, 0.026, 0.057],
                );
            }
        }
        for j in 0..7 {
            let t = j as f32;
            let x = q + sign * 0.39 * (t * 0.721).sin();
            let y = top - 0.284 - t * 0.202;
            stroke(
                o,
                R::Wood,
                [x, y, -1.915],
                [q + sign * 0.39 * ((t + 1.) * 0.721).sin(), y - 0.21, -1.915],
                0.018,
                0.027,
                0.91,
            );
            for a in [-1., 1.] {
                dab(
                    o,
                    R::Leaf,
                    [x + a * 0.066, y - 0.082, -1.945],
                    [0.174, 0.111, 0.092],
                    0.912,
                );
                dab(
                    o,
                    R::Accent,
                    [x + a * 0.136, y - 0.034, -1.988],
                    [0.119, 0.129, 0.114],
                    1.18 + a * 0.133,
                );
            }
        }
    }
    if h.tiers() >= 3 {
        let stem = top + h.width * 0.298;
        block(o, R::Wall, [0., stem + 0.316, 0.], [1.281, 1.079, 1.442]);
        for x in [-0.493, 0.493] {
            block(o, R::Rock, [x, stem + 1.238, 0.], [0.168, 0.916, 0.873]);
        }
        place(
            o,
            MeshId::CYLINDER,
            R::Trim,
            [0., stem + 1.189, 0.],
            [0.533, 0.611, 0.539],
            0.89,
        );
        place(
            o,
            MeshId::CONE,
            R::Glass,
            [0., stem + 2.113, 0.],
            [2.179, 0.966, 2.024],
            1.11,
        );
        dab(
            o,
            R::Trim,
            [0., stem + 2.62, 0.],
            [0.148, 0.201, 0.154],
            1.166,
        );
    }
    None
}

pub const ID: &str = "watercolour";
#[derive(Default, Debug, Clone, Copy)]
pub struct WatercolourLook;
impl LookPlugin for WatercolourLook {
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
pub fn day() -> Day {
    Day {
        palette: [
            0xcaba87, 0x658e80, 0x86513e, 0xffdfbb, 0xb8514e, 0xe7ae54, 0x64868c, 0x413742,
            0x64959b, 0xc07b58, 0xe47c83, 0x7db5bb, 0x819290, 0xfff6f0, 0xffda92, 0xf9bd93,
        ],
        sky: 0xf8eae5,
        sun: [-0.60, 0.65, -0.43],
        ambient: [0.50, 0.53, 0.56],
        light: [1., 0.90, 0.77],
        intensity: 0.68,
        saturation: 0.99,
        shadow: [0.23, 0.39, 0.49],
        shadow_strength: 0.45,
        ramp: "return 0.15+0.72*smoothstep(-0.2,0.68,n_dot_l);",
        rim: "return (vec3<f32>(0.016,0.005,0.003)-0.25*base)*(1.0-smoothstep(0.0,0.28,n_dot_v));",
        #[cfg(feature = "sculpt")]
        fog: "if(distance>276.0){return 0.0;} return min(0.76,1.0-exp(-max(distance-6.0,0.0)*0.0097));",
        #[cfg(not(feature = "sculpt"))]
        fog: "if(distance>276.0){return 0.0;} return min(0.69,1.0-exp(-max(distance-5.0,0.0)*0.012));",
        tone: "return clamp(color*vec3<f32>(0.94,0.93,0.92)+vec3<f32>(0.028,0.019,0.022),vec3<f32>(0.0),vec3<f32>(1.0));",
    }
}

type Point = [f32; 3];

// A brush-shaped ellipsoid whose ends overlap the next stroke in a curve.
fn stroke(o: &mut Parts, role: R, a: Point, b: Point, width: f32, depth: f32, tint: f32) {
    beam(o, role, a, b, width, depth);
    if let Some(m) = o.last_mut() {
        m.mesh = MeshId::LOW_SPHERE;
        m.scale[2] += width.min(depth) * 0.83;
        m.color = [tint, tint, tint, 1.0];
    }
}
fn dab(o: &mut Parts, role: R, p: Point, size: Point, tint: f32) {
    place(o, MeshId::LOW_SPHERE, role, p, size, tint);
}

impl Interpretation for WatercolourLook {
    const PATTERN_ORIGIN: Option<usize> = Some(0);
    const ID: &'static str = ID;
    const PAINTED_SKY: bool = cfg!(feature = "surface");
    const GALLERY: &'static str = "WK14";
    const RUINS: bool = true;
    const CANOPY: R = R::Accent;
    const FOUNTAIN: bool = true;
    const CUSTOM_BODY: bool = true;

    #[cfg(feature = "sculpt")]
    fn landscape(
        o: &mut Parts,
        lib: &mut evani_render::mesh::MeshLibrary,
        w: &evani_world_engram::Definition,
        height: &dyn Fn(f32, f32) -> f32,
    ) -> bool {
        Self::landscape_with_contacts(o, lib, w, height, &mut Vec::new())
    }
    #[cfg(feature = "sculpt")]
    fn landscape_with_contacts(
        o: &mut Parts,
        lib: &mut evani_render::mesh::MeshLibrary,
        w: &evani_world_engram::Definition,
        height: &dyn Fn(f32, f32) -> f32,
        contacts: &mut Vec<evani_world_engram::style::Contact>,
    ) -> bool {
        sculpt::landscape(o, lib, w, height, contacts)
    }
    #[cfg(feature = "sculpt")]
    fn sculpt_actor(o: &mut Parts, lib: &mut evani_render::mesh::MeshLibrary, jump: f32) -> bool {
        sculpt::actor(o, lib, jump)
    }

    fn dress(o: &mut Parts, k: f32) {
        let lean = 0.03 + 0.18 * k;
        for side in [-1., 1.] {
            let front = side > 0.;
            let hip = [side * 0.10, 0.74, 0.0];
            let knee = [
                side * 0.117,
                0.424 + k * if front { 0.26 } else { 0.032 },
                0.044 + side * (0.046 + k * 0.272),
            ];
            let ankle = [
                side * 0.135,
                0.118 + k * if front { 0.306 } else { 0.236 },
                side * (0.082 + k * 0.464),
            ];
            stroke(o, R::Glass, hip, knee, 0.202, 0.191, 0.70);
            dab(o, R::Glass, knee, [0.156, 0.15, 0.157], 0.79);
            stroke(o, R::Wall, knee, ankle, 0.108, 0.116, 0.78);
            let cuff = std::array::from_fn(|i| ankle[i] + (knee[i] - ankle[i]) * 0.57);
            stroke(o, R::Wood, ankle, cuff, 0.15, 0.161, 0.81);
            dab(o, R::Cloth, cuff, [0.172, 0.071, 0.17], 1.11);
            let toe = [
                ankle[0],
                ankle[1] - 0.055 - side * k * 0.038,
                ankle[2] + 0.139,
            ];
            stroke(
                o,
                R::Wood,
                [ankle[0], ankle[1] - 0.045, ankle[2] - 0.047],
                toe,
                0.166,
                0.129,
                0.83,
            );
            stroke(
                o,
                R::Ink,
                [ankle[0], ankle[1] - 0.09, ankle[2] - 0.039],
                [toe[0], toe[1] - 0.043, toe[2]],
                0.164,
                0.040,
                0.86,
            );
            let shoulder = [side * 0.171, 1.084, lean];
            let elbow = [
                side * 0.249,
                0.851 + k * if front { 0.068 } else { 0.144 },
                lean - side * (0.05 + k * 0.207),
            ];
            let hand = [
                side * 0.26,
                0.644 + k * if front { 0.193 } else { 0.48 },
                0.117 + lean - side * (0.072 + k * 0.323),
            ];
            stroke(o, R::Cloth, shoulder, elbow, 0.171, 0.171, 1.1);
            dab(o, R::Wall, elbow, [0.142, 0.132, 0.144], 0.88);
            stroke(o, R::Wood, elbow, hand, 0.112, 0.115, 1.1);
            dab(o, R::Skin, hand, [0.116, 0.13, 0.12], 1.);
        }
        // Tunic, flared coat tails, belt and cross-body satchel.
        stroke(
            o,
            R::Cloth,
            [0., 0.765, 0.],
            [0., 1.119, lean],
            0.428,
            0.301,
            1.06,
        );
        for side in [-1., 1.] {
            stroke(
                o,
                R::Cloth,
                [side * 0.063, 0.87, 0.0],
                [side * 0.172, 0.633 + 0.086 * k, -0.149 - 0.123 * k],
                0.222,
                0.16,
                0.9,
            );
        }
        dab(
            o,
            R::Wood,
            [0., 0.821, lean * 0.2],
            [0.465, 0.118, 0.359],
            0.74,
        );
        beam(
            o,
            R::Wood,
            [-0.167, 1.164, lean - 0.129],
            [0.175, 0.785, -0.163],
            0.063,
            0.046,
        );
        block(o, R::Wood, [0.18, 0.756, -0.151], [0.194, 0.201, 0.13]);
        block(o, R::Cloth, [0.18, 0.796, -0.195], [0.208, 0.102, 0.073]);
        dab(
            o,
            R::Trim,
            [0.18, 0.765, -0.233],
            [0.044, 0.046, 0.025],
            1.19,
        );
        let head = lean + 0.042;
        orb(o, R::Skin, [0., 1.398, head], [0.43, 0.476, 0.418]);
        orb(o, R::Wood, [0., 1.506, head - 0.079], [0.476, 0.419, 0.471]);
        for side in [-1., 1.] {
            dab(
                o,
                R::Skin,
                [0.206 * side, 1.375, head],
                [0.089, 0.124, 0.087],
                0.91,
            );
            dab(
                o,
                R::Ink,
                [0.086 * side, 1.39, head + 0.189],
                [0.041, 0.064, 0.026],
                0.61,
            );
            for j in 0..4 {
                let t = j as f32 * 0.08;
                stroke(
                    o,
                    R::Wood,
                    [side * (0.133 - t * 0.4), 1.55 + t * 0.49, head + 0.119 - t],
                    [
                        side * (0.178 + t * 0.24),
                        1.425 + t * 0.77,
                        head + 0.124 - 2.03 * t,
                    ],
                    0.139,
                    0.139,
                    0.91 + t * 2.,
                );
            }
        }
        for i in 0..3 {
            let v = i as f32;
            stroke(
                o,
                R::Wood,
                [-0.04, 1.559, head - 0.194],
                [-0.09 - v * 0.042, 1.65 - v * 0.111, head - 0.438 - k * 0.06],
                0.126,
                0.13,
                1.25 - v * 0.11,
            );
        }

        // Two hems twist independently as the scarf catches the wind.
        orb(o, R::Roof, [0., 1.187, lean], [0.518, 0.181, 0.425]);
        for (tail, length) in [(0., 1.28), (1., 0.937)] {
            let point = |t: f32| {
                [
                    -0.066 - t * (0.51 - 0.23 * k - tail * 0.23) + (t * 5.7).sin() * 0.055,
                    1.19 + t * (0.15 + k * 0.23 - tail * 0.25) + (t * 7.7).sin() * 0.106
                        - 0.251 * t * t,
                    lean - 0.15 - length * t,
                ]
            };
            for i in 0..10 {
                let f = i as f32 * 0.1;
                let width = 0.153 - 0.043 * tail - 0.064 * f * f;
                beam(
                    o,
                    R::Roof,
                    point(f),
                    point(f + 0.104),
                    width,
                    0.074 + width * (f * 6.3).sin().abs() * 0.45,
                );
                stroke(
                    o,
                    R::Cloth,
                    point(f),
                    point(f + 0.1),
                    width * 1.1,
                    0.043,
                    1.12,
                );
            }
        }
    }

    fn tree(o: &mut Parts, size: f32, seed: u32) {
        let phase = seed as f32 * 2.71;
        let h = 2.53 + 0.38 * phase.sin();
        let knee = [-0.23, 0.87, 0.16];
        let fork = [0.127, 1.53, 0.048];
        stroke(o, R::Wood, [0.094, -0.35, 0.], knee, 0.445, 0.425, 0.92);
        stroke(o, R::Wood, knee, fork, 0.33, 0.31, 1.13);
        let near = size >= 0.98;
        if near {
            for j in 0..4 {
                let (s, c) = (j as f32 * 1.63).sin_cos();
                stroke(
                    o,
                    R::Wood,
                    [0.0, 0.41, 0.07],
                    [s * 0.68, -0.091, c * 0.53],
                    0.217,
                    0.172,
                    0.92,
                );
                stroke(
                    o,
                    R::Cloth,
                    [s * 0.174, 0.01, c * 0.19],
                    [knee[0] + s * 0.183, knee[1], knee[2] + c * 0.173],
                    0.073,
                    0.083,
                    0.91,
                );
            }
        }
        let canopy = if seed % 4 == 1 { R::Leaf } else { R::Accent };
        for j in 0..6 {
            let a = phase + 2.40 * j as f32;
            let (s, c) = a.sin_cos();
            let radius = 0.98 + (a * 0.7).sin() * 0.32;
            let tip = [radius * c + 0.21, h + 0.38 * (a * 2.7).cos(), radius * s];
            let bend = [0.61 * c, tip[1] - 0.59, 0.57 * s];
            stroke(
                o,
                R::Wood,
                if j % 3 == 0 { knee } else { fork },
                bend,
                0.188,
                0.163,
                0.9,
            );
            stroke(o, R::Wood, bend, tip, 0.108, 0.114, 1.12);
            let edge = [tip[0] + 0.62 * c, tip[1] + 0.12 * s, tip[2] + 0.63 * s];
            stroke(
                o,
                canopy,
                [0.15, tip[1] - 0.07, 0.09],
                tip,
                1.24,
                0.82,
                0.72 + 0.14 * s,
            );
            stroke(
                o,
                canopy,
                [tip[0] - 0.16 * c, tip[1] + 0.12, tip[2] - 0.16 * s],
                edge,
                1.08,
                0.64,
                1.16 + 0.19 * c,
            );
            for i in 0..if near { 6 } else { 3 } {
                let b = a + 1.88 * i as f32;
                let (u, v) = b.sin_cos();
                let start = [edge[0] + u * 0.4, edge[1] + 0.19 * v, edge[2] + v * 0.41];
                let end = [
                    start[0] + u * 0.258,
                    start[1] + 0.155 * b.cos(),
                    start[2] + v * 0.238,
                ];
                let color = if i == 1 && j % 2 == 0 {
                    R::Wall
                } else {
                    canopy
                };
                stroke(
                    o,
                    color,
                    start,
                    end,
                    0.34 + 0.13 * u,
                    0.225 + 0.12 * v,
                    1.23 + 0.43 * v,
                );
                if near && i % 2 == 0 {
                    stroke(o, R::Wood, tip, start, 0.045, 0.046, 0.82);
                    stroke(
                        o,
                        canopy,
                        end,
                        [end[0] + 0.156 * u, end[1] - 0.074, end[2] + 0.13 * v],
                        0.115,
                        0.083,
                        1.41,
                    );
                }
            }
        }
    }

    fn landmark(o: &mut Parts, size: f32) {
        // Keep the taller distant landmarks readable without duplicating
        // the square's complete fountain in every district.
        if (size - 1.05).abs() > 0.001 {
            for (w, y, h, role) in [
                (1.74, 0.23, 0.52, R::Rock),
                (1.32, 1.56, 2.2, R::Wall),
                (1.51, 2.69, 0.21, R::Cloth),
                (1.15, 2.95, 0.4, R::Rock),
            ] {
                place(o, MeshId::CYLINDER, role, [0., y, 0.], [w, h, w], 1.);
            }
            place(
                o,
                MeshId::CONE,
                R::Roof,
                [0., 3.81, 0.],
                [1.84, 1.6, 1.84],
                1.,
            );
            for i in 0..7 {
                let (s, c) = (std::f32::consts::TAU * i as f32 / 7.).sin_cos();
                dab(
                    o,
                    R::Ink,
                    [s * 0.635, 2.05, c * 0.635],
                    [0.229, 0.57, 0.222],
                    1.,
                );
            }
            return;
        }
        for (w, y, h, role, tint) in [
            (2.63, 0.068, 0.164, R::Rock, 0.82),
            (2.42, 0.254, 0.244, R::Wall, 0.76),
            (2.23, 0.386, 0.053, R::Water, 1.06),
            (0.64, 0.456, 0.13, R::Rock, 0.91),
            (0.32, 0.653, 0.32, R::Wall, 0.97),
            (0.89, 0.893, 0.103, R::Wall, 0.94),
            (0.80, 0.954, 0.057, R::Water, 1.22),
            (0.17, 1.11, 0.29, R::Rock, 1.27),
            (0.437, 1.272, 0.097, R::Wall, 1.06),
        ] {
            place(o, MeshId::CYLINDER, role, [0., y, 0.], [w, h, w], tint);
        }
        dab(o, R::Rock, [0., 0.791, 0.], [0.75, 0.24, 0.75], 1.27);
        for j in 0..18 {
            let t = j as f32 * std::f32::consts::TAU / 18.;
            let (s, c) = t.sin_cos();
            place(
                o,
                MeshId::BEVEL_CUBE,
                R::Wall,
                [s * 1.202, 0.396, c * 1.202],
                [0.42, 0.178, 0.266],
                0.89 + 0.19 * (t * 7.).sin(),
            );
            if let Some(m) = o.last_mut() {
                m.rotation = quat_axis_angle([0., 1., 0.], t);
            }
        }
        for j in 0..8 {
            let (s, c) = (j as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let jet = |v: f32| [v * c, 1.325 + v * 1.68 - 3.0 * v * v, v * s];
            for i in 0..9 {
                let f = i as f32 * 0.102;
                stroke(o, R::Water, jet(f), jet(f + 0.102), 0.047, 0.043, 1.72);
                if (i + j) % 3 == 0 {
                    let [x, y, z] = jet(f + 0.04);
                    dab(
                        o,
                        R::Mist,
                        [x + 0.024 * c, y + 0.017, z + 0.024 * s],
                        [0.044, 0.071, 0.047],
                        0.96,
                    );
                }
            }
            dab(
                o,
                R::Mist,
                [0.90 * c, 0.437, 0.90 * s],
                [0.165, 0.071, 0.148],
                0.81,
            );
        }
        stroke(
            o,
            R::Water,
            [0., 1.24, 0.],
            [0., 1.67, 0.],
            0.117,
            0.103,
            1.66,
        );
        dab(o, R::Mist, [0., 1.704, 0.], [0.092, 0.132, 0.09], 1.);
    }

    fn car(o: &mut Parts, _size: f32) {
        // Rounded coachwork wraps around the kit's wheels at +/-0.66.
        block(o, R::Roof, [0., 0.516, 0.], [1.405, 0.456, 2.127]);
        orb(o, R::Roof, [0., 0.592, 0.], [1.605, 0.509, 2.655]);
        orb(o, R::Glass, [0., 0.826, -0.048], [1.348, 0.867, 1.817]);
        orb(o, R::Roof, [0., 1.183, -0.061], [1.208, 0.266, 1.271]);
        // Paint the stripe following the crown, bonnet and boot curves.
        for (center, ry, rz, first, last) in [
            ([0., 0.592, 0.], 0.255, 1.329, -2.16, -0.712),
            ([0., 0.592, 0.], 0.255, 1.329, 0.708, 2.12),
            ([0., 1.183, -0.061], 0.133, 0.636, -1.37, 1.37),
        ] {
            let at = |i: f32| {
                let (s, c) = (first + (last - first) * i / 14.).sin_cos();
                [
                    0.,
                    center[1] + (ry + 0.006) * c,
                    center[2] + (rz + 0.007) * s,
                ]
            };
            for i in 0..14 {
                beam(o, R::Mist, at(i as f32), at(i as f32 + 1.013), 0.237, 0.018);
            }
        }
        for side in [-1., 1.] {
            for z in [-0.661, 0.67] {
                orb(o, R::Roof, [0.672 * side, 0.609, z], [0.477, 0.383, 0.934]);
                stroke(
                    o,
                    R::Cloth,
                    [0.756 * side, 0.775, z - 0.207],
                    [0.77 * side, 0.778, z + 0.153],
                    0.042,
                    0.026,
                    1.61,
                );
                // Nickel hub and rim glints, outside the shared tire.
                for (x, r, role) in [
                    (0.911, 0.266, R::Mist),
                    (0.928, 0.198, R::Rock),
                    (0.944, 0.107, R::Mist),
                ] {
                    place(
                        o,
                        MeshId::CYLINDER,
                        role,
                        [x * side, 0.325, z],
                        [r, 0.019, r],
                        0.82,
                    );
                    if let Some(m) = o.last_mut() {
                        m.rotation = quat_axis_angle([0., 0., 1.], std::f32::consts::FRAC_PI_2);
                    }
                }
            }
            stroke(
                o,
                R::Wall,
                [0.593 * side, 0.79, -0.448],
                [0.469 * side, 1.189, -0.315],
                0.087,
                0.086,
                0.88,
            );
            stroke(
                o,
                R::Roof,
                [0.61 * side, 0.789, 0.374],
                [0.447 * side, 1.178, 0.298],
                0.088,
                0.083,
                1.11,
            );
            stroke(
                o,
                R::Roof,
                [0.744 * side, 0.75, 0.389],
                [0.867 * side, 0.862, 0.412],
                0.064,
                0.056,
                0.84,
            );
            dab(
                o,
                R::Roof,
                [0.869 * side, 0.876, 0.401],
                [0.219, 0.139, 0.162],
                1.29,
            );
            dab(
                o,
                R::Glass,
                [0.869 * side, 0.879, 0.355],
                [0.179, 0.101, 0.102],
                1.33,
            );
            for (r, z, role, tint) in [
                (0.259, -1.016, R::Wall, 1.04),
                (0.206, -1.052, R::Roof, 1.12),
                (0.139, -1.092, R::Roof, 2.3),
                (0.066, -1.131, R::Mist, 0.94),
            ] {
                dab(o, role, [0.606 * side, 0.58, z], [r, r, 0.114], tint);
            }
            orb(
                o,
                R::Wall,
                [0.599 * side, 0.588, 1.008],
                [0.262, 0.265, 0.148],
            );
            orb(
                o,
                R::Glow,
                [0.599 * side, 0.588, 1.049],
                [0.205, 0.196, 0.126],
            );
            stroke(
                o,
                R::Rock,
                [0.17 * side, 0.278, -0.98],
                [0.17 * side, 0.278, -1.253],
                0.149,
                0.148,
                1.18,
            );
            dab(
                o,
                R::Ink,
                [0.17 * side, 0.278, -1.297],
                [0.107, 0.111, 0.061],
                0.54,
            );
            stroke(
                o,
                R::Wall,
                [0., 0.421, -1.132],
                [side * 0.758, 0.423, -1.034],
                0.147,
                0.106,
                0.98,
            );
            stroke(
                o,
                R::Rock,
                [0., 0.381, -1.134],
                [side * 0.77, 0.384, -1.034],
                0.148,
                0.069,
                0.94,
            );
        }
        block(o, R::Ink, [0., 0.50, -1.284], [0.371, 0.141, 0.047]);
        block(o, R::Wall, [0., 0.50, -1.308], [0.321, 0.097, 0.023]);
        dab(o, R::Trim, [0., 0.676, -1.285], [0.092, 0.073, 0.049], 1.13);
        dab(o, R::Ink, [0., 0.549, 1.302], [0.512, 0.207, 0.079], 1.04);
        for j in -2..=2 {
            block(
                o,
                R::Rock,
                [j as f32 * 0.079, 0.55, 1.337],
                [0.03, 0.147, 0.029],
            );
        }
    }

    fn details(o: &mut Parts, district: District, world: &evani_world_engram::Definition) {
        if !matches!(district, District::Crossing) {
            return;
        }
        let x = world.river.warp(-11.12, 15.2);
        // A shelf on the upstream bank, above the left take-off ledge.
        for j in 0..7 {
            let u = j as f32;
            let h = 3.19 + 0.23 * (u * 1.52).sin();
            let at = x - 1.48 + u * 0.483;
            let z = 14.85 + 0.146 * (u * 3.71).sin();
            stroke(
                o,
                R::Rock,
                [at - 0.25, -0.48, z - 0.34],
                [at, h - 0.23, z],
                1.28,
                1.65,
                0.81 + 0.31 * (u * 4.12).cos(),
            );
            dab(o, R::Ground, [at, h - 0.13, z], [1.37, 0.55, 1.57], 0.91);
            for i in 0..4 {
                let a = u * 2.7 + i as f32 * 1.78;
                dab(
                    o,
                    if i == 0 { R::Accent } else { R::Leaf },
                    [at + 0.27 * a.cos(), h + 0.133, z + 0.44 * a.sin()],
                    [0.55, 0.349, 0.45],
                    1.15 + 0.4 * a.sin(),
                );
            }
        }
        for i in 0..14 {
            let u = i as f32;
            let q = x - 0.92 + u * 0.141;
            let z = 15.77 + 0.088 * (u * 1.74).sin();
            let lip = [q, 3.414 + 0.064 * (u * 3.7).cos(), z];
            stroke(o, R::Water, [q, 3.405, 14.61], lip, 0.221, 0.143, 1.21);
            let foot = [q + 0.057 * (u * 3.35).sin(), -0.631, z + 0.54];
            beam(o, R::Water, lip, foot, 0.166, 0.131);
            stroke(
                o,
                R::Mist,
                [q, lip[1], z + 0.058],
                [
                    q,
                    1.52 + 1.42 * (u * 3.4).sin(),
                    z + 0.377 - 0.19 * (u * 3.4).sin(),
                ],
                0.032 + 0.032 * (u * 1.52).cos().abs(),
                0.046,
                0.93,
            );
            dab(o, R::Mist, foot, [0.556, 0.289, 0.634], 0.93);
        }
    }
}
