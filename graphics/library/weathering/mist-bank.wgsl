// Integrate a drifting density layer through a ray segment. Supply a repeatable
// linear noise texture. XYZ is premultiplied in-scattering, W is transmittance.
fn mistBank(noiseMap: texture_2d<f32>, noiseSampler: sampler, origin: vec3f, end: vec3f, altitude: f32, radius: f32, windShift: vec2f, extinction: f32, colour: vec3f) -> vec4f {
    let delta = end-origin;
    let stride = length(delta)/8.0;
    let invWidth = 1.0/max(radius,0.01);
    var integral = 0.0;
    for(var i=0;i<8;i++) {
        let p = origin + delta*((f32(i)+0.5)/8.0);
        let h = (p.y-altitude)*invWidth;
        let uv = (p.xz-windShift)*0.019;
        let broad = textureSampleLevel(noiseMap,noiseSampler,uv,0.0).r;
        let fine = textureSampleLevel(noiseMap,noiseSampler,uv*3.6,0.0).g;
        integral += exp(-h*h) * smoothstep(0.12,0.87,broad*0.76+fine*0.24);
    }
    let tr = exp(-integral*stride*max(0.0,extinction));
    return vec4f(colour*(1.0-tr),tr);
}
