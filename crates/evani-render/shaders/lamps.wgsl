// evani.shader.lamps
// Lamps (evani-render feature `lamps`): the light list's records with a cone,
// a falloff, a size, highlights and a shadow. Appended to the forward module
// at pipeline build in place of the plain point-light code (src/lamp/wgsl.rs);
// `lights` and `clusters` are declared after it, `lamp_vis` by the shadow file
// or its stub, `lamp_lobe` by the look's specular slot where there is one. The
// layout matches `write_lamp` and `write_shadow` in src/lamp.rs.

struct PointLight { pos_range: vec4<f32>, color: vec4<f32> }

struct LampShape {
    // Where it shines (unit), and the cosine of the cone's edge (-2: a round
    // lamp, no cone).
    dir: vec4<f32>,
    // 1 / (cos inner - cos edge), half the falloff exponent, the source's
    // radius squared, highlight strength.
    beam: vec4<f32>,
    // The shadow map's up axis, and 1 / tan of half its view angle.
    up: vec4<f32>,
    // Shadow strength (0: none), the map's near plane (m), its faces (1 or
    // 6), and 1 / tan of the cone's edge for a reflector beam (0: even).
    shade: vec4<f32>,
    // The map layer of each face (-1: no casters on this side).
    layers: array<vec4<f32>, 2>,
    // The ball round everything it can light (the binning pass reads it).
    bound: vec4<f32>,
}

struct Lamps {
    // One texel of the shadow map in uv, filter width (texels), depth bias
    // (m), normal offset (texels).
    info: vec4<f32>,
    // x: the wide shadow filter. y: highlight strength of every lamp.
    more: vec4<f32>,
    list: array<LampShape, LAMP_MAX>,
}

@group(3) @binding(2) var<uniform> lamps: Lamps;

// What a highlight needs to know about the surface.
struct LampSurface {
    view: vec3<f32>,
    ndv: f32,
    base: vec3<f32>,
    rough: f32,
    metal: f32,
}

struct LampLight { diffuse: vec3<f32>, shine: vec3<f32> }

// The light's share at `c`, the cosine of the angle off the lamp's axis.
fn lamp_beam(i: u32, c: f32) -> f32 {
    let edge = lamps.list[i].dir.w;
    if (edge < -1.5) {
        return 1.0;
    }
    let x = clamp((c - edge) * lamps.list[i].beam.x, 0.0, 1.0);
    let k = x * x * (3.0 - 2.0 * x);
    let spread = lamps.list[i].shade.w;
    if (spread <= 0.0 || k <= 0.0) {
        return k;
    }
    // A reflector torch: hot core, corona, weak spill and a faint ring, by
    // the distance from the middle of the beam (1 at its edge).
    let r = sqrt(max(1.0 - c * c, 0.0)) / max(c, 1e-3) * spread;
    let core = r * 5.9;
    let corona = r * 2.5;
    let ring = (r - 0.5) * 20.0;
    return k * (0.62 * exp(-core * core) + 0.26 * exp(-corona * corona) + 0.07 + 0.05 * exp(-ring * ring));
}

// Light `i` on the point `p`: `n` is the shading normal, `g` the surface's
// own (the shadow steps off along it).
fn lamp_light(i: u32, p: vec3<f32>, n: vec3<f32>, g: vec3<f32>, s: LampSurface, shiny: bool) -> LampLight {
    var out = LampLight(vec3<f32>(0.0), vec3<f32>(0.0));
    let l = lights.list[i];
    let d = l.pos_range.xyz - p;
    let d2 = dot(d, d);
    let q = d2 / max(l.pos_range.w * l.pos_range.w, 1e-6);
    let fall = clamp(1.0 - q * q, 0.0, 1.0);
    let inv_dist = inverseSqrt(max(d2, 1e-8));
    let to = d * inv_dist;
    let ndl = dot(n, to);
    if (fall <= 0.0 || ndl <= 0.0) {
        return out;
    }
    var k = fall * fall;
    var gloss = 0.0;
    if (l.color.w > 0.5) {
        k *= lamp_beam(i, -dot(to, lamps.list[i].dir.xyz));
        if (k <= 0.0) {
            return out;
        }
        let vis = lamp_vis(i, -d, inv_dist, l.pos_range.w, g);
        if (vis <= 0.0) {
            return out;
        }
        // The default inverse-square lamp already has its denominator.
        let beam = lamps.list[i].beam;
        var decay = d2;
        if (beam.y != 1.0) {
            decay = pow(d2, beam.y);
        }
        k *= vis / (decay + beam.z);
        gloss = beam.w * lamps.more.y;
    } else {
        // A plain light, as without lamps.
        k = k / (d2 + 1.0);
    }
    out.diffuse = l.color.rgb * (k * max(slot_toon_ramp(ndl), 0.0));
    if (shiny && gloss > 0.0) {
        // Opposed eye and lamp rays have no unit half-vector. Keep this
        // finite at grazing angles and the GGX cosine in its valid range.
        let h = to + s.view;
        let ndh = clamp(dot(n, h * inverseSqrt(max(dot(h, h), 1e-12))), 0.0, 1.0);
        out.shine = l.color.rgb * (k * gloss) * lamp_lobe(ndh, ndl, s);
    }
    return out;
}

// Every light on the point `p`, drawn at `frag`.
fn lamp_sum(p: vec3<f32>, n: vec3<f32>, g: vec3<f32>, frag: vec4<f32>, s: LampSurface, shiny: bool) -> LampLight {
    var sum = LampLight(vec3<f32>(0.0), vec3<f32>(0.0));
    let at = lamp_cluster(p, frag);
    let count = lamp_count(at);
    for (var k = 1u; k <= count; k++) {
        let one = lamp_light(lamp_index(at, k), p, n, g, s, shiny);
        sum.diffuse += one.diffuse;
        sum.shine += one.shine;
    }
    return sum;
}

// The point-light term the engine's own stages call (diffuse only).
fn point_lights(p: vec3<f32>, n: vec3<f32>, frag: vec4<f32>) -> vec3<f32> {
    return lamp_sum(p, n, n, frag, LampSurface(vec3<f32>(0.0), 1.0, vec3<f32>(0.0), 1.0, 0.0), false).diffuse;
}
