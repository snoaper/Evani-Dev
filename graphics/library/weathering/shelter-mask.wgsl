// Four overhead samples ordered 00,10,01,11. Heights in metres. Missing roof
// uses a value below ground. Interpolate visibility to preserve sharp eaves.
fn rainExposure(roof: vec4f, local: vec2f, surfaceY: f32, softness: f32) -> f32 {
    let bias = max(softness,0.002);
    let v = smoothstep(vec4f(-bias),vec4f(bias),vec4f(surfaceY+bias)-roof);
    let f = saturate(local);
    return mix(mix(v.x,v.y,f.x),mix(v.z,v.w,f.x),f.y);
}
