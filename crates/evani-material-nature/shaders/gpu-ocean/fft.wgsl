const TAU = 6.28318530718;
const G = 9.81;

struct Ocean {
    time: f32, dt: f32, wind: f32, chop: f32,
    swell: f32, period: f32, foam: f32, reset: f32,
    heading: vec2f, swellDir: vec2f,
    seed: u32, pad0: u32, pad1: u32, pad2: u32,
}

@group(0) @binding(0) var<uniform> sea: Ocean;
// Full precision for the intermediate Fourier coefficients. Writing into
// separate array layers lets all three transforms run in one dispatch.
@group(0) @binding(1) var<storage, read_write> scratch: array<vec4f>;
@group(0) @binding(2) var displaceOut: texture_storage_2d_array<rgba16float, write>;
@group(0) @binding(3) var displaceIn: texture_2d_array<f32>;
@group(0) @binding(4) var history: texture_2d_array<f32>;
@group(0) @binding(5) var surfaceOut: texture_storage_2d_array<rgba16float, write>;
@group(0) @binding(6) var mipIn: texture_2d_array<f32>;
@group(0) @binding(7) var mipOut: texture_storage_2d_array<rgba16float, write>;

fn metres(layer: u32) -> f32 {
    return select(select(16., 96., layer == 1u), 512., layer == 0u);
}

fn square(x: f32) -> f32 { return x*x; }
fn fourth(x: f32) -> f32 { return square(square(x)); }

// PCG RXS-M-XS followed by Box-Muller. Seeds belong to modes, so wind
// changes redistribute energy without restarting the waves.
fn randomUnit(key: u32) -> f32 {
    let s = key * 747796405u + 2891336453u;
    let v = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (f32(((v >> 22u) ^ v) >> 9u) + .5) / 8388608.;
}

fn unitComplex(angle: f32) -> vec2f { return vec2f(cos(angle), sin(angle)); }

fn gaussian(key: u32) -> vec2f {
    let phase = TAU * randomUnit(key ^ 0x7d3174afu);
    return unitComplex(phase) * sqrt(-2. * log(randomUnit(key)));
}

fn product(a: vec2f, b: vec2f) -> vec2f {
    return a.x*b + a.y*vec2f(-b.y, b.x);
}

// Pair the power traveling along k and -k. Broaden the normalized
// directional lobes for waves above the spectral peak.
fn lobes(cosine: f32) -> vec2f {
    return clamp(vec2f(.5) + vec2f(.5,-.5)*cosine, vec2f(0.), vec2f(1.));
}

fn spread(cosine: f32, width: f32) -> vec2f {
    let c = lobes(cosine);
    let c2 = c*c;
    let c4 = c2*c2;
    return mix(.81044121*c4*c4, .42441318*c2, width);
}

