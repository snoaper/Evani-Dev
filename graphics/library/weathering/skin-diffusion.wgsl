// Unit directions point away from the surface. Thickness is normalised.
// Add to ambient irradiance before specular reflection and tone mapping.
fn skinDiffusion(normal: vec3f, toEye: vec3f, toLight: vec3f, colour: vec3f, light: vec3f, thickness: f32, visibility: f32) -> vec3f {
    let nDotL = clamp(dot(normal,toLight),-1.0,1.0);
    let scattering = vec3f(0.41,0.19,0.12);
    let wrapped = saturate((vec3f(nDotL)+scattering)/(vec3f(1.0)+scattering));
    let rim = pow(saturate(dot(toEye,-toLight)),3.0) * saturate(-nDotL);
    let transmission = exp(-vec3f(2.8,6.3,9.0)*saturate(thickness));
    let through = vec3f(0.8,0.32,0.17) * rim * transmission;
    return (wrapped*colour + through) * light * saturate(visibility) * 0.318309886;
}
