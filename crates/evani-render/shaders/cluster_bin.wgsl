// Clustered forward light binning (evani-render feature `clustered`, S5-R3).
// One thread per cluster: 16 x 9 screen tiles x 16 depth slices per view
// (exponential from `info.w`; slice 0 starts at the eye and the last runs
// on), up to 4 views. Each cluster's view-space box is tested against the
// candidate spheres and keeps up to 31: word 0's low byte is the count,
// bytes 1..31 of the cluster's 8 words are light indices. The light record
// layout matches gpu/lights.rs.

struct PointLight { pos_range: vec4<f32>, color: vec4<f32> }
struct LightView { rect: vec4<f32>, eye: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32> }
struct Lights { info: vec4<f32>, views: array<LightView, 4>, list: array<PointLight, 256> }

@group(0) @binding(0) var<uniform> lights: Lights;
@group(0) @binding(1) var<storage, read_write> clusters: array<u32>;

const TILES_X: u32 = 16u;
const TILES_Y: u32 = 9u;
const SLICES: u32 = 16u;
const PER_VIEW: u32 = 2304u; // TILES_X * TILES_Y * SLICES
const MAX_IN: u32 = 31u;

// A workgroup never spans two views (2304 is divisible by 64). For long
// lists its lanes share one transform per light and an ordered bit mask of
// candidates in the group's depth range. Both arrays start at zero.
const LANES: u32 = 64u;
var<workgroup> bounds: array<vec4<f32>, 256>;
var<workgroup> present: array<atomic<u32>, 8>;

fn light_bound(i: u32, vw: LightView) -> vec4<f32> {
    let l = lights.list[i];
    let d = l.pos_range.xyz - vw.eye.xyz;
    return vec4<f32>(dot(d, vw.right.xyz), dot(d, vw.up.xyz), dot(d, vw.fwd.xyz), l.pos_range.w * l.pos_range.w);
}

fn overlaps(bound: vec4<f32>, lo: vec3<f32>, hi: vec3<f32>) -> bool {
    let e = bound.xyz - clamp(bound.xyz, lo, hi);
    return dot(e, e) <= bound.w;
}

fn slice_edge(k: u32) -> f32 {
    let z = lights.info.w * exp2(f32(k) / lights.info.z);
    return select(select(z, 0.0, k == 0u), 1e5, k == SLICES);
}

@compute @workgroup_size(64)
fn cs_main(@builtin(global_invocation_id) id: vec3<u32>, @builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) lane: u32) {
    let c = id.x;
    let view = group.x / (PER_VIEW / LANES);
    if (view >= min(u32(lights.info.y), 4u)) {
        return;
    }
    let vw = lights.views[view];
    let t = c % PER_VIEW;
    let tx = t % TILES_X;
    let ty = (t / TILES_X) % TILES_Y;
    let tz = t / (TILES_X * TILES_Y);
    // Tile edges in NDC (y up; tile row 0 is the top) scaled by the half
    // field of view, so a point at view depth z spans `edge * z`.
    let a = vec2<f32>(-1.0 + 2.0 * f32(tx) / f32(TILES_X), 1.0 - 2.0 * f32(ty + 1u) / f32(TILES_Y)) * vec2<f32>(vw.right.w, vw.up.w);
    let b = a + vec2<f32>(2.0 / f32(TILES_X), 2.0 / f32(TILES_Y)) * vec2<f32>(vw.right.w, vw.up.w);
    let z0 = slice_edge(tz);
    let z1 = slice_edge(tz + 1u);
    let lo = vec3<f32>(min(a * z0, a * z1), z0);
    let hi = vec3<f32>(max(b * z0, b * z1), z1);
    var count = 0u;
    let n = min(u32(lights.info.x), 256u);
    // A few lights fit in three words. Keep them local and avoid building
    // the shared candidate set (the light count is uniform).
    if (n <= 8u) {
        var packed = vec3<u32>(0u);
        for (var i = 0u; i < n; i++) {
            if (overlaps(light_bound(i, vw), lo, hi)) {
                count += 1u;
                packed[count / 4u] |= i << ((count % 4u) * 8u);
            }
        }
        clusters[c * 8u] = packed.x | count;
        if (count >= 4u) {
            clusters[c * 8u + 1u] = packed.y;
        }
        if (count == 8u) {
            clusters[c * 8u + 2u] = packed.z;
        }
        return;
    }

    // Some groups straddle two slices. Use the union here and still do
    // the exact sphere-box test for each cluster below.
    let first = group.x * LANES % PER_VIEW;
    let zmin = slice_edge(first / (TILES_X * TILES_Y));
    let zmax = slice_edge((first + LANES - 1u) / (TILES_X * TILES_Y) + 1u);
    for (var i = lane; i < n; i += LANES) {
        let bound = light_bound(i, vw);
        let dz = bound.z - clamp(bound.z, zmin, zmax);
        if (dz * dz <= bound.w) {
            bounds[i] = bound;
            atomicOr(&present[i / 32u], 1u << (i % 32u));
        }
    }
    workgroupBarrier();

    // Read low bits first so the first MAX_IN hits still win, regardless
    // of the order in which the workgroup set them.
    var words: array<u32, 8>;
    for (var block = 0u; block < (n + 31u) / 32u && count < MAX_IN; block++) {
        var mask = atomicLoad(&present[block]);
        while (mask != 0u) {
            let i = block * 32u + firstTrailingBit(mask);
            mask &= mask - 1u;
            if (overlaps(bounds[i], lo, hi)) {
                count += 1u;
                words[count / 4u] |= i << ((count % 4u) * 8u);
                if (count == MAX_IN) {
                    break;
                }
            }
        }
    }
    // Both fragment paths stop at count. Always overwrite word zero, even
    // for an empty cluster, but leave unused trailing words untouched.
    words[0] |= count;
    for (var k = 0u; k <= count / 4u; k++) {
        clusters[c * 8u + k] = words[k];
    }
}
