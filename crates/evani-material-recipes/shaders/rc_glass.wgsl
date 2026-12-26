// evani.shader.rc.glass
// Glass (recipe 24, batch 3 build plan 3.3; drawn with B3-P3's see-through
// pass). Written fresh for Evani.Dev: window, bottle and crystal glass,
// stained glass that glows when the sun is behind it, leaded diamond panes,
// wired safety glass and glass blocks, for any uv surface (pattern space is
// uv times pane_scale). The recipe writes a straight colour and its alpha:
// the see-through pass premultiplies and blends it (crate::blend: OVER, or
// REFRACT for frosted, wavy and block glass, which also bend and blur what is
// behind); drawn opaque (blend off), it is a tinted gloss.
//   numbers: na = thickness, frost, waviness, pane scale (1-40 per uv);
//            nb.x = backlight, nb.y = swirl (P8-4: a coloured ribbon inside,
//            colour B, its width; 0 none; every tier)
//   colours: A tint (what comes through; also the body's colour), B came (the
//            lead lines, the wire, a block's joints)
//   variants: 0 window, 1 bottle (darker towards the edges), 2 crystal (facet
//   sparkle), 3 stained (deep colour, seeds and streaks), 4 leaded (diamond
//   panes in lead), 5 wired (a square wire grid inside), 6 block (square units
//   with lumpy faces and a thick edge), 7 clear pool, 8 silt water,
//   9 peat water, 10 sea water
//   extras: backlight (bit 0: the sun's glow through the pane)
// Levels (q, the glass group): every level draws the same panes, lines,
// tint, frost and waviness (the same look on every device; lite's streaks
// come from two sines instead of noise taps); medium adds the
// stained glass's seeds and the crystal's sparkle; high adds a second, finer
// ripple. Lines fade to their share of colour under 1.5 px (rc_aa), so a far
// leaded window reads as an even tint and never shimmers.

// The two pieces share the glass blend and refraction path. A pane
// needs none of the pool, silt, peat or wave shader in glass-water.
fn rc_glass(b: RecBlock, f: MatFrame, i: MatIn, q: u32) -> MatOut {
    if (b.variant >= 7u && b.variant <= 10u) {
        return rc_glass_water(b, f, i, q);
    }
    return rc_glass_pane(b, f, i, q);
}
