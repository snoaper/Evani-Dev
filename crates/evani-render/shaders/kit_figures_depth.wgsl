// evani.shader.kit_figures_depth
// Kit figures in the depth passes: the sun's and the lamps' shadow maps and
// the ambient occlusion's depth. After shaders/kit_figures.wgsl and the kit's
// shared code. Whole figures draw with `fig_depth_vs` alone; open ones (holes,
// lost limbs) run the kit's `figure_gone` for every pixel.

struct Shadow {
    light_vp: mat4x4<f32>,
    unlit: array<vec4<f32>, 4>,
}

@group(0) @binding(0) var<uniform> s: Shadow;

struct FigHole {
    @builtin(position) pos: vec4<f32>,
    @location(0) rest: vec4<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec4<f32>,
    @location(3) cut: vec4<f32>,
    @location(4) color: vec4<f32>,
    @location(5) @interpolate(flat) which: vec2<u32>,
}

@vertex
fn fig_depth_vs(v: FigVertex, @builtin(instance_index) i: u32) -> @builtin(position) vec4<f32> {
    let d = fig_draw(i);
    var p = fig_rest(v, d.scale);
    if (!figure_point(d.paint, d.figure, &p)) {
        return vec4<f32>(0.0, 0.0, -1.0, 0.0);
    }
    return s.light_vp * vec4<f32>(fig_at(fig_matrix(d, v.joints, v.weights), p.pos), 1.0);
}

@vertex
fn fig_hole_vs(v: FigVertex, @builtin(instance_index) i: u32) -> FigHole {
    let d = fig_draw(i);
    let r = fig_rest(v, d.scale);
    var p = r;
    let keep = figure_point(d.paint, d.figure, &p);
    let at = s.light_vp * vec4<f32>(fig_at(fig_matrix(d, v.joints, v.weights), p.pos), 1.0);
    return FigHole(select(vec4<f32>(0.0, 0.0, -1.0, 0.0), at, keep), vec4<f32>(r.pos, r.spare), r.normal, vec4<f32>(r.uv, r.uv2), r.cut, r.color, vec2<u32>(d.paint, d.figure));
}

@fragment
fn fig_hole_fs(in: FigHole) {
    if (figure_gone(in.which.x, in.which.y, FigPoint(in.rest.xyz, in.rest.w, in.normal, in.uv.xy, in.uv.zw, in.cut, in.color))) {
        discard;
    }
}
