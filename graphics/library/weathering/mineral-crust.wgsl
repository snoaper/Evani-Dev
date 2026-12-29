// Cubic salt deposits. Feed a metre-space tangent plane and strand-free light.
// RGB surface tint with A coverage. Fade away in locations washed by water.
fn mineralCrust(p: vec2f, seed: f32, amount: f32, wash: f32, light: vec3f, pixel: f32) -> vec4f {
    let grid = p*76.0;
    let id = floor(grid);
    let q = fract(grid)-0.5;
    let h = fract(sin(dot(id,vec2f(39.1,27.6))+seed)*6341.17);
    let a = h*1.5707963;
    let block = abs(vec2f(dot(q,vec2f(cos(a),-sin(a))),dot(q,vec2f(sin(a),cos(a)))));
    let edge = max(block.x,block.y);
    let bevel = max(pixel*76.0,0.016);
    let visible = 1.0-smoothstep(0.32-bevel,0.32+bevel,edge);
    let facet = normalize(vec3f(0.54*cos(4.0*a),0.54*sin(4.0*a),1.0));
    let glint = pow(saturate(dot(light,facet)),43.0);
    let cover = mix(visible,0.41,smoothstep(0.005,0.016,pixel))*saturate(amount)*(1.0-saturate(wash));
    return vec4f(vec3f(0.74,0.79,0.81)*(0.82+0.18*h)+vec3f(glint*0.32),cover);
}