fn spectrum(p: vec2u, layer: u32) -> vec4f {
    let mode = vec2f(vec2i((p + vec2u(128)) & vec2u(255)) - vec2i(128));
    let radius = length(mode);
    let size = metres(layer);
    // Complementary windows split energy between adjacent frequency bands.
    let previousSize = select(96., 512., layer == 1u);
    let lo = select(smoothstep(55., 95., radius*previousSize/size), 1., layer == 0u);
    let band = lo * (1. - smoothstep(55., 95., radius));
    if (radius == 0. || band <= 0.) { return vec4f(0.); }
    let dir = mode / radius;
    let k = radius * TAU / size;
    let omega = sqrt(G * k);
    let wind = clamp(sea.wind, 0., 36.);
    let period = max(1.65, .86 * wind * inverseSqrt(1. + square(wind / 16.)));
    let peak = TAU / period;
    let hs = .0215 * wind * wind / (1. + square(wind / 24.));

    // JONSWAP normalized for Hs²/16, with a wind-supported equilibrium tail
    // and younger local seas crossing the long wind sea at about 27 degrees.
    let r4 = fourth(peak / omega);
    let sigma = select(.09, .07, omega < peak);
    let shape = exp(-.5 * square((omega - peak) / (sigma * peak)));
    let gammaLog = log(3.3);
    let windPeak = 5. * square(hs*.25) * (1. - .287*gammaLog) * r4 / omega
        * exp(-1.25*r4 + gammaLog*shape) * smoothstep(0., 5., wind);
    let equilibrium = .0081*G*G / (omega * fourth(omega)) * smoothstep(1.2, 12., wind);
    let energy = mix(windPeak, max(windPeak, equilibrium), smoothstep(1.7, 4., omega/peak));
    let crossed = .889*sea.heading + .4578*vec2f(sea.heading.y, -sea.heading.x);
    let youngRatio = fourth(TAU / (3.25*omega));
    let youngHeight = .57 * smoothstep(4., 18., wind);
    let young = 5. * square(.25*youngHeight)*youngRatio*exp(-1.25*youngRatio) / omega;
    let distribution = energy*spread(dot(dir, sea.heading), smoothstep(1., 2.42857, omega/peak))
        + young*spread(dot(dir, crossed), .19);

    // dOmega/dk divided by k, dk² and one quarter for the two components
    // of a complex Gaussian and its negative-frequency partner.
    let measure = .125 * band * omega / square(radius);
    let opposite = (vec2u(256) - p) & vec2u(255);
    let salt = u32(size) << 16u;
    let a = (salt | p.x | (p.y << 8u)) ^ sea.seed;
    let b = (salt | opposite.x | (opposite.y << 8u)) ^ sea.seed;
    let amp = sqrt(distribution * measure);
    var forward = amp.x * gaussian(a);
    var backward = amp.y * gaussian(b);
    if (layer == 0u) {
        let swellPeak = TAU / clamp(sea.period, 5., 14.);
        let width = .13*swellPeak;
        let swellPower = square(sea.swell*.25)*.39894228 / width
            * exp(-.5*square((omega - swellPeak)/width));
        let c = lobes(dot(dir, sea.swellDir));
        let c4 = c*c*c*c;
        let swellAmp = sqrt(1.13722771*swellPower*measure)*c4*c4;
        forward += swellAmp.x*gaussian(a ^ 0x8c15d8e9u);
        backward += swellAmp.y*gaussian(b ^ 0x8c15d8e9u);
    }

    let phase = unitComplex(-omega * sea.time);
    forward = product(forward, phase);
    backward = product(backward, phase)*vec2f(1., -1.);
    let h = forward + backward;
    let q = mix(1.74, 1.12, smoothstep(.72, 3.8, k))*clamp(sea.chop, 0., 1.45)*dir;
    // Pack H + i*Dx and Dy + i*dH/dt, giving four real spatial fields
    // with just two complex inverse transforms per axis.
    return vec4f(h*(1.-q.x), q.y*vec2f(-h.y,h.x) + omega*(forward-backward));
}

var<workgroup> line: array<vec4f,256>;

// Each lane owns one disjoint butterfly. The input coefficients include dk,
// so the inverse Fourier sum has no additional 1/N normalization.
fn transform(lane: u32) {
    workgroupBarrier();
    for (var span = 1u; span < 256u; span <<= 1u) {
        let j = lane & (span - 1u);
        let i0 = 2u*lane - j;
        let i1 = i0 + span;
        let even = line[i0];
        let odd = line[i1];
        let w = unitComplex(.5*TAU*f32(j)/f32(span));
        let rotated = vec4f(product(odd.xy,w), product(odd.zw,w));
        line[i0] = even + rotated;
        line[i1] = even - rotated;
        workgroupBarrier();
    }
}

@compute @workgroup_size(128)
fn rows(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
    let dst = reverseBits(lane) >> 24u;
    line[dst] = spectrum(vec2u(lane, group.x), group.y);
    line[dst+1u] = spectrum(vec2u(lane+128u, group.x), group.y);
    transform(lane);
    // Transpose for contiguous reads in the next dispatch.
    let base = group.y*65536u + group.x + lane*256u;
    scratch[base] = line[lane];
    scratch[base+32768u] = line[lane+128u];
}

