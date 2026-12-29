// Irradiance from 8 neighbouring baked probes. Corners are indexed x+2*y+4*z.
// Radiance is linear RGB. Alpha is visibility measured from the shaded point.
fn localIrradiance(probes: array<vec4f,8>, cellUV: vec3f, ambient: vec3f) -> vec3f {
    let uv = saturate(cellUV);
    var total = 0.0;
    var rgb = vec3f(0);
    for (var i=0u;i<8u;i++) {
        let corner = (vec3u(i) & vec3u(1,2,4)) != vec3u(0);
        let factor = select(vec3f(1.0)-uv,uv,corner);
        let w = factor.x*factor.y*factor.z*saturate(probes[i].w);
        rgb += probes[i].rgb*w;
        total += w;
    }
    return mix(ambient,rgb/max(total,0.0001),smoothstep(0.0,0.12,total));
}
