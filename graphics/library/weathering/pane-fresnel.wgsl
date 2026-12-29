// Air to glass to air for parallel panes, including repeated internal bounces.
// Tinted absorption coefficients per metre. Normal and view have unit length.
fn paneFresnel(normal: vec3f, view: vec3f, ior: f32, absorption: vec3f, metres: f32, reflected: vec3f, background: vec3f) -> vec3f {
    let n = max(1.001,ior);
    let c = saturate(abs(dot(normal,view)));
    let t = sqrt(max(0.0,1.0-(1.0-c*c)/(n*n)));
    let rs = (c-n*t)/(c+n*t);
    let rp = (n*c-t)/(n*c+t);
    let r = 0.5*(rs*rs+rp*rp);
    let att = exp(-max(vec3f(0),absorption)*max(0.0,metres)/t);
    let tr = (1.0-r)*(1.0-r)*att/max(vec3f(0.00001),vec3f(1.0)-r*r*att*att);
    let mirror = vec3f(r)+tr*r*att;
    return mirror*reflected+tr*background;
}
