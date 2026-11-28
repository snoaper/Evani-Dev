// evani.shader.rc.stone.granular.stub
// The granular piece's stand-in, in every stone shader but the granular
// one's: rc_stone calls these only for variants 0-8 and 10, which draw with
// the granular piece's own shader.
fn rc_stone_t(b: RecBlock, p: vec2f, y: f32, kg: f32, kv: f32, kt: f32) -> vec4f {
    return vec4f();
}
fn rc_stone_gh(b: RecBlock, w: vec3f, ng: vec3f, q: u32) -> f32 {
    return 0.;
}
fn rc_stone_r(b: RecBlock, p: vec2f) -> vec2f {
    return vec2f();
}
