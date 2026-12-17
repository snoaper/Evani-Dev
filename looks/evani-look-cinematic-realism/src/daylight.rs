//! Directional daylight, aerial perspective and a calibrated filmic toe.
use crate::atelier::Mat;
use evani_core::{
    App,
    params::ParamRegistry,
    plugin::{LookContext, MaterialDesc, PluginError},
};
use serde_json::json;

pub const SUN: [f32; 3] = [-0.420, 0.354, -0.836];
#[derive(Clone, Copy, Debug)]
pub struct Daylight {
    pub exposure: f32,
    pub haze: f32,
    pub sun: f32,
    pub warmth: f32,
}
impl Default for Daylight {
    fn default() -> Self {
        Self {
            exposure: 1.,
            haze: 1.,
            sun: 1.,
            warmth: 1.,
        }
    }
}

pub fn register(look: &mut LookContext) -> Result<(), PluginError> {
    // Material slots carry physics. Authored base colours belong to instances.
    for role in Mat::ALL {
        let mut m = MaterialDesc::new(Mat::NAMES[role as usize], [1.; 4]);
        m.roughness = match role {
            Mat::Glass => 0.13,
            Mat::Water => 0.20,
            Mat::Metal => 0.27,
            Mat::Paint => 0.24,
            Mat::Skin => 0.66,
            _ => 0.91,
        };
        m.metallic = if role == Mat::Metal { 0.87 } else { 0. };
        m.unlit = matches!(role, Mat::Light | Mat::Sky);
        if role == Mat::Light {
            m.emissive = [0.89, 0.172, 0.031];
        }
        look.material(m);
    }
    look.palette(
        crate::ID,
        &[
            0x504630, 0x64643c, 0x5d4534, 0xbca889, 0x8b5138, 0x89857c, 0x524e4b, 0x211d1a,
            0x52636c, 0xceb997, 0x913428, 0x628191, 0x69625b, 0xb9c6d5, 0xffb358, 0xbe8565,
        ]
        .map(crate::atelier::rgb),
    );
    look.shader_slot(
        "toon_ramp",
        "return max(n_dot_l,0.0)+0.029*smoothstep(-0.3,0.08,n_dot_l);",
    )?;
    look.shader_slot("rim","return base*vec3<f32>(0.062,0.065,0.070)*pow(clamp(1.0-n_dot_v,0.0,1.0),5.0)*smoothstep(0.10,0.50,n_dot_l);")?;
    look.shader_slot("fog","let d=max(distance-13.0,0.0); let low=1.0+0.20*exp(-abs(height)*0.065); let depth=0.00118+0.00155*smoothstep(156.0,418.0,d); let veil=(1.0-exp(-d*depth*low)); return min(0.81,veil)*(1.0-smoothstep(565.0,635.0,distance));")?;
    look.shader_slot(
        "tonemap",
        r#"
       let x=max(color,vec3<f32>(0.0))*vec3<f32>(0.969,0.927,0.862);
       let l=dot(x,vec3<f32>(0.2126,0.7152,0.0722));
       let toe=x*(0.0040+x)/(0.018+x);
       let positive=max(toe-vec3<f32>(0.47),vec3<f32>(0.0));
       let curve=toe-positive+positive/(1.0+positive*1.892);
       let lum=dot(curve,vec3<f32>(0.2126,0.7152,0.0722));
       let grade=mix(vec3<f32>(lum),curve,0.98-0.17*smoothstep(1.0,3.8,l));
       return clamp(grade+vec3<f32>(0.0018,0.0023,0.0031),vec3<f32>(0.0),vec3<f32>(1.0));
    "#,
    )?;
    for (name, value) in [
        ("render.ambient", json!([0.239, 0.245, 0.287])),
        ("render.clear_color", json!([0.56, 0.642, 0.743])),
        ("render.light.direction", json!(SUN)),
        ("render.light.color", json!([1.0, 0.895, 0.78])),
        ("render.light.intensity", json!(2.29)),
        ("render.saturation", json!(0.99)),
        ("render.shadow_tint", json!([0.34, 0.40, 0.48])),
        ("render.shadow_tint_strength", json!(0.18)),
    ] {
        look.post_param(name, value);
    }
    look.post_effect("shadows", true);
    look.post_effect("bloom", true);
    Ok(())
}
/// Configure the enabled effects only. A reduced module build has no shadow,
/// bloom or independent fog-colour parameters to override.
pub fn apply(app: &App, settings: Daylight) -> Result<(), String> {
    let mut reg = app.world.res_mut::<ParamRegistry>();
    let w = settings.warmth.clamp(0.1, 2.0);
    for (name, value) in [
        ("render.exposure", json!(settings.exposure)),
        (
            "render.light.color",
            json!([1.0, 1.0 - 0.105 * w, 1.0 - 0.22 * w]),
        ),
        ("render.light.intensity", json!(settings.sun * 2.29)),
        ("fx.bloom.threshold", json!(2.60)),
        ("fx.shadows.distance", json!(42.0)),
        ("render.ao.strength", json!(0.91)),
        ("render.ao.radius", json!(0.76)),
        ("fx.shadows.auto_bias", json!(true)),
        ("render.fog.own_color", json!(true)),
        (
            "render.fog.color",
            json!([
                0.342 * settings.haze,
                0.427 * settings.haze,
                0.525 * settings.haze
            ]),
        ),
    ] {
        if reg.id(name).is_some() {
            reg.set_json(name, &value).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Retain full-resolution edges and foliage when the engine selects a
/// slower device tier. This changes only the current game's tier table.
/// Keep the browser's quality policy untouched by skipping the helper.
pub fn full_resolution(app: &App) -> Result<(), String> {
    let mut tiers = app.world.res_mut::<evani_core::tiers::Tiers>();
    let fine = tiers
        .get("high")
        .cloned()
        .ok_or("missing High quality preset")?;
    // A cold streaming upload must not classify a desktop as a budget
    // handheld for the whole game. A game explicitly opting into this
    // policy uses High for interactive scenes. The normal adaptive policy
    // remains available to other games and to the player's auto option.
    *tiers = evani_core::tiers::Tiers::single(fine);
    drop(tiers);
    let mut reg = app.world.res_mut::<ParamRegistry>();
    if reg.id("aq.enabled").is_some() {
        reg.set_json("aq.enabled", &json!(false))
            .map_err(|e| e.to_string())?;
    }
    if reg.id("aq.render_scale_floor").is_some() {
        reg.set_json("aq.render_scale_floor", &json!(1.0))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
