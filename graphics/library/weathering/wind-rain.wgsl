// View-plane coordinates in metres. Composite layers at different depths.
// Returns fractional coverage with analytic softening in screen space.
fn windRain(plane: vec2f, wind: vec2f, seconds: f32, seed: f32, aperture: f32, amount: f32) -> f32 {
    let speed = max(length(wind),0.01);
    let axis = select(vec2f(0,-1),wind / speed,length(wind)>0.01);
    let p = vec2f(dot(plane,vec2f(-axis.y,axis.x)),dot(plane,axis)-seconds*speed);
    let cellSize = vec2f(0.062,0.72);
    let cell = floor(p / cellSize);
    let rand = fract(sin(vec3f(dot(cell,vec2f(7.1,13.1)),dot(cell,vec2f(20.7,11.9)),dot(cell,vec2f(29.3,57.3)))+seed)*1892.4);
    let delta = abs((fract(p/cellSize)-0.5-(rand.xy-0.5)*0.63)*cellSize);
    let width = max(0.0009,aperture);
    let streak = 1.0-smoothstep(0.0,width,delta.x);
    let tail = 1.0-smoothstep(0.0,clamp(speed*0.007,0.025,0.13),delta.y);
    return select(0.0,streak * tail * 0.0009/width,rand.z<saturate(amount));
}
