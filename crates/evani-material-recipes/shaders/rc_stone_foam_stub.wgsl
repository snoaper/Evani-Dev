// evani.shader.rc.stone.foam.stub
// The foam piece's stand-in: rc_stone calls this only for variant 13, which
// draws with the foam piece's own shader when the game lists the
// `stone-foam` part; without it variant 13 draws with the default piece and
// this plain look (colour A, the water alone, smooth).
fn rc_stone_fm(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    return rc_out(i, b.col_a, .12, 0.);
}
