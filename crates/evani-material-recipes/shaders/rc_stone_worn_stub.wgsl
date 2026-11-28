// evani.shader.rc.stone.worn.stub
// The water-worn piece's stand-in: rc_stone calls these only for variant 11,
// which draws with the water-worn piece's own shader.
fn rc_stone_ww(b: RecBlock, w: vec3f, k: f32) -> RcWorn {
    return RcWorn();
}
fn rc_stone_wh(b: RecBlock, w: vec3f) -> f32 {
    return 0.;
}
