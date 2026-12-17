use evani_core::plugin::{LookContext, PluginError};

/// Four soft-edged steps and a continuous shoulder let a shallow slope read
/// as a rounded form even when its normals stay within one lighting band.
pub(crate) const RAMP: &str = r#"
    let d = clamp(n_dot_l, -1.0, 1.0);
    let shade = smoothstep(-0.15, 0.06, d);
    let fill = smoothstep(0.19, 0.32, d);
    let key = smoothstep(0.55, 0.67, d);
    return 0.085 + shade * 0.12 + fill * 0.19 + key * 0.23 + max(0.0, d) * 0.44;
"#;

pub(crate) const RIM: &str = r#"
    let rim = pow(1.0 - clamp(n_dot_v, 0.0, 1.0), 4.0);
    let sun = smoothstep(0.1, 0.64, n_dot_l);
    let strength = (1.0 - smoothstep(12.0, 50.0, distance)) * rim * sun;
    return (base * 0.58 + vec3<f32>(0.16, 0.14, 0.07)) * strength;
"#;

pub(crate) fn install(look: &mut LookContext) -> Result<(), PluginError> {
    look.shader_slot(
        "fog",
        r#"
    let d = 1.0 - exp(-max(distance - 20.0, 0.0) * 0.0058);
    let h = clamp(1.0 - max(height, 0.0) * 0.018, 0.44, 1.0);
    return min(d * h, 0.43) * (1.0 - smoothstep(235.0, 310.0, distance));
"#,
    )?;
    look.post_param("render.clear_color", serde_json::json!([0.016, 0.31, 0.88]));
    look.post_param("render.ambient", serde_json::json!([0.149, 0.21, 0.286]));
    look.post_param(
        "render.light.direction",
        serde_json::json!([-0.73, 0.71, -0.10]),
    );
    look.post_param("render.light.color", serde_json::json!([1.0, 0.96, 0.82]));
    look.post_param("render.light.intensity", serde_json::json!(1.54));
    look.post_param("render.saturation", serde_json::json!(1.09));
    look.post_param("render.shadow_tint", serde_json::json!([0.19, 0.28, 0.43]));
    look.post_param("render.shadow_tint_strength", serde_json::json!(0.38));
    look.post_param("fx.bloom.threshold", serde_json::json!(2.12));
    Ok(())
}
