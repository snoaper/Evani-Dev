//! Turf (`planned:turf`, the block tree's mix of short grass grown over dark
//! loam, with worn bare patches): a mix has no generator of its own, so it is
//! laid as an assembly of its two finished parts (docs/ASSET_STUDIO_GUIDE.md
//! "Mixes: built as an assembly"), in two styles. Each part keeps its own
//! recipe; the mix says only how it is laid.
//!
//! The Voxel style (`WK08`, Evani.commons column 87, [`voxel`]):
//!
//! * the soil is the library's voxel dark loam (column 83): its own ramp of
//!   cube tones ([`crate::soil::voxel::TONES`], the top's dry-to-dark browns,
//!   the cut's muted ones), laid as the turf's slab: a square of cubes on the
//!   short grass's own voxel grid, `DEPTH` cubes deep, its cut sides straight,
//!   its top rising in broad cushions under the sward ([`voxel::CUSHIONS`])
//!   and, where it is worn bare, open and flat, a rare cube raised half a
//!   cube and a few specks of moss ([`voxel::ground`]); every cube of the cut
//!   sides and the worn soil a
//!   face of one tone, bevelled and set a little in or out so each cube reads
//!   on its own, the top's ramp a red-brown topsoil ([`voxel::TOP_TINT`]), the
//!   cut's a warm mid brown ([`voxel::TINT`]);
//! * the grass is the library's short grass in its Voxel recipe
//!   ([`crate::wrapped::short_grass_recipe`], column 82), drawn by evani-grass
//!   and laid at the turf's scale ([`voxel::grass_recipe`]: the soil's cube
//!   as its voxel, one olive hue varying mostly in lightness), its columns
//!   even (evani-grass's patch `even`, [`voxel::EVEN`]) and set into the
//!   soil in rounded clumps, so the sward reads as small cushions of cubes
//!   rising over the ground's own, each cube's edges catching the light and
//!   the cushions' tops lighter and yellower, the hollows darker (its `rise`,
//!   [`voxel::RISE`]); the composer's scattered copies (`compose::assemble`
//!   over the patch, the link's density and scale) say where the sward grows,
//!   with the soil worn open in one main patch front-centre right
//!   ([`voxel::OPEN`]) and smaller ragged strips round it, low stragglers at
//!   their edges; the sward falls away over the last two cells before the
//!   cut, and along most of the rim its tufts hang one to two cubes down it.
//!
//! [`voxel::soil`] is the mesh (what `commons stats` counts for `mix-turf` in
//! `WK08`), [`voxel::tops`] the soil's top over each cell and
//! [`voxel::grass_ground`] where the grass stands: a game hands it to
//! evani-grass as a patch's height grid over [`voxel::grass_half`] each way
//! (the proc-field kit's `turf` scene does).
//!
//! The photoreal style (Cinematic Realism `WK24`, Evani.commons column 88,
//! [`photoreal`]):
//!
//! * the soil is the folded dark loam's paint for a ground it covers
//!   ([`crate::linked::surface`], the link's own route: column 69's loose
//!   earth, [`crate::soil::ground`]) on a square slab of ground cut out of a
//!   field: its top rises and falls in low swells and grassy hummocks, sinks a
//!   little where it is worn bare, and its cut sides show a few centimetres
//!   of soil over the floor;
//! * the grass is the library's short grass in its photoreal recipe, the
//!   grazed pasture ([`crate::wrapped::short_grass_recipe`], column 68/100),
//!   drawn by evani-grass on the slab's own top: the composer's scattered
//!   copies of it (`compose::assemble` over a field round the patch, the
//!   link's density and scale) say where the sward grows: round each copy, a
//!   hummock round each larger one, and the soil worn open where few copies
//!   landed, in bare patches of a hand to a stride across.
//!
//! [`photoreal::soil`] is the mesh (what `commons stats` counts for
//! `mix-turf` with no style named, as for every photoreal item),
//! [`photoreal::grass_ground`] where the grass stands: a game hands it to
//! evani-grass as a patch's height grid (the proc-field kit's
//! `turf-photoreal` scene does).

use evani_procedural::Part;

/// The mix's Evani.commons item key.
pub const KEY: &str = "mix-turf";
/// Its block id in the tree (catalog/procedural/blocks.json).
pub const MIX: &str = "planned:turf";
/// The scattered part: its copies say where the sward grows.
pub const GRASS: &str = "vegetation-short-grass";
/// The base part: the ground.
pub const SOIL: &str = "material:ground.soil.loam";
/// One art style this build lays the mix in (Voxel, `WK08`).
pub const VOXEL: &str = "WK08";
/// The other art style this build lays the mix in (photoreal: Cinematic
/// Realism).
pub const PHOTOREAL: &str = evani_procedural::style::REALISM;

/// The mix's parts as laid in art style `style` (`None`: photoreal, the
/// style an item is counted in when none is named): the mesh `commons stats`
/// counts. An error names a style the build has no laying for.
pub fn parts(style: Option<&str>) -> Result<Vec<Part>, String> {
    match style {
        Some(VOXEL) => Ok(voxel::soil(voxel::DEPTH)),
        None => Ok(photoreal::soil(photoreal::Lay::default())),
        Some(s) if s == PHOTOREAL => Ok(photoreal::soil(photoreal::Lay::default())),
        Some(s) => Err(format!("{KEY}: this build lays turf only in the Voxel ({VOXEL}) and photoreal ({PHOTOREAL}) styles, not {s}")),
    }
}

/// Turf in the Voxel style.
pub mod voxel {
    use crate::soil;
    use evani_core::params::ParamValue;
    use evani_procedural::compose::{Instance, Options, assemble};
    use evani_procedural::noise::hash3;
    use evani_procedural::surface::{Surface, presets, srgb_to_linear};
    use evani_procedural::{Output, Part, geo, noise};
    use evani_render::mesh::Mesh;

    /// The voxel grid both parts stand on (m): the turf's cube, 2.75 cm; the
    /// short grass is laid with it as its voxel ([`grass_recipe`]), so a soil
    /// cube and a grass column are one size.
    pub const CUBE: f32 = 0.0275;
    /// Cubes along each side of the slab.
    pub const CELLS: usize = 62;
    /// The grass's cells along each side: the slab's and a ring one cube
    /// wide round it, where the rim's tufts hang over the cut (64, so the
    /// grass's 129-sample grid falls on every cell's middle).
    pub const GRASS_CELLS: usize = CELLS + 2;
    /// The slab's side (m): 1.705 m.
    pub const SIDE: f32 = CELLS as f32 * CUBE;
    /// Rows of cubes in the slab's cut sides by default.
    pub const DEPTH: usize = 6;
    /// The top's step (m): half a cube, as the grass's columns grow.
    pub const STEP: f32 = CUBE * 0.5;
    /// The soil's seed: column 83's own.
    pub const SEED: u32 = 83;
    /// The composer's seed for the grass's copies.
    pub const SCATTER_SEED: u32 = 87;
    /// Where a column outside the sward is set (m below the floor): under
    /// the floor, never seen, and the grass module's flat carpet (drawn at a
    /// patch's lowest point) with it.
    pub const BURY: f32 = -1.0;
    /// The cut sides' soil: the loam's cut tones multiplied by this (linear
    /// red, green, blue), a warm mid brown.
    pub const TINT: [f32; 3] = [1.58, 1.68, 1.4];
    /// The top's worn soil: the loam's top tones multiplied by this (linear),
    /// a deeper red-brown than the cut, the dry topsoil under the key light.
    pub const TOP_TINT: [f32; 3] = [1.42, 1.78, 1.15];
    /// A bevelled cube's face: how far its middle stands in from the cube's
    /// edges (a share of the cube); the bevels between catch and lose the
    /// light, so each cube of the cut and the worn soil reads on its own.
    pub const BEVEL: f32 = 0.16;
    /// How far a bevelled face's middle stands proud of its cube's plane,
    /// least and most (shares of the cube): each cube a little in or out.
    pub const PROUD: [f32; 2] = [0.04, 0.17];
    /// The grass's edge light (evani-grass's patch `edge`): its columns' top
    /// rims and corners a little lighter.
    pub const EDGE: f32 = 0.6;
    /// How even the grass's columns are (evani-grass's patch `even`): nearly
    /// all the recipe's height, a half-cube over or under now and then, so
    /// the sward's clumps and the ground's cushions shape it.
    pub const EVEN: f32 = 0.85;
    /// The grass's height light (evani-grass's patch `rise`): how much
    /// lighter and yellower the columns on the cushions' tops are, and darker
    /// in the hollows between.
    pub const RISE: f32 = 1.0;
    /// The moss specks on the worn soil (sRGB).
    pub const MOSS: [u8; 3] = [72, 86, 24];
    /// The paint bin the moss specks are drawn in (after the loam's twenty
    /// tones).
    const MOSS_BIN: usize = 20;
    /// The deep shade under the sward, between the tufts' feet (sRGB): two
    /// warm near-blacks, so a gap between tufts reads as their contact shade.
    pub const SHADE: [[u8; 3]; 2] = [[50, 30, 16], [38, 23, 12]];
    /// The paint bins the shade is drawn in (after the moss's).
    const SHADE_BIN: usize = 21;