@compute @workgroup_size(128)
fn columns(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) lane: u32) {
    let dst = reverseBits(lane) >> 24u;
    let base = group.y*65536u + group.x*256u + lane;
    line[dst] = scratch[base];
    line[dst+1u] = scratch[base+128u];
    transform(lane);
    textureStore(displaceOut, vec2u(group.x,lane), group.y, line[lane].yzxw);
    textureStore(displaceOut, vec2u(group.x,lane+128u), group.y, line[lane+128u].yzxw);
}

fn sampleGrid(p: vec2i, layer: i32) -> vec4f {
    return textureLoad(displaceIn, p & vec2i(255), layer, 0);
}

fn oldFoam(p: vec2i, layer: i32) -> f32 {
    return textureLoad(history, p & vec2i(255), layer, 0).w;
}

fn advect(position: vec2f, layer: i32) -> f32 {
    let p = vec2i(floor(position));
    let f = fract(position);
    let a = mix(oldFoam(p,layer), oldFoam(p+vec2i(1,0),layer), f.x);
    let b = mix(oldFoam(p+vec2i(0,1),layer), oldFoam(p+vec2i(1),layer), f.x);
    return mix(a, b, f.y);
}

@compute @workgroup_size(8,8)
fn surface(@builtin(global_invocation_id) id: vec3u) {
    let p = vec2i(id.xy);
    let layer = i32(id.z);
    let scale = 256. / metres(id.z);
    let u = vec2i(1,0);
    let v = vec2i(0,1);
    let dx = vec3f(1,0,0) + (sampleGrid(p+u,layer).xyz - sampleGrid(p-u,layer).xyz)*(.5*scale);
    let dy = vec3f(0,1,0) + (sampleGrid(p+v,layer).xyz - sampleGrid(p-v,layer).xyz)*(.5*scale);
    let jacobian = dx.x*dy.y - dx.y*dy.x;
    let slope = vec2f(dx.z*dy.y - dy.z*dx.y, dy.z*dx.x - dx.z*dy.x) / max(.15,jacobian);

    // The displaced grid follows the orbital motion. Backtrace a smaller
    // downwind drift relative to that grid before integrating bubble density.
    let drift = .025*sea.wind*sea.heading;
    let memory = select(advect(vec2f(p)-drift*(sea.dt*scale), layer), 0., sea.reset > 0.);
    let lifetime = select(select(1.82,.45,layer==2),3.6,layer==0);
    let threshold = select(select(.667,.63,layer==2),.723,layer==0);
    let breaking = smoothstep(0.,.185,threshold-jacobian);
    let front = smoothstep(-.85,.45,sampleGrid(p,layer).w);
    let injection = breaking*smoothstep(4.5,14.,sea.wind)*max(0.,sea.foam)
        * select(1.,.32,layer==2)*(.58+.42*front);
    let loss = 1./lifetime + 1.10*max(0.,jacobian-1.);
    let source = select(select(4.6,11.5,layer==2),1.66,layer==0)*pow(clamp(injection,0.,1.),1.5);
    let rate = loss + source;
    let seconds = select(sea.dt, .15, sea.reset > 0.);
    let foam = mix(source/rate, memory, exp(-seconds*rate));
    textureStore(surfaceOut, p, layer, vec4f(slope, jacobian, clamp(foam,0.,1.)));
}

@compute @workgroup_size(8,8)
fn mip(@builtin(global_invocation_id) id: vec3u) {
    // Adjacent, non-overlapping views of the same texture. Reducing the
    // slopes before normalizing avoids biasing distant water toward peaks.
    if (any(id.xy >= textureDimensions(mipOut))) { return; }
    let p = id.xy*2u;
    let a = textureLoad(mipIn, p, id.z, 0);
    let b = textureLoad(mipIn, p+vec2u(1,0), id.z, 0);
    let c = textureLoad(mipIn, p+vec2u(0,1), id.z, 0);
    let d = textureLoad(mipIn, p+vec2u(1), id.z, 0);
    textureStore(mipOut, id.xy, id.z, .25*(a+b+c+d));
}
