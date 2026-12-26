// evani.shader.rc.glass.water.stub
// A game without glass-water uses the plain pane. The model check
// reports a missing part when a model uses variants 7 to 10.
fn rc_glass_water(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    return rc_glass_pane(b, f, i, q);
}