    /// The soil laid at the turf's own tints over the default lay: what
    /// `commons stats` counts.
    pub fn soil(depth: usize) -> Vec<Part> {
        soil_laid(depth, Lay::default())
    }

    /// The soil laid at the turf's own tints over `lay`'s ground.
    pub fn soil_laid(depth: usize, lay: Lay) -> Vec<Part> {
        slab(depth, TINT, TOP_TINT, &ground(lay))
    }

    /// One of the loam's tones (an index into [`soil::voxel::TONES`]: the
    /// top's ramp 0 to 9 at `top`, the cut's 10 to 19 at `tint`) as the
    /// turf's paint, flat and matte, so a cube's face is one colour; the moss
    /// bin is [`MOSS`].
    fn paint(t: usize, tint: [f32; 3], top: [f32; 3]) -> Surface {
        let (c, k) = if t == MOSS_BIN {
            (MOSS, [1.0; 3])
        } else if t >= SHADE_BIN {
            (SHADE.get(t - SHADE_BIN).copied().unwrap_or(SHADE[0]), [1.0; 3])
        } else {
            (soil::voxel::TONES.get(t).copied().unwrap_or([60, 45, 40]), if t < 10 { top } else { tint })
        };
        let lin = [0, 1, 2].map(|i| (srgb_to_linear(c[i]) * k[i].max(0.0)).min(0.9));
        let mut s = presets::WALL_PAINT_MATTE.seed(SEED.wrapping_add(t as u32));
        for i in 0..3 {
            s = s.set_colour(i, lin);
        }
        s.extras(0)
    }

    /// A cube face's tone: the top's ramp (0 to 9) or the cut's (10 to 19),
    /// in patches a few cubes wide, each cube a fine step lighter or darker
    /// than its neighbours (the loam's grain). `(a, b)` the cell across the
    /// face, `side` which face (0 the top, 1 to 4 the cut sides).
    fn tone(a: i32, b: i32, side: u32) -> usize {
        let (u, v) = (a as f32, b as f32);
        let s = SEED ^ (side * 0x101);
        let patch = noise::value2(u / 3.0 + 1.3, v / 3.0 - 2.1, s ^ 0x10a1) * 0.6 + noise::value2(u / 8.0 - 4.7, v / 8.0 + 0.9, s ^ 0x20b2) * 0.4;
        let r = hash3(a, b, side as i32, s ^ 0x30c3);
        if side == 0 {
            // The worn top: dry soil in fine cubes, each its own step lighter
            // or darker than the next (few broad dark areas), none of the
            // ramp's near-black darks.
            return ((patch - 0.5) * 2.5 + 5.3 + (r - 0.5) * 3.6).round().clamp(3.0, 9.0) as usize;
        }
        // The cut's cubes: an even warm-brown grid, each a gentle step
        // lighter or darker than the next, no tan or near-black ones.
        ((patch - 0.5) * 3.0 + 5.0 + (r - 0.5) * 3.4).round().clamp(2.0, 8.0) as usize + 10
    }

