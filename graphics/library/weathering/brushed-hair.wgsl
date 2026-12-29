// Two directional highlights with independent cuticle offsets and tint.
// Tangent points from root to tip. Normal points out of the hair card.
fn brushedHair(tangent: vec3f, normal: vec3f, view: vec3f, light: vec3f, pigment: vec3f, strandNoise: f32, roughness: f32) -> vec3f {
    let h = (light+view)/max(0.0001,length(light+view));
    let a = normalize(tangent + normal*(0.066+0.03*(strandNoise-0.5)));
    let b = normalize(tangent - normal*0.16);
    let width = 0.025+0.3*saturate(roughness);
    let u = dot(a,h)/width;
    let v = dot(b,h)/(width*1.9);
    let front = smoothstep(-0.18,0.32,dot(normal,light));
    return (vec3f(0.055)*exp(-u*u) + pigment*0.12*exp(-v*v))*front/width;
}
