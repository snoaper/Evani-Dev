// UV range 0..1. Use independent coarse and fine noise from a tileable map.
// Output is premultiplied linear colour for a drying pigment decal.
fn stainStamp(uv: vec2f, wet: vec3f, dry: vec3f, age: f32, broad: f32, fine: f32, pixel: f32) -> vec4f {
    let p = uv*2.0-1.0;
    let r = length(p);
    let gap = 0.71 + 0.27*(broad-0.5) + 0.1*(fine-0.5) - r;
    let w = max(pixel*2.0,0.001);
    let cover = smoothstep(-w,w,gap) * (1.0-smoothstep(0.92,1.0,r));
    let humidity = 1.0-smoothstep(0.0,0.98,age+0.28*r);
    let edge = 1.0-smoothstep(0.0,0.09,abs(gap));
    let alpha = cover*(0.65+0.28*edge);
    return vec4f(mix(dry,wet,humidity)*(1.0-edge*0.28)*alpha,alpha);
}