    /// A quad `a b c d` (in order round it) facing `n`, wound so its front is
    /// towards `n`.
    fn quad(m: &mut Mesh, q: [[f32; 3]; 4], n: [f32; 3]) {
        let e1 = [q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]];
        let e2 = [q[2][0] - q[0][0], q[2][1] - q[0][1], q[2][2] - q[0][2]];
        let f = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
        let order = if f[0] * n[0] + f[1] * n[1] + f[2] * n[2] < 0.0 { [0, 2, 1, 0, 3, 2] } else { [0, 1, 2, 0, 2, 3] };
        let base = m.vertices.len() as u32;
        for p in q {
            m.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        }
        m.indices.extend(order.map(|i| base + i));
    }

    /// A cube's face bevelled: `c` the middle of the cube's face, `u` and
    /// `v` its edges' directions, `n` its outward normal (unit), `half` half
    /// the cube; the middle [`BEVEL`] in from the edges and `out` proud of the
    /// face's plane, four bevels sloping from it back to the cube's edges,
    /// which stay on the plane, so neighbouring cubes meet without a gap.
    fn bevelled(m: &mut Mesh, c: [f32; 3], u: [f32; 3], v: [f32; 3], n: [f32; 3], half: f32, out: f32) {
        let b = BEVEL * 2.0 * half;
        let i = half - b;
        let p = |a: f32, w: f32, o: f32| [0, 1, 2].map(|k| c[k] + u[k] * a + v[k] * w + n[k] * o);
        let tilt = |e: [f32; 3], s: f32| {
            let t = [0, 1, 2].map(|k| n[k] * b + e[k] * s * out);
            let l = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt().max(1e-9);
            t.map(|x| x / l)
        };
        quad(m, [p(-i, -i, out), p(i, -i, out), p(i, i, out), p(-i, i, out)], n);
        quad(m, [p(i, -i, out), p(half, -half, 0.0), p(half, half, 0.0), p(i, i, out)], tilt(u, 1.0));
        quad(m, [p(-i, i, out), p(-half, half, 0.0), p(-half, -half, 0.0), p(-i, -i, out)], tilt(u, -1.0));
        quad(m, [p(i, i, out), p(half, half, 0.0), p(-half, half, 0.0), p(-i, i, out)], tilt(v, 1.0));
        quad(m, [p(-i, -i, out), p(-half, -half, 0.0), p(half, -half, 0.0), p(i, -i, out)], tilt(v, -1.0));
    }

    /// How proud cube `(a, b)`'s bevelled face on `side` stands (m): the
    /// worn top's cubes (side 0) half as much as the cut's, so the worn soil
    /// lies flat.
    fn proud(a: i32, b: i32, side: u32) -> f32 {
        let k = if side == 0 { 0.5 } else { 1.0 };
        (PROUD[0] + (PROUD[1] - PROUD[0]) * hash3(a, b, side as i32 + 50, SEED)) * CUBE * k
    }

    /// The soil under the sward (its top between the tufts' feet and its
    /// steps): one of the [`SHADE`] bins, so a gap between tufts reads as
    /// the shade at their feet, never as a brown line.
    fn shade(a: i32, b: i32) -> usize {
        SHADE_BIN + usize::from(hash3(a, b, 9, SEED) < 0.5)
    }

    /// The soil laid as the turf's slab: `CELLS` x `CELLS` cubes, `depth`
    /// deep, standing on the floor (y = 0) round the origin, its four cut
    /// sides straight. Its top follows `ground`: each cell `rise` half-cubes
    /// over the set depth (the sward's cushions, the worn soil's raised and
    /// sunken cubes), a step face wherever a cell stands over its neighbour,
    /// the moss specks in their own paint. Every open face is drawn in its
    /// tone (the top's ramp at `top`, the cut's at `tint`); the cut's cubes
    /// and the worn soil's are bevelled ([`bevelled`]), each a little in or
    /// out, so each reads on its own; the top under the sward is flat. The
    /// faces' edges all lie on the cubes' own planes, so nothing shows
    /// between them; nothing under the floor is drawn.
    pub fn slab(depth: usize, tint: [f32; 3], top: [f32; 3], ground: &Ground) -> Vec<Part> {
        let d = depth.clamp(1, 20);
        let n = CELLS as i32;
        let (h, base, hc) = (SIDE * 0.5, d as f32 * CUBE, CUBE * 0.5);
        let mut bins: Vec<Mesh> = (0..SHADE_BIN + SHADE.len()).map(|_| Mesh::default()).collect();
        let at = |i: i32| -h + i as f32 * CUBE;
        let mid = |i: i32| -h + (i as f32 + 0.5) * CUBE;
        let rise = |x: i32, z: i32| ground.rise(x, z);
        let y_of = |r: i32| base + r as f32 * STEP;
        // The top: one face per cell, at its own height; a bevelled cube
        // where the soil is worn bare.
        for z in 0..n {
            for x in 0..n {
                let y = y_of(rise(x, z).unwrap_or(0));
                let worn = ground.bare(x, z);
                let t = if ground.moss(x, z) {
                    MOSS_BIN
                } else if worn {
                    tone(x, z, 0)
                } else {
                    shade(x, z)
                };
                let Some(m) = bins.get_mut(t) else { continue };
                if worn {
                    bevelled(m, [mid(x), y, mid(z)], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], hc, proud(x, z, 0));
                } else {
                    quad(m, [[at(x), y, at(z)], [at(x + 1), y, at(z)], [at(x + 1), y, at(z + 1)], [at(x), y, at(z + 1)]], [0.0, 1.0, 0.0]);
                }
            }
        }
        // The steps: a cell's side over a lower neighbour, from the
        // neighbour's top up to its own, in its top's tone (the worn soil's,
        // or the shade under the sward).
        for z in 0..n {
            for x in 0..n {
                let r = rise(x, z).unwrap_or(0);
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let Some(rn) = rise(x + dx, z + dz) else { continue };
                    if rn >= r {
                        continue;
                    }
                    let (y0, y1) = (y_of(rn), y_of(r));
                    let normal = [dx as f32, 0.0, dz as f32];
                    let q = if dx != 0 {
                        let p = if dx > 0 { at(x + 1) } else { at(x) };
                        let (a0, a1) = (at(z), at(z + 1));
                        [[p, y0, a0], [p, y0, a1], [p, y1, a1], [p, y1, a0]]
                    } else {
                        let p = if dz > 0 { at(z + 1) } else { at(z) };
                        let (a0, a1) = (at(x), at(x + 1));
                        [[a0, y0, p], [a1, y0, p], [a1, y1, p], [a0, y1, p]]
                    };
                    let t = if ground.bare(x, z) { tone(x, z, 0) } else { shade(x, z) };
                    if let Some(m) = bins.get_mut(t) {
                        quad(m, q, normal);
                    }
                }
            }
        }
        // The cut sides: one bevelled cube per row and column, from the
        // floor up (the rim's cells stand at the set depth).
        for (side, (normal, plane)) in [([1.0, 0.0, 0.0], h), ([-1.0, 0.0, 0.0], -h), ([0.0, 0.0, 1.0], h), ([0.0, 0.0, -1.0], -h)].into_iter().enumerate() {
            for k in 0..n {
                for y in 0..d as i32 {
                    let yc = (y as f32 + 0.5) * CUBE;
                    let (c, u) = if normal[0] != 0.0 { ([plane, yc, mid(k)], [0.0, 0.0, 1.0]) } else { ([mid(k), yc, plane], [1.0, 0.0, 0.0]) };
                    if let Some(m) = bins.get_mut(tone(k, y, side as u32 + 1)) {
                        bevelled(m, c, u, [0.0, 1.0, 0.0], normal, hc, proud(k, y, side as u32 + 1));
                    }
                }
            }
        }
        bins.into_iter().enumerate().filter(|(_, m)| !m.indices.is_empty()).map(|(t, m)| Part::surfaced(m, paint(t, tint, top))).collect()
    }

    /// The short grass's Voxel recipe as the turf lays it: the part's own
    /// list ([`crate::wrapped::short_grass_recipe`], column 82) with the
    /// turf's scale and tint set over it: the soil's cube as its voxel,
    /// columns about two and a half cubes (laid [`EVEN`]), a column a cube
    /// wide, denser for the
    /// smaller cube, the greens one olive hue that varies mostly in lightness
    /// (clump to clump and blade to blade), deep shade at the columns' feet.
    pub fn grass_recipe() -> Vec<(&'static str, ParamValue)> {
        use ParamValue::{Color, F32};
        let laid: [(&'static str, ParamValue); 17] = [
            ("material.grass.voxel", F32(CUBE)),
            ("material.grass.lawn.height", F32(0.065)),
            ("material.grass.lawn.height_var", F32(0.55)),
            ("material.grass.lawn.width", F32(CUBE)),
            ("material.grass.lawn.density", F32(520.0)),
            ("material.grass.lawn.root", Color([0.11, 0.138, 0.02])),
            ("material.grass.lawn.tip", Color([0.265, 0.313, 0.05])),
            ("material.grass.lawn.dry", Color([0.36, 0.4, 0.06])),
            ("material.grass.lawn.dryness", F32(0.03)),
            ("material.grass.lawn.soil", Color([0.03, 0.05, 0.007])),
            ("material.grass.lawn.variation", F32(0.3)),
            ("material.grass.lawn.patch_light", F32(1.0)),
            ("material.grass.lawn.patch_sat", F32(0.1)),
            ("material.grass.lawn.patch_hue", F32(0.0)),
            ("material.grass.lawn.clump_tone", F32(1.0)),
            ("material.grass.lawn.root_dark", F32(0.3)),
            ("material.grass.ao", F32(0.5)),
        ];
        let mut r = crate::wrapped::short_grass_recipe(super::VOXEL);
        for (name, v) in laid {
            match r.iter_mut().find(|(n, _)| *n == name) {
                Some(slot) => slot.1 = v,
                None => r.push((name, v)),
            }
        }
        r
    }

    /// The world heights (m) the grass's height light ([`RISE`]) runs
    /// between over a slab `depth` cubes deep laid by `lay`: from half a
    /// cube under the set depth (a hollow's low tips and the rim's tufts hung
    /// over the cut darker than the clumps) to a clump's middle on a
    /// cushion's top.
    pub fn rise_band(depth: usize, lay: Lay) -> [f32; 2] {
        let base = depth.clamp(1, 20) as f32 * CUBE;
        [base, base + lay.swell.max(0.0) * 0.8 + CUBE * 2.5]
    }

    /// How far the grass's patch reaches each way from the centre (m): the
    /// slab's top and the ring of one cube round it, where the rim's tufts
    /// hang over the cut.
    pub fn grass_half() -> f32 {
        GRASS_CELLS as f32 * CUBE * 0.5
    }

    /// The soil's top over each cell of the slab (`CELLS` x `CELLS`, row by
    /// row from the -x, -z corner, x fastest): the height (m) of the highest
    /// upward face whose middle lies over the cell (the floor where none
    /// does).
    pub fn tops(parts: &[Part]) -> Vec<f32> {
        let mut top = vec![0.0_f32; CELLS * CELLS];
        let half = SIDE * 0.5;
        for p in parts {
            let v = &p.mesh.vertices;
            for t in p.mesh.indices.as_chunks::<3>().0 {
                let (Some(a), Some(b), Some(c)) = (v.get(t[0] as usize), v.get(t[1] as usize), v.get(t[2] as usize)) else { continue };
                // An upward face: level, its normal up.
                if a[4] < 0.9 || (a[1] - b[1]).abs() > 1e-4 || (a[1] - c[1]).abs() > 1e-4 {
                    continue;
                }
                // Every cell whose middle the face covers (a face may span
                // several cells).
                let cell = |v: f32| ((v + half) / CUBE).floor().clamp(0.0, CELLS as f32 - 1.0) as usize;
                let (i0, i1) = (cell(a[0].min(b[0]).min(c[0])), cell(a[0].max(b[0]).max(c[0])));
                let (j0, j1) = (cell(a[2].min(b[2]).min(c[2])), cell(a[2].max(b[2]).max(c[2])));
                for j in j0..=j1 {
                    for i in i0..=i1 {
                        let p = [-half + (i as f32 + 0.5) * CUBE, -half + (j as f32 + 0.5) * CUBE];
                        if covers([a[0], a[2]], [b[0], b[2]], [c[0], c[2]], p)
                            && let Some(s) = top.get_mut(j * CELLS + i)
                        {
                            *s = s.max(a[1]);
                        }
                    }
                }
            }
        }
        top
    }

    /// Whether the triangle `a`, `b`, `c` (plan x, z) covers point `p` (its
    /// edges included).
    fn covers(a: [f32; 2], b: [f32; 2], c: [f32; 2], p: [f32; 2]) -> bool {
        let side = |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
        let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
        let neg = d1 < -1e-7 || d2 < -1e-7 || d3 < -1e-7;
        let pos = d1 > 1e-7 || d2 > 1e-7 || d3 > 1e-7;
        !(neg && pos)
    }

    /// How much wider than the patch the composer's field is: the turf goes
    /// on past the cut, so copies just outside it reach in, and a dozen
    /// copies on the patch alone would lie wherever their few draws fell.
    pub const FIELD: f32 = 4.0;

    /// The short grass's copies the composer lays (its link's density and
    /// scale) over the field round the patch, relative to the patch's centre:
    /// those whose sward reaches the patch (`reach` m past its edge).
    pub fn tufts(reach: f32) -> Vec<Instance> {
        let side = SIDE * FIELD;
        let ground = geo::height_grid([side, side], (CELLS as f32 * FIELD) as u32, |_, _| 0.0);
        let opts = Options { seed: SCATTER_SEED, water_level: None, max_instances: 4096 };
        let a = assemble(&crate::blocks_table::GRAPH, super::MIX, Output::Mesh(ground), &mut |_| None, &opts);
        let edge = SIDE * 0.5 + reach.max(0.0);
        a.instances.into_iter().filter(|i| i.block == super::GRASS && i.position[0].abs() < edge && i.position[2].abs() < edge).collect()
    }

    /// How the grass is laid over the soil.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Lay {
        /// The sward's reach round one copy (m): neighbouring copies'
        /// reaches add up into one connected sward.
        pub radius: f32,
        /// How much of the ground is worn bare: twelve times it is the
        /// number of worn patches (the main one and the strips), spread over
        /// the whole top (0..1).
        pub wear: f32,
        /// How deep the columns are set into the soil (m): only their tips
        /// show.
        pub sink: f32,
        /// How high the sward swells into low mounds round the larger
        /// copies (m; never more than `sink`, so no column leaves the soil).
        pub mound: f32,
        /// The worn strips' length (m); each is a quarter to under half as
        /// wide.
        pub patch: f32,
        /// How high the sward's cushions rise (m): rounded mounds at the
        /// right, the back and in front of the middle of the reference view,
        /// gentle rolls between, in half-cube steps, easing off before the
        /// cut.
        pub swell: f32,
        /// How much of the rim has tufts hanging over the cut, half a cube
        /// to two cubes down its side, in runs with gaps where the wall's top
        /// edge shows (0..1).
        pub drape: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { radius: 0.6, wear: 0.75, sink: 0.014, mound: 0.014, patch: 0.42, swell: 0.0825, drape: 0.65 }
        }
    }

    /// A worn bare strip: its middle (plan x, z, m), half its length and
    /// width (m), the way it runs (radians from +x) and its own number (its
    /// ragged edge's seed).
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Spot {
        pub centre: [f32; 2],
        pub half: [f32; 2],
        pub angle: f32,
        pub id: u32,
    }

    /// How thick the copies' sward is at (`x`, `z`): each copy within
    /// `radius` adds its falling weight.
    fn thickness(x: f32, z: f32, tufts: &[Instance], radius: f32) -> f32 {
        tufts
            .iter()
            .map(|t| {
                let d = ((x - t.position[0]).powi(2) + (z - t.position[2]).powi(2)).sqrt() / radius;
                if d < 1.0 { (1.0 - d * d).powi(2) } else { 0.0 }
            })
            .sum()
    }

    /// The sward's cushions: each one's middle (plan x, z, m), reach (m)
    /// and height against the lay's `swell`: as the reference view shows
    /// them, the largest at its right behind the main worn patch, one at its
    /// back, one in front of the middle, one at the left and a lower one at
    /// the back-left, with hollows between.
    pub const CUSHIONS: [([f32; 2], f32, f32); 5] =
        [([0.34, -0.38], 0.38, 1.0), ([-0.22, -0.58], 0.34, 0.9), ([0.22, 0.3], 0.28, 0.65), ([-0.58, 0.4], 0.3, 0.7), ([-0.62, -0.42], 0.26, 0.55)];

    /// The main worn patch, as the reference view shows it, front-centre
    /// right: its middle (plan x, z, m), half its length and width (m) and
    /// the way it runs (radians from +x); the other strips are laid round it.
    pub const OPEN: ([f32; 2], [f32; 2], f32) = ([0.44, 0.0], [0.245, 0.165], 0.12);

    /// The ground's swell at (`x`, `z`) (m, before it is rounded to
    /// half-cubes): the rounded cushions ([`CUSHIONS`]) and a gentle roll of
    /// noise between them, easing to nothing over the last four cubes before
    /// the cut so the slab's sides stay straight.
    pub fn swell_at(x: f32, z: f32, lay: Lay) -> f32 {
        let mut s = 0.0_f32;
        for (c, reach, k) in CUSHIONS {
            let d = ((x - c[0]).powi(2) + (z - c[1]).powi(2)).sqrt() / reach;
            if d < 1.0 {
                s = s.max(k * (1.0 - d * d).powf(1.5));
            }
        }
        let n = noise::value2(x * 1.3 + 4.1, z * 1.3 - 2.6, 0x7475_726d);
        s = s.max(((n - 0.55) / 0.3).clamp(0.0, 1.0) * 0.35);
        let rim = ((SIDE * 0.5 - x.abs().max(z.abs())) / (CUBE * 4.0)).clamp(0.0, 1.0);
        s * rim * lay.swell.max(0.0)
    }

    /// The worn patches: `wear` x 12 of them, the first the main open patch
    /// ([`OPEN`], its size against `patch`'s 0.42 m), the others strips each
    /// about `patch` long and a third to under half as wide, running along,
    /// across or diagonally, spread over the whole top with sward between
    /// them: from a jittered grid of places off the cushions, the first where
    /// the composer's copies left the sward thinnest, each next the place
    /// farthest from the patches already worn, a strip only where it stays
    /// clear of them all.
    pub fn spots(tufts: &[Instance], lay: Lay) -> Vec<Spot> {
        const K: i32 = 13;
        let count = (lay.wear.clamp(0.0, 1.0) * 12.0).round() as usize;
        let size = lay.patch.clamp(0.05, SIDE * 0.6);
        let r = lay.radius.max(0.05);
        let margin = size * 0.25 + CUBE * 4.0;
        let span = (SIDE - 2.0 * margin).max(CUBE);
        let high = lay.swell.max(1e-3);
        let mut places: Vec<([f32; 2], f32, u32)> = Vec::new();
        for b in 0..K {
            for a in 0..K {
                let jx = hash3(a, b, 11, SCATTER_SEED) - 0.5;
                let jz = hash3(a, b, 12, SCATTER_SEED) - 0.5;
                let x = -SIDE * 0.5 + margin + (a as f32 + 0.5 + jx * 0.9) / K as f32 * span;
                let z = -SIDE * 0.5 + margin + (b as f32 + 0.5 + jz * 0.9) / K as f32 * span;
                if swell_at(x, z, lay) < 0.3 * high {
                    places.push(([x, z], thickness(x, z, tufts, r), (b * K + a) as u32));
                }
            }
        }
        let strip = |c: [f32; 2], id: u32| {
            let len = size * 0.5 * (0.6 + 0.5 * hash3(id as i32, 0, 21, SCATTER_SEED));
            let wide = len * (0.3 + 0.18 * hash3(id as i32, 1, 21, SCATTER_SEED));
            // Along, across, or one of the diagonals, a little off true.
            let way = (hash3(id as i32, 2, 21, SCATTER_SEED) * 4.0).floor().min(3.0);
            let angle = way * std::f32::consts::FRAC_PI_4 + (hash3(id as i32, 3, 21, SCATTER_SEED) - 0.5) * 0.4;
            Spot { centre: c, half: [len, wide], angle, id }
        };
        // How far apart two strips' edges lie along the line between their
        // middles (each strip's reach that way, as an ellipse's).
        let reach = |s: &Spot, dx: f32, dz: f32| {
            let (c, n) = (s.angle.cos(), s.angle.sin());
            let (u, v) = (dx * c + dz * n, -dx * n + dz * c);
            let l = (u * u + v * v).sqrt().max(1e-6);
            let (cu, cv) = (u / l, v / l);
            s.half[0] * s.half[1] / ((s.half[1] * cu).powi(2) + (s.half[0] * cv).powi(2)).sqrt().max(1e-6)
        };
        let gap = |a: &Spot, b: &Spot| {
            let (dx, dz) = (b.centre[0] - a.centre[0], b.centre[1] - a.centre[1]);
            (dx * dx + dz * dz).sqrt() - reach(a, dx, dz) - reach(b, dx, dz)
        };
        let mut out: Vec<Spot> = Vec::new();
        if count > 0 {
            let k = size / 0.42;
            out.push(Spot { centre: OPEN.0, half: [OPEN.1[0] * k, OPEN.1[1] * k], angle: OPEN.2, id: K as u32 * K as u32 });
        }
        while out.len() < count && !places.is_empty() {
            // The farthest from the worn, then the thinnest sward.
            let pick = places
                .iter()
                .enumerate()
                .map(|(k, (c, thick, id))| {
                    let s = strip(*c, *id);
                    let far = out.iter().map(|o| gap(o, &s)).fold(SIDE, f32::min);
                    (k, far - 0.02 * thick)
                })
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
            let Some((k, _)) = pick else { break };
            let (c, _, id) = places.swap_remove(k);
            let s = strip(c, id);
            if out.iter().all(|o| gap(o, &s) >= CUBE * 4.0) {
                out.push(s);
            }
        }
        out
    }

    /// How far (`x`, `z`) lies inside the nearest worn strip, and which
    /// strip that is: below zero inside (a rounded strip with a ragged edge a
    /// cube or two deep), above it outside.
    fn worn(x: f32, z: f32, spots: &[Spot]) -> (f32, usize) {
        spots
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let (dx, dz) = (x - s.centre[0], z - s.centre[1]);
                let (c, n) = (s.angle.cos(), s.angle.sin());
                let (u, v) = ((dx * c + dz * n) / s.half[0], (-dx * n + dz * c) / s.half[1]);
                let d = (u.abs().powf(2.5) + v.abs().powf(2.5)).powf(0.4);
                let ragged = (noise::value2(x * 18.0 + s.id as f32 * 3.7, z * 18.0 - s.id as f32 * 1.9, 0x7475_7269) - 0.5) * 0.45;
                (d - (1.0 + ragged), k)
            })
            .fold((f32::MAX, 0), |a, b| if b.0 < a.0 { b } else { a })
    }

    /// The turf's ground, cell by cell over the slab (row by row from the
    /// -x, -z corner, x fastest).
    #[derive(Debug, Clone, PartialEq)]
    pub struct Ground {
        /// Each cell's top over the set depth, in half-cubes: the broad
        /// swells, and on the worn soil a few cubes raised or sunk.
        pub rise: Vec<i32>,
        /// The worn cells with a speck of moss.
        pub moss: Vec<bool>,
        /// Where the sward grows and how far its columns rise there against
        /// the cell's top (m, whole half-cubes, as the grass's columns grow;
        /// `None` for worn bare soil).
        pub sward: Vec<Option<f32>>,
    }

    impl Ground {
        /// Cell (`x`, `z`)'s rise (`None` off the slab).
        pub fn rise(&self, x: i32, z: i32) -> Option<i32> {
            let n = CELLS as i32;
            if x < 0 || z < 0 || x >= n || z >= n {
                return None;
            }
            self.rise.get((z * n + x) as usize).copied()
        }

        /// Whether cell (`x`, `z`) is worn bare.
        pub fn bare(&self, x: i32, z: i32) -> bool {
            let n = CELLS as i32;
            x >= 0 && z >= 0 && x < n && z < n && self.sward.get((z * n + x) as usize).is_some_and(Option::is_none)
        }

        /// Whether cell (`x`, `z`) has a speck of moss.
        pub fn moss(&self, x: i32, z: i32) -> bool {
            let n = CELLS as i32;
            x >= 0 && z >= 0 && x < n && z < n && self.moss.get((z * n + x) as usize).copied().unwrap_or(false)
        }
    }

    /// The sward's clumps at cell (`i`, `j`), in half-cube steps against the
    /// set sink: each clump a low rounded cushion of even columns, its middle
    /// a step up (their feet at the soil's top), falling away a step at a
    /// time to its rim two steps down, so short tips ring the taller middle
    /// and the clumps meet in shallow hollows (clumps a handful of cubes
    /// across, one round a jittered point every five cells).
    fn clump(i: i32, j: i32) -> i32 {
        const S: i32 = 5;
        let (gi, gj) = (i.div_euclid(S), j.div_euclid(S));
        let mut best = f32::MAX;
        for b in gj - 1..=gj + 1 {
            for a in gi - 1..=gi + 1 {
                let cx = (a as f32 + 0.5 + (hash3(a, b, 61, SCATTER_SEED) - 0.5) * 0.8) * S as f32;
                let cz = (b as f32 + 0.5 + (hash3(a, b, 62, SCATTER_SEED) - 0.5) * 0.8) * S as f32;
                let reach = 2.2 + 1.4 * hash3(a, b, 63, SCATTER_SEED);
                let d = ((i as f32 + 0.5 - cx).powi(2) + (j as f32 + 0.5 - cz).powi(2)).sqrt() / reach;
                best = best.min(d);
            }
        }
        // A rounded dome: 1 - 3.5 d², in whole steps, never under the
        // hollows' two steps down.
        ((1.0 - 3.5 * best * best).round() as i32).max(-2)
    }

    /// The turf's ground laid by `lay`: the composer's copies of the short
    /// grass ([`tufts`]) say where the sward grows and swells, the worn
    /// strips ([`spots`]) where it is worn open.
    pub fn ground(lay: Lay) -> Ground {
        let tufts = tufts(lay.radius);
        let spots = spots(&tufts, lay);
        let half = SIDE * 0.5;
        let r = lay.radius.max(0.05);
        let lo = tufts.iter().map(|t| t.scale).fold(1.0_f32, f32::min);
        let n = CELLS;
        let mut g = Ground { rise: vec![0; n * n], moss: vec![false; n * n], sward: vec![None; n * n] };
        let centre = |k: usize| (-half + ((k % n) as f32 + 0.5) * CUBE, -half + ((k / n) as f32 + 0.5) * CUBE);
        // Each cell's swell (none on the rim) and how far inside its nearest
        // worn patch it lies.
        let cells: Vec<(i32, f32, usize)> = (0..n * n)
            .map(|k| {
                let (i, j) = (k % n, k / n);
                let (x, z) = centre(k);
                let rim = i == 0 || j == 0 || i + 1 == n || j + 1 == n;
                let swell = if rim { 0 } else { (swell_at(x, z, lay) / STEP).round() as i32 };
                let (w, s) = worn(x, z, &spots);
                (swell, w, s)
            })
            .collect();
        // A worn patch lies flat at its lowest cell's height, never
        // terraced, and the ground round it eases back up to its own swell a
        // half-cube every two cells under the sward, so no patch sits in a
        // pit with soil walls.
        let mut floor = vec![i32::MAX; spots.len()];
        for (swell, w, s) in &cells {
            if *w < 0.0
                && let Some(f) = floor.get_mut(*s)
            {
                *f = (*f).min(*swell);
            }
        }
        let mut cap: Vec<f32> = cells.iter().map(|(_, w, s)| if *w < 0.0 { floor.get(*s).map_or(f32::MAX, |f| *f as f32) } else { f32::MAX }).collect();
        for k in 0..n * n {
            let (i, j) = (k % n, k / n);
            let near = [(i > 0).then(|| k - 1), (j > 0).then(|| k - n)];
            let c = near.into_iter().flatten().filter_map(|m| cap.get(m).copied()).fold(cap.get(k).copied().unwrap_or(f32::MAX), |c, m| c.min(m + 0.5));
            if let Some(v) = cap.get_mut(k) {
                *v = c;
            }
        }
        for k in (0..n * n).rev() {
            let (i, j) = (k % n, k / n);
            let near = [(i + 1 < n).then(|| k + 1), (j + 1 < n).then(|| k + n)];
            let c = near.into_iter().flatten().filter_map(|m| cap.get(m).copied()).fold(cap.get(k).copied().unwrap_or(f32::MAX), |c, m| c.min(m + 0.5));
            if let Some(v) = cap.get_mut(k) {
                *v = c;
            }
        }
        for k in 0..n * n {
            let (i, j) = (k % n, k / n);
            let (x, z) = centre(k);
            let (swell, w, _) = cells.get(k).copied().unwrap_or((0, 1.0, 0));
            let level = cap.get(k).map_or(swell, |c| if *c < swell as f32 { c.floor() as i32 } else { swell });
            // (In from the cut the ground rises at most half a cube every two
            // cells, so no cube-high step shows behind the rim's row.)
            let e = i.min(j).min(n - 1 - i).min(n - 1 - j) as i32;
            let level = level.min(e / 2);
            let step = STEP;
            if w < 0.0 {
                // Worn soil: open and flat at the patch's level, specks of
                // moss.
                g.rise[k] = level;
                g.moss[k] = hash3(i as i32, j as i32, 32, SCATTER_SEED) < 0.05;
                continue;
            }
            g.rise[k] = level;
            let mut lift = 0.0_f32;
            for t in &tufts {
                let d = ((x - t.position[0]).powi(2) + (z - t.position[2]).powi(2)).sqrt() / r;
                if d < 0.55 {
                    // The larger copies swell into a low mound.
                    let big = ((t.scale - lo) / (1.0 - lo).max(1e-3)).clamp(0.0, 1.0);
                    lift = lift.max(big * (1.0 - d / 0.55));
                }
            }
            // A worn strip's margin: low stragglers, a cube under the sward,
            // and half a cube a little further out.
            let edge = if w < 0.3 {
                -2.0 * step
            } else if w < 0.6 {
                -step
            } else {
                0.0
            };
            let mound = (lift * lay.mound.clamp(0.0, lay.sink.max(0.0)) / step).round() * step;
            // (The sward runs on to the cut at its own height: no lower row
            // along the rim, so no straight trench behind the drape.)
            g.sward[k] = Some(edge + clump(i as i32, j as i32) as f32 * step + mound);
        }
        g
    }

    /// The sward over every cell of the slab (row by row from the -x, -z
    /// corner, x fastest): `None` for worn bare soil, else how far its
    /// columns rise against the cell's top.
    pub fn sward_map(lay: Lay) -> Vec<Option<f32>> {
        ground(lay).sward
    }

    /// The grass's ground as a height grid for evani-grass (`n` x `n`
    /// samples over [`grass_half`] each way, row by row from the -x, -z
    /// corner, x fastest; world y, m): over the slab every sample the height
    /// its cell's columns stand at, so a column (which stands in the middle
    /// of its cell) rises from its own cell's soil, set `sink` into it and
    /// lifted by the sward's swells, never over the soil's top; under the
    /// floor ([`BURY`]) where the soil is bare. On the ring round the slab,
    /// in runs along the rim (`drape` of it, beside the sward), the columns
    /// hang half a cube to two cubes down the cut, tuft by tuft, so the
    /// rim's tufts lip over the edge, irregular and never taller than the
    /// rim's own tuft; elsewhere there, buried, and the wall's top edge
    /// shows. With `n` = 2 x
    /// [`GRASS_CELLS`] + 1 (129) the samples fall on the cells' middles and
    /// edges, so no column stands between two cells' heights. `tops` from
    /// [`tops`].
    pub fn grass_ground(tops: &[f32], n: usize, lay: Lay) -> Vec<f32> {
        let map = sward_map(lay);
        let (c, g) = (CELLS as i32, GRASS_CELLS as i32);
        let cells: Vec<f32> = (0..GRASS_CELLS * GRASS_CELLS)
            .map(|k| {
                let (gi, gj) = (k as i32 % g, k as i32 / g);
                let (i, j) = (gi - 1, gj - 1);
                let (ci, cj) = (i.clamp(0, c - 1), j.clamp(0, c - 1));
                let at = (cj * c + ci) as usize;
                let top = tops.get(at).copied().unwrap_or(0.0);
                let up = map.get(at).copied().flatten();
                if ci == i && cj == j {
                    // Never over the soil's top: a column stands in it.
                    return up.map_or(BURY, |up| (top - lay.sink + up).min(top));
                }
                // The ring: a corner, or beside bare soil, stays bare.
                if (ci != i && cj != j) || up.is_none() {
                    return BURY;
                }
                // Runs along the rim, side by side.
                let (along, side) = if ci != i { (j, if i < 0 { 0 } else { 1 }) } else { (i, if j < 0 { 2 } else { 3 }) };
                let run = noise::value2(along as f32 * 0.3 + side as f32 * 7.7, side as f32 * 3.1, 0x7475_7264) * 0.8 + hash3(along, side, 41, SCATTER_SEED) * 0.2;
                if run > lay.drape.clamp(0.0, 1.0) {
                    return BURY;
                }
                // (Hung half a cube to two cubes down the cut, most about a
                // cube, a tuft to the next; never taller than the rim's own
                // tuft behind it, and where that stands too low to hang from,
                // none: the wall's top edge shows.)
                let h = hash3(along, side, 42, SCATTER_SEED);
                let drop = if h < 0.2 {
                    1.0
                } else if h < 0.6 {
                    2.0
                } else if h < 0.85 {
                    3.0
                } else {
                    4.0
                };
                let rim = up.map_or(BURY, |up| (top - lay.sink + up).min(top));
                let y = (top - drop * STEP).min(rim);
                if y < top - 4.0 * STEP - 1e-5 { BURY } else { y }
            })
            .collect();
        let n = n.clamp(2, 129);
        let mut out = Vec::with_capacity(n * n);
        for r in 0..n {
            for col in 0..n {
                let cell = |t: usize| ((t as f32 / (n - 1) as f32 * GRASS_CELLS as f32).floor() as usize).min(GRASS_CELLS - 1);
                out.push(cells.get(cell(r) * GRASS_CELLS + cell(col)).copied().unwrap_or(BURY));
            }
        }
        out
    }

    /// The worn bare openings in the sward: each one's size in cells (four
    /// cells or more; the tiny gaps left out), largest first.
    pub fn openings(lay: Lay) -> Vec<usize> {
        let bare: Vec<bool> = sward_map(lay).iter().map(Option::is_none).collect();
        let mut seen = vec![false; bare.len()];
        let mut sizes = Vec::new();
        for start in 0..bare.len() {
            if !bare[start] || seen[start] {
                continue;
            }
            let (mut stack, mut n) = (vec![start], 0);
            seen[start] = true;
            while let Some(k) = stack.pop() {
                n += 1;
                let (i, j) = (k % CELLS, k / CELLS);
                let next = [(i > 0).then(|| k - 1), (i + 1 < CELLS).then(|| k + 1), (j > 0).then(|| k - CELLS), (j + 1 < CELLS).then(|| k + CELLS)];
                for m in next.into_iter().flatten() {
                    if bare[m] && !seen[m] {
                        seen[m] = true;
                        stack.push(m);
                    }
                }
            }
            if n >= 4 {
                sizes.push(n);
            }
        }
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        sizes
    }

    /// The share of the slab's cells the sward covers.
    pub fn cover(lay: Lay) -> f32 {
        let n = sward_map(lay).iter().filter(|s| s.is_some()).count();
        n as f32 / (CELLS * CELLS) as f32
    }
}

