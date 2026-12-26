// evani.shader.kit_figures_lit
// Kit figures in the picture: after the engine's forward module (the frame,
// the look's slots, the lamps and their shadows) and shaders/kit_figures.wgsl.
// The kit's paints come after it, one function for each:
//   fn figure_<name>(f: FigFragment) -> FigSurface
// A paint may `discard`. The kit may also say how a surface answers a light:
//   fn figure_light(s: FigSurface, to: vec3<f32>, view: vec3<f32>, light: vec3<f32>, gloss: f32) -> vec3<f32>

struct FigOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) rest: vec3<f32>,
    @location(3) rest_normal: vec3<f32>,
    @location(4) uv: vec4<f32>,
    @location(5) cut: vec4<f32>,
    @location(6) color: vec4<f32>,
    @location(7) along: vec4<f32>,
    @location(8) @interpolate(flat) which: vec2<u32>,
}

struct FigFragment {
    world: vec3<f32>,
    // The mesh's own normal in the world, unit; not turned for a back side.
    normal: vec3<f32>,
    // The same point of the body at rest.
    rest: vec3<f32>,
    rest_normal: vec3<f32>,
    uv: vec2<f32>,
    uv2: vec2<f32>,
    cut: vec4<f32>,
    color: vec4<f32>,
    // The vertex colour read as a direction (rgb * 2 - 1), in the world.
    along: vec3<f32>,
    spare: f32,
    // To the eye, unit.
    view: vec3<f32>,
    front: bool,
    // Where the figure's own records start.
    figure: u32,
    // Held before the camera.
    hand: bool,
    frag: vec4<f32>,
}

struct FigSurface {
    color: vec3<f32>,
    rough: f32,
    // The unit normal to light with.
    normal: vec3<f32>,
    metal: f32,
    glow: vec3<f32>,
    // The share of the ambient light that gets there.
    ao: f32,
    // Highlight strength (1: a plain dielectric).
    shine: f32,
    // How far past the edge of the light `figure_light` still wants to be
    // asked (0: never from behind).
    reach: f32,
    // Coverage, read from paints with cut-out edges.
    alpha: f32,
    // The kit's own, handed on to `figure_light`.
    more: vec4<f32>,
    more2: vec4<f32>,
}

@vertex
fn fig_vs(v: FigVertex, @builtin(instance_index) i: u32) -> FigOut {
    let d = fig_draw(i);
    var p = fig_rest(v, d.scale);
    let rest = p;
    let keep = figure_point(d.paint, d.figure, &p);
    let m = fig_matrix(d, v.joints, v.weights);
    var o: FigOut;
    o.world = fig_at(m, p.pos);
    // A dropped vertex goes behind the camera with all its triangles.
    o.pos = select(vec4<f32>(0.0, 0.0, -1.0, 0.0), frame.view_proj * vec4<f32>(o.world, 1.0), keep);
    o.normal = fig_along(m, p.normal);
    o.rest = rest.pos;
    o.rest_normal = rest.normal;
    o.uv = vec4<f32>(p.uv, p.uv2);
    o.cut = p.cut;
    o.color = p.color;
    o.along = vec4<f32>(fig_along(m, p.color.rgb * 2.0 - 1.0), p.spare);
    o.which = vec2<u32>(d.figure, select(0u, 1u, d.hand));
    return o;
}

fn fig_fragment(in: FigOut, front: bool) -> FigFragment {
    let e = frame.eye.xyz - in.world;
    return FigFragment(
        in.world, in.normal * inverseSqrt(max(dot(in.normal, in.normal), 1e-12)), in.rest, in.rest_normal, in.uv.xy, in.uv.zw, in.cut, in.color,
        in.along.xyz * inverseSqrt(max(dot(in.along.xyz, in.along.xyz), 1e-12)), in.along.w, e * inverseSqrt(max(dot(e, e), 1e-12)), front, in.which.x, in.which.y > 0u, in.pos,
    );
}

// An empty surface: matt grey.
fn fig_surface(f: FigFragment) -> FigSurface {
    return FigSurface(vec3<f32>(0.5), 0.8, f.normal * select(-1.0, 1.0, f.front), 0.0, vec3<f32>(0.0), 1.0, 1.0, 0.0, 1.0, vec4<f32>(0.0), vec4<f32>(0.0));
}

// The engine's own answer to a light: a matt share and one highlight (GGX).
fn fig_plain_light(s: FigSurface, to: vec3<f32>, view: vec3<f32>, light: vec3<f32>, gloss: f32) -> vec3<f32> {
    let ndl = dot(s.normal, to);
    if (ndl <= 0.0) {
        return vec3<f32>(0.0);
    }
    let h = normalize(to + view);
    let ndh = max(dot(s.normal, h), 0.0);
    let ndv = max(dot(s.normal, view), 1e-3);
    let a = clamp(s.rough * s.rough, 0.002, 1.0);
    let d = ndh * ndh * (a * a - 1.0) + 1.0;
    let vis = 0.5 / max(mix(2.0 * ndl * ndv, ndl + ndv, a), 1e-4);
    let f0 = mix(vec3<f32>(0.04 * s.shine), s.color, s.metal);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - clamp(dot(view, h), 0.0, 1.0), 5.0) * min(s.shine, 1.0);
    let lobe = min(a * a / (3.14159265 * d * d) * vis, 64.0);
    return light * ndl * (s.color * (1.0 - s.metal) + gloss * lobe * fresnel);
}

// The surface in all the light there is, with the look's fog.
fn fig_finish(f: FigFragment, s: FigSurface) -> vec4<f32> {
    let side = f.normal * select(-1.0, 1.0, f.front);
    var c = s.glow + s.color * fig_ambient(s.normal, f.frag, f.hand) * s.ao + fig_lamps(f, s, side);
    if (max(frame.light_color.r, max(frame.light_color.g, frame.light_color.b)) > 0.0 && dot(s.normal, frame.light_dir.xyz) > -s.reach) {
        c += figure_light(s, frame.light_dir.xyz, f.view, frame.light_color.rgb * shadow_vis(f.world, side), 1.0);
    }
    let haze = clamp(slot_fog(length(f.world - frame.eye.xyz), f.world.y), 0.0, 1.0);
    return vec4<f32>(mix(clamp(c, vec3<f32>(0.0), vec3<f32>(512.0)), frame.fog_color.rgb, haze), 1.0);
}

// Which of a pixel's four samples a soft edge covers. Neighbouring pixels
// split the steps between them.
fn fig_cover(alpha: f32, frag: vec4<f32>) -> u32 {
    let q = vec2<u32>(frag.xy) & vec2<u32>(1u);
    let part = (f32((q.x ^ q.y) * 2u + q.y) + 0.5) * 0.25;
    let n = u32(clamp(floor(alpha * 4.0 + part), 0.0, 4.0));
    let m = (1u << n) - 1u;
    let r = (q.x + 2u * q.y) & 3u;
    return ((m << r) | (m >> (4u - r))) & 15u;
}

struct FigEdge { @location(0) color: vec4<f32>, @builtin(sample_mask) mask: u32 }
