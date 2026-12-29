// Fit an alternating V-shaped yarn pattern to the number of stitches per UV.
// XY is tangent-space slope, Z thread coverage and W crease occlusion.
fn knitRibs(uv: vec2f, repetitions: vec2f, pixelInStitches: f32, stretch: f32) -> vec4f {
    let p = uv*repetitions;
    let branch = fract(p.x)-0.5;
    let slope = 0.69+0.25*saturate(stretch);
    let phase = 6.2831853*(p.y+abs(branch)*slope);
    let rib = cos(branch*6.2831853);
    let ridge = 0.38*rimKnitWave(phase);
    let gradient = vec2f(ridge*sign(branch)*slope-0.24*sin(branch*6.2831853),ridge);
    let weight = 1.0-smoothstep(0.2,0.65,pixelInStitches);
    let shadow = 0.86+0.08*rib+0.05*cos(phase);
    return vec4f(gradient*weight,mix(0.68,0.68+0.25*rib,weight),mix(0.86,shadow,weight));
}
fn rimKnitWave(angle: f32) -> f32 {
    return sin(angle)*(0.72+0.28*cos(angle));
}