/// Turf in the photoreal style.
pub mod photoreal {
    use evani_procedural::compose::{Instance, Options, assemble};
    use evani_procedural::geo::{self, MeshBuilder, smooth_normals};
    use evani_procedural::{Output, Part, noise};

    /// The patch's side (m) by default.
    pub const SIDE: f32 = 2.7;
    /// Grid cells along each side of the slab's top: 1.7 cm each at the
    /// default side.
    pub const CELLS: usize = 160;
    /// Rows down each cut side.
    pub const ROWS: usize = 4;
    /// How high the slab's top stands over the floor at the sward's base
    /// (m) by default.
    pub const DEPTH: f32 = 0.045;
    /// The composer's seed for the grass's copies.
    pub const SCATTER_SEED: u32 = 88;
    /// The slab's own noise seed.
    pub const SEED: u32 = 0x7475_7266;
    /// Where the grass is set outside the sward (m below the floor): under
    /// the slab and the floor, never seen, and the grass module's flat
    /// carpet (drawn at a patch's lowest point) with it.
    pub const BURY: f32 = -1.0;
    /// How far under the soil's top the blades' feet stand (m): rooted in
    /// it, never floating.
    pub const ROOT: f32 = 0.004;
    /// How much wider than the patch the composer's field is: the turf goes
    /// on past the cut, so copies just outside it reach in.
    pub const FIELD: f32 = 3.0;

