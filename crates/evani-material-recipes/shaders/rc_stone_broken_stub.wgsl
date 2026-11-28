// evani.shader.rc.stone.broken.stub
// The broken piece's stand-in: rc_stone calls these only for variant 12,
// which draws with the broken piece's own shader when the game lists the
// `stone-broken` part; without it variant 12 draws with the default piece and
// this plain look (colour A, flat).
fn rc_stone_bk(b: RecBlock, w: vec3f, k: f32, s: f32, fv: vec3f) -> RcWorn {
    return RcWorn(b.col_a, vec3f(0.));
}
fn rc_stone_bn(b: RecBlock, n: vec3f, t: mat2x3<f32>, w: vec3f, ws: f32, kw: f32, bt: vec3f, nr: f32) -> vec3f {
    return n;
}
