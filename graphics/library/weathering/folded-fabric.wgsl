// Wrinkle slope and ambient occlusion from joint compression. Input in metres.
// The second axis follows the limb. Fade the creases by projected pixel size.
fn foldedFabric(surface: vec2f, compression: f32, radius: f32, footprint: f32) -> vec3f {
    let r = max(radius,0.005);
    let local = surface/r;
    let mask = exp(-local.y*local.y*0.83)*saturate(compression);
    let phase = local.y*19.0 + 1.9*sin(local.x*4.0) + 0.35*sin(local.x*11.0);
    let strength = mask*(1.0-smoothstep(0.04,0.19,footprint/r));
    let ridge = strength*(cos(phase)+0.31*cos(phase*2.0));
    let ao = 1.0-0.24*strength*pow(0.5-0.5*sin(phase),2.0);
    return vec3f(ridge*0.13*cos(local.x*4.0),ridge*0.42,ao);
}