    /// How the grass is laid over the soil.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Lay {
        /// The patch's side (m).
        pub side: f32,
        /// How high the slab's top stands over the floor at the sward's
        /// base (m): its cut sides.
        pub depth: f32,
        /// The sward's reach round one copy (m): neighbouring copies'
        /// reaches add up into one connected sward.
        pub radius: f32,
        /// How much of the ground is worn bare: higher opens more and larger
        /// patches (0..1).
        pub wear: f32,
        /// The worn patches' size (m).
        pub patch: f32,
        /// How far a worn patch lies under the sward's base (m).
        pub hollow: f32,
        /// How high the sward swells into a hummock round a larger copy (m).
        pub mound: f32,
        /// The low swells of the whole patch (m, up and down).
        pub swell: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { side: SIDE, depth: DEPTH, radius: 0.5, wear: 0.5, patch: 0.25, hollow: 0.011, mound: 0.063, swell: 0.016 }
        }
    }

    /// The short grass's copies the composer lays (its link's density and
    /// scale) over the field round the patch, relative to the patch's centre:
    /// those whose sward reaches a patch `side` across (`reach` m past its
    /// edge).
    pub fn tufts(side: f32, reach: f32) -> Vec<Instance> {
        let patch = side.max(0.1);
        let side = patch * FIELD;
        let ground = geo::height_grid([side, side], 32, |_, _| 0.0);
        let opts = Options { seed: SCATTER_SEED, water_level: None, max_instances: 4096 };
        let a = assemble(&crate::blocks_table::GRAPH, super::MIX, Output::Mesh(ground), &mut |_| None, &opts);
        let edge = patch * 0.5 + reach.max(0.0);
        a.instances.into_iter().filter(|i| i.block == super::GRASS && i.position[0].abs() < edge && i.position[2].abs() < edge).collect()
    }

    /// The turf at plan point (x, z): how worn bare it is (0 sward, 1 bare
    /// soil; the sward grows where it is under a half) and the soil's top
    /// there (m over the floor).
    pub fn at(x: f32, z: f32, tufts: &[Instance], lay: Lay) -> (f32, f32) {
        let r = lay.radius.max(0.05);
        let (mut field, mut hump) = (0.0_f32, 0.0_f32);
        for t in tufts {
            let d2 = ((x - t.position[0]).powi(2) + (z - t.position[2]).powi(2)) / (r * r);
            if d2 < 1.0 {
                let w = 1.0 - d2;
                field += w * w;
            }
            // A hummock round the larger copies, half the sward's reach.
            let big = ((t.scale - 0.8) / 0.2).clamp(0.0, 1.0);
            let h2 = d2 * 4.0;
            if h2 < 1.0 {
                let w = 1.0 - h2;
                hump += big * w * w;
            }
        }
        // Worn openings: where the copies' sward is thin, in patches about
        // `patch` across, their edges ragged at a few centimetres.
        let swell = 0.75 + 0.5 * noise::value2(x * 0.9 + 3.1, z * 0.9 - 1.7, SEED);
        let thick = (field * swell / 1.5).clamp(0.0, 1.0);
        let fr = 1.0 / lay.patch.max(0.05);
        let worn = noise::value2(x * fr - 5.3, z * fr + 2.9, SEED ^ 1) * 0.72
            + noise::value2(x * fr * 2.7 + 1.3, z * fr * 2.7 - 7.1, SEED ^ 2) * 0.2
            + noise::value2(x * 28.0, z * 28.0, SEED ^ 3) * 0.08;
        // Where no copy reaches the sward is thinnest and wears most easily,
        // but it still only opens in the worn patches (never a straight bare
        // strip along the cut where the copies happened to fall short).
        let open = 1.0 - lay.wear.clamp(0.0, 1.0) * (0.75 - 0.45 * thick);
        let bare = noise::smoothstep(open - 0.035, open + 0.035, worn);
        // The ground: low swells over the patch, the sward's hummocks, and a
        // worn patch a little lower with a crumbled floor.
        let swells = lay.swell * noise::fbm(x * 1.3 + 0.7, z * 1.3 - 2.2, SEED ^ 4, 3, 2.0, 0.5);
        let mound = lay.mound * hump.min(1.2) / 1.2;
        let crumbs = 0.0025 * noise::fbm(x * 22.0, z * 22.0, SEED ^ 5, 2, 2.1, 0.5);
        let top = lay.depth + swells + (1.0 - bare) * mound - bare * (lay.hollow - crumbs);
        (bare, top.max(0.008))
    }

    /// The soil laid: a square slab of the folded loam, `SIDE` across, its
    /// centre over the origin, standing on the floor (y = 0) with its top
    /// shaped by [`at`] and its four cut sides crumbled a little.
    pub fn soil(lay: Lay) -> Vec<Part> {
        let tufts = tufts(lay.side, lay.radius);
        let side = lay.side.max(0.1);
        let n = CELLS;
        let row = n + 1;
        let half = side * 0.5;
        let pos = |k: usize| -half + side * k as f32 / n as f32;
        let mut tops = vec![0.0_f32; row * row];
        for j in 0..row {
            for i in 0..row {
                tops[j * row + i] = at(pos(i), pos(j), &tufts, lay).1;
            }
        }
        // The top.
        let mut b = MeshBuilder::new();
        for j in 0..row {
            for i in 0..row {
                b.vertex([pos(i), tops[j * row + i], pos(j)], [0.0, 1.0, 0.0]);
            }
        }
        for j in 0..n {
            for i in 0..n {
                let a = (j * row + i) as u32;
                let r = row as u32;
                b.quad(a, a + r, a + r + 1, a + 1);
            }
        }
        let mut top = b.finish();
        smooth_normals(&mut top);
        // The cut sides: from the top's edge down to the floor, each row
        // pushed in or out a few millimetres (crumbs and roots in the cut).
        let mut s = MeshBuilder::new();
        let outs: [[f32; 3]; 4] = [[0.0, 0.0, -1.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        for (side, out) in outs.iter().enumerate() {
            let first = s.mesh.vertices.len() as u32;
            for k in 0..row {
                let (i, j) = match side {
                    0 => (k, 0),
                    1 => (k, n),
                    2 => (0, k),
                    _ => (n, k),
                };
                let (x, z) = (pos(i), pos(j));
                let y0 = tops[j * row + i];
                for r in 0..=ROWS {
                    let t = r as f32 / ROWS as f32;
                    let y = y0 * (1.0 - t);
                    // The top row stays on the top's edge; the rest crumble.
                    let push = if r == 0 { 0.0 } else { 0.003 * noise::fbm(x * 31.0 + z * 31.0, y * 90.0, SEED ^ 6, 2, 2.0, 0.5) };
                    s.vertex([x + out[0] * push, y, z + out[2] * push], *out);
                }
            }
            let col = (ROWS + 1) as u32;
            for k in 0..n as u32 {
                for r in 0..ROWS as u32 {
                    let a = first + k * col + r;
                    let c = first + (k + 1) * col + r;
                    // Counter-clockwise seen from outside: a quad whose
                    // turn faces in is laid the other way round.
                    let v = |i: u32| s.mesh.vertices.get(i as usize).map_or([0.0; 3], |p| [p[0], p[1], p[2]]);
                    let (pa, pb, pc) = (v(a), v(a + 1), v(c + 1));
                    let (e1, e2) = ([pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]], [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]]);
                    let turn = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
                    if turn[0] * out[0] + turn[2] * out[2] >= 0.0 {
                        s.quad(a, a + 1, c + 1, c);
                    } else {
                        s.quad(a, c, c + 1, a + 1);
                    }
                }
            }
        }
        let mut sides = s.finish();
        smooth_normals(&mut sides);
        let paint = crate::linked::surface(super::SOIL, super::PHOTOREAL).unwrap_or_else(crate::soil::ground);
        let mut mesh = top;
        let base = mesh.vertices.len() as u32;
        mesh.vertices.extend(sides.vertices);
        mesh.indices.extend(sides.indices.iter().map(|i| i + base));
        vec![Part::surfaced(mesh, paint)]
    }

    /// The grass's ground over the patch as a height grid for evani-grass
    /// (`n` x `n` samples over the patch's square, row by row from the -x,
    /// -z corner, x fastest; world y, m): the soil's top, the blades' feet
    /// [`ROOT`] into it, where the sward grows; under the floor ([`BURY`])
    /// where the soil is worn bare.
    pub fn grass_ground(n: usize, lay: Lay) -> Vec<f32> {
        let tufts = tufts(lay.side, lay.radius);
        let side = lay.side.max(0.1);
        let n = n.clamp(2, 129);
        let half = side * 0.5;
        let mut out = Vec::with_capacity(n * n);
        for r in 0..n {
            for c in 0..n {
                let x = -half + side * c as f32 / (n - 1) as f32;
                let z = -half + side * r as f32 / (n - 1) as f32;
                let (bare, top) = at(x, z, &tufts, lay);
                out.push(if bare < 0.5 { top - ROOT } else { BURY });
            }
        }
        out
    }

    /// The share of the patch the sward covers, on an `n` x `n` grid.
    pub fn cover(lay: Lay, n: usize) -> f32 {
        let g = grass_ground(n, lay);
        g.iter().filter(|y| **y > BURY).count() as f32 / g.len().max(1) as f32
    }

    /// The worn bare openings in the sward on an `n` x `n` grid: each one's
    /// size in samples (four or more; the tiny gaps left out), largest
    /// first.
    pub fn openings(lay: Lay, n: usize) -> Vec<usize> {
        let g = grass_ground(n, lay);
        let n = (g.len() as f32).sqrt() as usize;
        let bare: Vec<bool> = g.iter().map(|y| *y <= BURY).collect();
        let mut seen = vec![false; bare.len()];
        let mut sizes = Vec::new();
        for start in 0..bare.len() {
            if !bare[start] || seen[start] {
                continue;
            }
            let (mut stack, mut count) = (vec![start], 0);
            seen[start] = true;
            while let Some(k) = stack.pop() {
                count += 1;
                let (i, j) = (k % n, k / n);
                let next = [(i > 0).then(|| k - 1), (i + 1 < n).then(|| k + 1), (j > 0).then(|| k - n), (j + 1 < n).then(|| k + n)];
                for m in next.into_iter().flatten() {
                    if bare[m] && !seen[m] {
                        seen[m] = true;
                        stack.push(m);
                    }
                }
            }
            if count >= 4 {
                sizes.push(count);
            }
        }
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        sizes
    }
}

