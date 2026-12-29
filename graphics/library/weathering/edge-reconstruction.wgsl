// Five linear-light samples from a cross. Reconstruct along the lower
// contrast axis. Local extrema suppress ringing on luminous highlights.
fn edgeReconstruction(mid: vec3f, left: vec3f, right: vec3f, up: vec3f, down: vec3f, strength: f32) -> vec3f {
    let weights = vec3f(0.2126,0.7152,0.0722);
    let x = dot(abs(left-right),weights);
    let y = dot(abs(up-down),weights);
    let blend = (x+0.0001)/(x+y+0.0002);
    let smoothColour = mix(left+right,up+down,blend)*0.5;
    let lo = min(mid,min(min(left,right),min(up,down)));
    let hi = max(mid,max(max(left,right),max(up,down)));
    let protect = 1.0/(1.0+dot(hi-lo,weights));
    return clamp(mid+(mid-smoothColour)*saturate(strength)*protect,lo,hi);
}
