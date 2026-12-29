//! What a kit's figure code becomes in the end, checked without a browser
//! (feature `kit-figures-check`, for a kit's dev-dependencies).

use super::{KitFigures, depth_source, lit_source};

/// Parse and validate the two modules a kit's figure code ends up in: the
/// picture's and the depth passes'. Call it in a kit test, with evani-render's
/// `kit-figures-check` feature in the kit's dev-dependencies.
pub fn check(k: &KitFigures) -> Result<(), String> {
    let (shared, paints, _) = k.code();
    validate("picture", &lit_source(&forward()?, shared, paints, k.paints()))?;
    validate("depth", &depth_source(shared))
}

/// Parse and validate a module with naga.
pub fn validate(name: &str, src: &str) -> Result<(), String> {
    let module = naga::front::wgsl::parse_str(src).map_err(|e| format!("{name}: {}", e.emit_to_string(src)))?;
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&module)
        .map_err(|e| format!("{name}: {}", e.emit_to_string(src)))?;
    Ok(())
}

/// The forward module of this build with the kit's code in it, as
/// `gpu/pipelines.rs` has it.
pub fn forward() -> Result<String, String> {
    use crate::splice::{Bodies, splice};
    let mut slots = evani_core::slots::ShaderSlots::with_builtins();
    #[cfg(feature = "look-surface")]
    for s in [crate::model::surface::SPECULAR, crate::model::surface::SURFACE_PARAMS] {
        slots.declare(s);
    }
    #[cfg(feature = "pcss")]
    slots.declare(crate::shadow_ext::PCSS_PARAMS);
    #[cfg(feature = "relief")]
    slots.declare(evani_core::slots::MICRO_DETAIL);
    let _ = &mut slots;
    let mut src = splice(crate::shaders::FORWARD.source, &slots, Bodies::Current).map_err(|e| format!("{e:?}"))?.source;
    #[cfg(feature = "point-lights")]
    {
        let (hook, hooked) = ("frame.ambient.rgb + frame.light_color.rgb * diffuse", "frame.ambient.rgb + point_lights(in.world, n, in.pos) + frame.light_color.rgb * diffuse");
        #[cfg(feature = "lamps")]
        crate::lamp::wgsl::splice(&mut src, hook, hooked);
        #[cfg(not(feature = "lamps"))]
        {
            src = src.replace(hook, hooked);
            src.push_str("\nfn point_lights(p: vec3<f32>, n: vec3<f32>, frag: vec4<f32>) -> vec3<f32> {\n    return n;\n}\n");
        }
    }
    src = crate::kit_material::patch_forward(&src, "").ok_or("the forward module lacks the hooks of `kit-material`")?;
    // The ambient light's own code comes from the renderer's web side.
    #[cfg(feature = "ambient")]
    src.push_str("\nfn amb_diffuse(n: vec3<f32>, frag: vec4<f32>) -> vec3<f32> {\n    return frame.ambient.rgb;\n}\n");
    #[cfg(feature = "ambient")]
    if !src.contains("fn amb_occlusion(") {
        src.push_str("\nfn amb_occlusion(frag: vec4<f32>) -> f32 {\n    return 1.0;\n}\n");
    }
    Ok(src)
}