#[cfg(test)]
mod voxel_tests {
    use super::voxel::*;

    /// The steps the ground's rises make: each cell's side over a lower
    /// neighbour on the slab.
    fn steps(g: &Ground) -> usize {
        let n = CELLS as i32;
        let mut k = 0;
        for z in 0..n {
            for x in 0..n {
                let r = g.rise(x, z).unwrap_or(0);
                k += [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().filter(|(dx, dz)| g.rise(x + dx, z + dz).is_some_and(|rn| rn < r)).count();
            }
        }
        k
    }

    /// The soil is a clean slab: the slab's square, the set depth of
    /// bevelled cubes at its straight sides (proud of them by at most
    /// [`PROUD`]), a bevelled cube on each worn cell and a flat face under
    /// the sward, a step face wherever the top rises over a neighbour,
    /// nothing under the floor, every tone of the loam's two ramps it uses
    /// and the moss its own part, under the object budget, the same each
    /// time.
    #[test]
    fn turf_soil_is_a_straight_sided_slab() {
        let parts = soil(DEPTH);
        let g = ground(Lay::default());
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            for v in &p.mesh.vertices {
                lo = [lo[0].min(v[0]), lo[1].min(v[1]), lo[2].min(v[2])];
                hi = [hi[0].max(v[0]), hi[1].max(v[1]), hi[2].max(v[2])];
            }
        }
        let st = steps(&g);
        println!("turf-soil triangles={tris} parts={} steps={st} bbox {lo:?} {hi:?}", parts.len());
        // A flat face per cell under the sward, five per bevelled cube (the
        // worn cells and every cube of the cut sides), every step.
        let bare = g.sward.iter().filter(|s| s.is_none()).count();
        let faces = (CELLS * CELLS - bare) + 5 * bare + 5 * 4 * CELLS * DEPTH + st;
        assert_eq!(tris as usize, faces * 2);
        assert!(tris <= 100_000, "{tris}");
        let top = g.rise.iter().copied().max().unwrap_or(0) as f32 * STEP + DEPTH as f32 * CUBE;
        let proud = PROUD[1] * CUBE + 1e-5;
        assert!(lo[1] >= 0.0 && hi[1] >= top - 1e-5 && hi[1] <= top + proud, "{lo:?} {hi:?}");
        let h = SIDE * 0.5;
        assert!(lo[0] >= -h - proud && hi[0] <= h + proud && lo[2] >= -h - proud && hi[2] <= h + proud, "straight sides: {lo:?} {hi:?}");
        assert!(parts.len() >= 13, "both ramps and the moss drawn: {}", parts.len());
        assert_eq!(super::parts(Some(super::VOXEL)).map(|p| p.len()).ok(), Some(parts.len()));
        assert!(super::parts(Some("WK01")).is_err());
        let again = soil(DEPTH);
        assert!(parts.iter().zip(&again).all(|(a, b)| a.mesh.vertices == b.mesh.vertices), "the same slab each time");
    }

