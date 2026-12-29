// Ground shadow for a capsule or object footprint. Units are metres.
// Multiply indirect diffuse light by the returned visibility.
fn contactEllipse(point: vec2f, start: vec2f, end: vec2f, width: f32, clearance: f32, darkness: f32) -> f32 {
    let segment = end-start;
    let t = saturate(dot(point-start,segment)/max(dot(segment,segment),0.000001));
    let d = point - mix(start,end,t);
    let gap = max(0.0,clearance);
    let r = max(width,0.002);
    let radius = r+gap*0.52;
    let falloff = exp(-1.8*dot(d,d)/(radius*radius));
    let fade = r*r/(radius*radius);
    return 1.0-saturate(darkness)*falloff*fade;
}
