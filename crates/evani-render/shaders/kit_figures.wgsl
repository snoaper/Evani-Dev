// evani.shader.kit_figures
// Kit figures (evani-render feature `kit-figures`, src/kit_figures.rs):
// skinned bodies a kit builds in memory and paints with its own code. This
// part is in the picture's module and in the depth module (shadow maps and
// ambient occlusion). After it comes the kit's shared code, which may define
//   fn figure_point(paint: u32, figure: u32, p: ptr<function, FigPoint>) -> bool
//     moves a vertex before the skeleton does; false drops it
//   fn figure_gone(paint: u32, figure: u32, p: FigPoint) -> bool
//     cuts a hole into what a figure drawn as `open` casts
// `figure` is where the figure's own records start: fig[figure], and on.

struct FigVertex {
    @location(0) pos: vec4<f32>,
    @location(1) normal: vec2<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv2: vec2<f32>,
    @location(4) cut: vec4<f32>,
    @location(5) joints: vec4<u32>,
    @location(6) weights: vec4<f32>,
    @location(7) color: vec4<f32>,
}

// A point of the body at rest: metres in the figure's own space.
struct FigPoint {
    pos: vec3<f32>,
    spare: f32,
    normal: vec3<f32>,
    uv: vec2<f32>,
    uv2: vec2<f32>,
    cut: vec4<f32>,
    color: vec4<f32>,
}

// One draw: three rows of its place in the world, then where its joints and
// its own records start, the metres of a position's 1.0, and its paint (plus
// 64 for a figure held before the camera).
struct FigDraw { r0: vec4<f32>, r1: vec4<f32>, r2: vec4<f32>, joints: u32, figure: u32, scale: f32, paint: u32, hand: bool }

@group(2) @binding(0) var<storage, read> fig: array<vec4<f32>>;
@group(2) @binding(1) var fig_wrap: sampler;
@group(2) @binding(2) var fig_clamp: sampler;
@group(2) @binding(3) var fig_tex0: texture_2d_array<f32>;
@group(2) @binding(4) var fig_tex1: texture_2d_array<f32>;
@group(2) @binding(5) var fig_tex2: texture_2d_array<f32>;
@group(2) @binding(6) var fig_tex3: texture_2d_array<f32>;
@group(2) @binding(7) var fig_tex4: texture_2d_array<f32>;
@group(2) @binding(8) var fig_tex5: texture_2d_array<f32>;

fn fig_draw(i: u32) -> FigDraw {
    let a = i * 4u;
    let w = fig[a + 3u];
    let p = u32(w.w);
    return FigDraw(fig[a], fig[a + 1u], fig[a + 2u], u32(w.x), u32(w.y), w.z, p & 63u, p >= 64u);
}

// The unit vector of an octahedral pair.
fn fig_octa(e: vec2<f32>) -> vec3<f32> {
    let z = 1.0 - abs(e.x) - abs(e.y);
    let t = max(-z, 0.0);
    return normalize(vec3<f32>(e.x + select(t, -t, e.x >= 0.0), e.y + select(t, -t, e.y >= 0.0), z));
}

fn fig_rest(v: FigVertex, scale: f32) -> FigPoint {
    return FigPoint(v.pos.xyz * scale, v.pos.w, fig_octa(v.normal), v.uv, v.uv2 * 4.0, v.cut * 4.0, v.color);
}

// The skeleton's matrix at a vertex, in the world: three rows.
fn fig_matrix(d: FigDraw, j: vec4<u32>, w: vec4<f32>) -> mat3x4<f32> {
    var m0 = vec4<f32>(0.0);
    var m1 = vec4<f32>(0.0);
    var m2 = vec4<f32>(0.0);
    for (var k = 0u; k < 4u; k++) {
        if (w[k] > 0.0) {
            let a = d.joints + j[k] * 3u;
            m0 += fig[a] * w[k];
            m1 += fig[a + 1u] * w[k];
            m2 += fig[a + 2u] * w[k];
        }
    }
    let o = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    return mat3x4<f32>(
        d.r0.x * m0 + d.r0.y * m1 + d.r0.z * m2 + d.r0.w * o,
        d.r1.x * m0 + d.r1.y * m1 + d.r1.z * m2 + d.r1.w * o,
        d.r2.x * m0 + d.r2.y * m1 + d.r2.z * m2 + d.r2.w * o,
    );
}

fn fig_at(m: mat3x4<f32>, p: vec3<f32>) -> vec3<f32> {
    let q = vec4<f32>(p, 1.0);
    return vec3<f32>(dot(m[0], q), dot(m[1], q), dot(m[2], q));
}

fn fig_along(m: mat3x4<f32>, n: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(m[0].xyz, n), dot(m[1].xyz, n), dot(m[2].xyz, n));
}