    /// The top follows the ground: every cell's top at the set depth and its
    /// rise (a worn cube's bevelled face a little proud of it); the rim level
    /// with the cut; cushions two cubes and more high under the sward; the
    /// worn soil open and flat, none of its cubes sunk and only a rare one
    /// raised.
    #[test]
    fn turf_tops_follow_the_ground() {
        let g = ground(Lay::default());
        let t = tops(&soil(DEPTH));
        assert_eq!(t.len(), CELLS * CELLS);
        let level = DEPTH as f32 * CUBE;
        let proud = PROUD[1] * CUBE + 1e-5;
        for (k, (y, r)) in t.iter().zip(&g.rise).enumerate() {
            let at = level + *r as f32 * STEP;
            let worn = g.sward[k].is_none();
            assert!(*y >= at - 1e-5 && *y <= at + if worn { proud } else { 1e-5 }, "the top at cell {k}'s rise");
        }
        for k in 0..CELLS {
            for (i, j) in [(k, 0), (k, CELLS - 1), (0, k), (CELLS - 1, k)] {
                assert!(t[j * CELLS + i] >= level - 1e-5 && t[j * CELLS + i] <= level + proud, "the rim level with the cut");
            }
        }
        let swelled = g.rise.iter().zip(&g.sward).filter(|(r, s)| **r >= 4 && s.is_some()).count();
        let bare: Vec<usize> = (0..CELLS * CELLS).filter(|k| g.sward[*k].is_none()).collect();
        // A worn cell raised over its own swell (its neighbours' rise, the
        // cushions' slope, is never more than a step apart).
        let raised = bare.iter().filter(|k| {
            let (i, j) = ((**k % CELLS) as i32, (**k / CELLS) as i32);
            let r = g.rise[**k];
            [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().all(|(di, dj)| g.rise(i + di, j + dj).is_none_or(|n| n < r))
        });
        let raised = raised.count();
        println!("turf-rise swelled={swelled} raised={raised} of {} worn, top={}", bare.len(), g.rise.iter().max().unwrap_or(&0));
        assert!(swelled > CELLS * CELLS / 40, "cushions under the sward: {swelled}");
        assert!(raised * 15 < bare.len(), "the worn soil open and flat: {raised} of {} raised", bare.len());
        assert!(g.rise.iter().all(|r| (0..=7).contains(r)), "no cube sunk");
    }

    /// The composer lays the grass's copies from the mix's own link, and the
    /// sward covers most of the soil, worn open in six to nine separate
    /// patches large enough to read, spread over the top (some in each third
    /// of the view, left to right), about a sixth of the top in all, with no
    /// column left standing in them: one main open patch at least twice the
    /// next, the others strips; on the ring round the slab most of the rim's
    /// tufts hang down the cut, never over the rim's top.
    #[test]
    fn turf_sward_covers_most_and_leaves_bare_strips() {
        let tufts = tufts(0.0);
        let want = 4.0 * SIDE * SIDE;
        assert!((tufts.len() as f32 - want).abs() < want * 0.3 + 2.0, "{} copies for {want}", tufts.len());
        let c = cover(Lay::default());
        let open = openings(Lay::default());
        let strips = spots(&tufts, Lay::default());
        println!("turf-cover {c:.3} copies {}", tufts.len());
        println!("turf-openings {open:?}");
        assert!((0.8..0.88).contains(&c), "cover {c}");
        let big = open.iter().filter(|n| **n >= 20).count();
        assert!((6..=9).contains(&big), "{big} bare patches that read: {open:?}");
        assert!(open.len() >= 2 && open[0] >= 2 * open[1], "one main open patch: {open:?}");
        assert_eq!(strips.first().map(|s| s.centre), Some(OPEN.0), "the main patch first");
        // Some worn in each third of the view, left to right (along x - z).
        for third in 0..3 {
            let lo = -1.0 + third as f32 * 2.0 / 3.0;
            let n = strips.iter().filter(|s| (lo..lo + 2.0 / 3.0).contains(&((s.centre[0] - s.centre[1]) / SIDE))).count();
            assert!(n > 0, "a strip in the view's third {third}: {strips:?}");
        }
        assert!(strips.iter().skip(1).all(|s| s.half[0] >= s.half[1] * 2.0), "strips, longer than wide");
        assert!(strips.iter().any(|s| (s.angle.sin() * s.angle.cos()).abs() > 0.3), "some run diagonally");
        let tops = tops(&soil(DEPTH));
        let g = grass_ground(&tops, 129, Lay::default());
        assert_eq!(g.len(), 129 * 129);
        assert!(g.contains(&BURY) && g.iter().any(|y| *y > 0.0));
        // Every bare cell buries its columns (no lone post in a worn strip).
        let map = sward_map(Lay::default());
        for (k, s) in map.iter().enumerate() {
            let (i, j) = (k % CELLS + 1, k / CELLS + 1);
            let y = g[(2 * j + 1) * 129 + 2 * i + 1];
            assert_eq!(s.is_none(), y == BURY, "cell {k}");
        }
        // The ring: about half the rim's tufts hang over the cut, in runs
        // with gaps where the wall's top edge shows, each half a cube to two
        // cubes down the cut (never more) and never taller than the rim's own
        // tuft behind it, the hang varying tuft to tuft.
        let level = DEPTH as f32 * CUBE;
        let at = |i: usize, j: usize| g[(2 * j + 1) * 129 + 2 * i + 1];
        let last = GRASS_CELLS - 1;
        let ring: Vec<(f32, f32)> = (1..last)
            .flat_map(|k| [((k, 0), (k, 1)), ((k, last), (k, last - 1)), ((0, k), (1, k)), ((last, k), (last - 1, k))])
            .map(|((i, j), (ri, rj))| (at(i, j), at(ri, rj)))
            .collect();
        let hung: Vec<f32> = ring.iter().filter(|(y, _)| *y != BURY).map(|(y, _)| (level - y) / STEP).collect();
        println!("turf-drape {} of {}", hung.len(), ring.len());
        assert!(hung.len() * 5 > ring.len() * 2 && hung.len() * 5 < ring.len() * 4, "{}", hung.len());
        assert!(ring.iter().all(|(y, rim)| *y == BURY || (*y <= rim + 1e-5 && *y >= level - CUBE * 2.0 - 1e-5 && *y <= level - STEP + 1e-5)));
        let kinds = [1.0_f32, 2.0, 3.0, 4.0].iter().filter(|d| hung.iter().any(|h| (h - **d).abs() < 1e-3)).count();
        assert!(kinds >= 4, "the hang varies: {hung:?}");
    }

    /// The grass is the short grass's own recipe laid at the turf's scale:
    /// every name the part sets is still there, and the voxel is the cube.
    #[test]
    fn turf_grass_is_the_short_grass_laid_at_the_turf_scale() {
        let part = crate::wrapped::short_grass_recipe(super::VOXEL);
        let laid = grass_recipe();
        assert!(part.iter().all(|(n, _)| laid.iter().any(|(m, _)| m == n)));
        assert!(laid.iter().any(|(n, v)| *n == "material.grass.voxel" && matches!(v, evani_core::params::ParamValue::F32(x) if *x == CUBE)));
    }
}

#[cfg(test)]
mod photoreal_tests {
    use super::photoreal::*;

