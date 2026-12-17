//! Four *measured* microtexture signals. They are independent of any camera,
//! of the staged art references and of the shape modules.
use crate::atelier::P;
use evani_core::App;
use evani_render::{
    kit_material::KitMaterial,
    kit_textures::{KitTextures, MacroDesc},
};
pub const SOURCE: &str = include_str!("surface.wgsl");
pub const LAYERS: &[u8; 4194304] = include_bytes!("../data/materials.rgba");

/// Dynamic inputs to the spatial paint. Light coordinates are world metres,
/// with a radiance weight in the last element, zero for disabled lights.
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub eye: P,
    pub seconds: f32,
    pub car: P,
    pub yaw: f32,
    pub speed: f32,
    pub steering: f32,
    pub lights: [[f32; 4]; 6],
}
/// Relative coverage, sun halo, foliage transmission and stone weathering.
/// Choose the same settings for the whole world. No camera-specific grades.
#[derive(Clone, Copy, Debug)]
pub struct Weather {
    pub clouds: f32,
    pub glare: f32,
    pub leaf_light: f32,
    pub erosion: f32,
}
impl Default for Weather {
    fn default() -> Self {
        Self {
            clouds: 1.,
            glare: 1.,
            leaf_light: 1.,
            erosion: 1.,
        }
    }
}
impl Weather {
    fn values(self) -> [f32; 4] {
        [self.clouds, self.glare, self.leaf_light, self.erosion]
            .map(|x| if x.is_finite() { x.clamp(0., 2.) } else { 1. })
    }
}
impl Frame {
    pub fn write(&self, target: &mut KitMaterial) {
        self.write_weather(target, Weather::default())
    }
    pub fn write_weather(&self, target: &mut KitMaterial, weather: Weather) {
        let data = target.data_mut();
        data.resize(12, [0.; 4]);
        data[10] = field().uniforms();
        data[11] = [0.; 4];
        data[0] = [self.eye[0], self.eye[1], self.eye[2], self.seconds];
        data[1] = [self.car[0], self.car[1], self.car[2], self.yaw];
        data[2] = [self.speed, self.steering, 0., 0.];
        data[3] = weather.values();
        data[4..10].copy_from_slice(&self.lights);
    }
}

/// Wet paving and shallow still water within an actual courtyard, placed
/// in metres. Call after the frame is written. Zero width disables it.
pub fn wet_court(target: &mut KitMaterial, origin: P, radius: f32) {
    let data = target.data_mut();
    data.resize(12, [0.; 4]);
    data[11] = [origin[0], origin[1], origin[2], radius.max(0.)];
}
pub fn install(app: &mut App) -> Result<(), String> {
    let mut mat = app.world.res_mut::<KitMaterial>();
    mat.set_wgsl(SOURCE);
    Frame::default().write(&mut mat);
    let mut textures = app.world.res_mut::<KitTextures>();
    textures
        .macro_array(MacroDesc {
            size: 1024,
            layers: if cfg!(feature = "sculpt") { 3 } else { 1 },
        })?
        .write(0, LAYERS)
}

/// Signed road distance, bank dampness, habitat and sun-baked grass.
/// The mesh resolution may change without quantising a trail to its cells.
#[cfg(feature = "sculpt")]
pub fn survey(
    app: &App,
    plan: &evani_world_engram::uplands::Country,
    patch: &crate::connections::DistrictGround,
) -> Result<(), String> {
    let data = field().raster(1024, |x, z| {
        let mut v = weights(plan, x, z);
        v[0] = v[0].min(evani_render::kit_textures::field::signed_edge(
            patch.path_edge(x, z),
            2.,
        ));
        v
    })?;
    let mut store = app.world.res_mut::<KitTextures>();
    let masks = store.macro_mut().ok_or("surface maps were not installed")?;
    masks.write(1, &data)
}
fn field() -> evani_render::kit_textures::field::SurfaceField {
    evani_render::kit_textures::field::SurfaceField {
        origin: [-80., -196.],
        extent: [256., 288.],
    }
}
#[cfg(feature = "sculpt")]
fn weights(plan: &evani_world_engram::uplands::Country, x: f32, z: f32) -> [f32; 4] {
    use evani_render::kit_textures::field::signed_edge;
    use evani_world_engram::uplands::{noise, river_bank, smooth};
    let d = -z;
    let mut edge = 3.;
    // Both branches use the same path measurements as the planting
    // exclusion and the terrain profiles, including the seed-dependent fork.
    if (-48. ..36.6).contains(&x) && (-16.1..29.).contains(&d) {
        edge = crate::overlook::tread(x, d) - 0.925;
    }
    if (14. ..177.).contains(&d) {
        let half = if plan.terrace(x, d) { 1.29 } else { 0.83 };
        edge = edge.min(plan.road_distance(x, d) - half);
    }
    let damp = if d > 54. {
        smooth((3. - river_bank(x, d)) / 3.)
    } else {
        0.
    };
    let phase = f32::from((plan.seed & 65535) as u16) * 0.00431;
    let u = x + 0.21 * d + noise(x * 0.04, d * 0.045) * 2.1;
    let v = d - 0.18 * x + 1.8 * (x * 0.11).sin();
    let meadow =
        0.56 + 0.34 * noise(u * 0.074 + phase, v * 0.061) + 0.23 * noise(u * 0.25, v * 0.27);
    let stubble = 0.49 + 0.41 * noise(x * 0.045, d * 0.046 + phase) - 0.16 * damp;
    [signed_edge(edge, 2.), damp, meadow, stubble]
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_render::{kit_material, kit_surface, shaders};
    #[test]
    fn bounded_weather_and_identity_defaults() {
        assert_eq!(Weather::default().values(), [1.; 4]);
        let weather = Weather {
            clouds: 0.,
            glare: 0.72,
            leaf_light: f32::NAN,
            erosion: 2.9,
        };
        assert_eq!(weather.values(), [0., 0.72, 1., 2.]);
    }

    fn validate(text: &str) {
        let wgsl = naga::front::wgsl::parse_str(text)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(text)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&wgsl)
        .unwrap_or_else(|e| panic!("{e:?}"));
    }
    #[test]
    fn both_forward_and_shadow_stages_bind_the_material_correctly() {
        let mut slots = evani_core::slots::ShaderSlots::with_builtins();
        slots.declare(evani_core::slots::SlotSignature {
            name: "pcss_params",
            params: &[("i", "u32")],
            ret: "vec4<f32>",
            description: "Soft shadow controls",
            default_body: "return vec4<f32>(0.02,6.0,1.0,12.0);",
        });
        let mut shader = String::new();
        for line in shaders::FORWARD.source.lines() {
            if let Some(key) = line.trim().strip_prefix("//@slot ") {
                let id = slots.id(key.trim()).unwrap();
                shader.push_str(&slots.wgsl_function(id).unwrap());
            } else {
                shader.push_str(line);
            }
            shader.push('\n');
        }
        let mut main = kit_material::patch_forward(&shader, SOURCE).unwrap();
        assert!(kit_surface::patch(&mut main, SOURCE));
        assert!(main.contains("kit_atmosphere(in.world"));
        assert!(main.len() < evani_render::kit_textures::MAX_SHADER_BYTES);
        validate(&main);
        validate(&kit_material::shadows_source(SOURCE));
    }
}
