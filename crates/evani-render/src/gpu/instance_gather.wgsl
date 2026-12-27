// Each 64-byte mesh instance is four opaque vectors. Integer loads preserve
// every bit of a decal offset, signed zero, material ID or packed payload.
struct Instance {
    words: array<vec4u, 4>,
}

@group(0) @binding(0) var<storage, read> scenery: array<Instance>;
@group(0) @binding(1) var<storage, read> edits: array<vec4u>;
@group(0) @binding(2) var<storage, read_write> destination: array<Instance>;

@compute @workgroup_size(64)
fn gather(@builtin(global_invocation_id) id: vec3u) {
    let i = id.x;
    let key = edits[i >> 2u][i & 3u];
    if key == 0xffffffffu { return; } // padding in the last workgroup
    if (key & 0x80000000u) == 0u {
        destination[i] = scenery[key];
    } else {
        let start = key & 0x7fffffffu;
        destination[i] = Instance(array<vec4u, 4>(
            edits[start], edits[start+1u], edits[start+2u], edits[start+3u]
        ));
    }
}