    /// The soil is one slab in the folded loam's paint, the patch's size,
    /// standing on the floor, under the object budget.
    #[test]
    fn turf_soil_is_a_loam_slab_under_the_budget() {
        let parts = soil(Lay::default());
        assert_eq!(parts.len(), 1);
        assert!(parts[0].surface.is_some(), "the loam's own paint");
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &parts {
            for v in &p.mesh.vertices {
                lo = [lo[0].min(v[0]), lo[1].min(v[1]), lo[2].min(v[2])];
                hi = [hi[0].max(v[0]), hi[1].max(v[1]), hi[2].max(v[2])];
            }
        }
        println!("turf-soil triangles={tris} bbox {lo:?} {hi:?}");
        assert!(tris > 40_000 && tris <= 100_000, "{tris}");
        assert!(lo[1] >= -1e-4, "nothing under the floor: {lo:?}");
        assert!((hi[0] - lo[0] - SIDE).abs() < 0.02 && (hi[2] - lo[2] - SIDE).abs() < 0.02, "{lo:?} {hi:?}");
        assert!(hi[1] > DEPTH && hi[1] < DEPTH + 0.15, "{hi:?}");
        assert_eq!(super::parts(None).map(|p| p.len()).ok(), Some(1));
        assert_eq!(super::parts(Some(super::PHOTOREAL)).map(|p| p.len()).ok(), Some(1));
        assert!(super::parts(Some("WK01")).is_err());
    }

    /// The composer lays the grass's copies from the mix's own link, and the
    /// sward covers most of the soil with several worn bare patches.
    #[test]
    fn turf_sward_covers_most_and_leaves_bare_patches() {
        let tufts = tufts(SIDE, 0.0);
        let want = 4.0 * SIDE * SIDE;
        assert!((tufts.len() as f32 - want).abs() < want * 0.4 + 2.0, "{} copies for {want}", tufts.len());
        let c = cover(Lay::default(), 129);
        let o = openings(Lay::default(), 129);
        println!("turf-cover {c:.3} copies {} openings {:?}", tufts.len(), o);
        assert!((0.7..0.95).contains(&c), "cover {c}");
        assert!(o.len() >= 3, "{o:?}");
    }

    /// The grass stands in the soil's top where the sward grows (never
    /// floating) and is buried where the soil is bare.
    #[test]
    fn turf_grass_stands_on_the_soil() {
        let lay = Lay::default();
        let g = grass_ground(129, lay);
        assert_eq!(g.len(), 129 * 129);
        let t = tufts(lay.side, lay.radius);
        for (k, y) in g.iter().enumerate().step_by(37) {
            if *y > BURY {
                let x = -SIDE * 0.5 + SIDE * (k % 129) as f32 / 128.0;
                let z = -SIDE * 0.5 + SIDE * (k / 129) as f32 / 128.0;
                let (_, top) = at(x, z, &t, lay);
                assert!((top - ROOT - y).abs() < 1e-5, "{k}: {y} vs {top}");
            }
        }
        assert!(g.contains(&BURY) && g.iter().any(|y| *y > 0.0));
    }
}
