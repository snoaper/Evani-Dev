// Darken damp pores before standing water gathers. R,G,B linear and A roughness.
fn porousPaving(base: vec3f, roughness: f32, height: f32, level: f32, upward: f32, exposure: f32, facing: f32, reflected: vec3f) -> vec4f {
    let rain = saturate(level) * saturate(exposure);
    let dampness = 1.0 - exp(-3.7 * rain);
    let wet = base * mix(1.0,0.59,dampness);
    let pool = smoothstep(0.76,0.98,upward) * smoothstep(0.0,0.07,rain - saturate(height));
    let sheen = 0.0204 + 0.9796 * pow(1.0-saturate(facing),5.0);
    return vec4f(mix(wet, reflected, pool * sheen), mix(max(0.08,roughness*(1.0-0.28*dampness)),0.046,pool));
}
