const MP_SKY: u32 = $SKY_SLOTu;

fn kit_material(p: vec3<f32>, n: vec3<f32>, material: u32) -> vec4<f32> {
    if (material != MP_SKY || arrayLength(&kit_data) < 7u) {
        return vec4<f32>(1.0);
    }
    return mp_sky_rgba(n);
}
