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
//!   its top rising in broad, gentle swells under the sward and, where it is
//!   worn bare, a few cubes raised or sunk half a cube with specks of moss
//!   ([`voxel::ground`]); every cube a face of one tone with a fine joint
//!   round it, the top's ramp a red-brown topsoil ([`voxel::TOP_TINT`]), the
//!   cut's a warm mid brown ([`voxel::TINT`]);
//! * the grass is the library's short grass in its Voxel recipe
//!   ([`crate::wrapped::short_grass_recipe`], column 82), drawn by evani-grass
//!   and laid at the turf's scale ([`voxel::grass_recipe`]: the soil's cube
//!   as its voxel, a low sward of one to three cubes, one olive hue varying
//!   mostly in lightness): its columns stand on the slab's top, following its
//!   swells, and the composer's scattered copies (`compose::assemble` over
//!   the patch, the link's density and scale) say where the sward grows and
//!   swells, with the soil worn open in ragged strips of mixed size and
//!   direction, low stragglers at their edges; along the rim, in runs, its
//!   tufts lip over the cut and hang a cube or two down it.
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
//! The Gothic Hand-Drawn style (`WK16`, Evani.commons column 233,
//! [`gothic`]): the photoreal laying's slab and the composer's copies (the
//! same links), its cut a little deeper, worn open more widely; the soil in
//! the folded Gothic dark loam's paint (column 183, [`crate::soil::gothic`]:
//! a near-black blue-grey body on the top, its damp tone in the cut, its
//! lighter clod tone on loose clods lying in the worn patches), the short
//! grass's pasture laid in the style's palette ([`gothic::grass_recipe`]:
//! dark blue-grey feet, pale silver tips, no weeds or seed heads); the scene
//! adds the style's ink on every edge (the proc-field kit's `turf-gothic`).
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

/// A third art style this build lays the mix in (Gothic Hand-Drawn, `WK16`,
/// Evani.commons column 233, [`gothic`]).
pub const GOTHIC: &str = "WK16";

/// The mix's parts as laid in art style `style` (`None`: photoreal, the
/// style an item is counted in when none is named): the mesh `commons stats`
/// counts. An error names a style the build has no laying for.
pub fn parts(style: Option<&str>) -> Result<Vec<Part>, String> {
    match style {
        Some(VOXEL) => Ok(voxel::soil(voxel::DEPTH)),
        None => Ok(photoreal::soil(photoreal::Lay::default())),
        Some(s) if s == PHOTOREAL => Ok(photoreal::soil(photoreal::Lay::default())),
        Some(GOTHIC) => Ok(gothic::soil(gothic::lay())),
        Some(s) => Err(format!("{KEY}: this build lays turf only in the Voxel ({VOXEL}), photoreal ({PHOTOREAL}) and Gothic ({GOTHIC}) styles, not {s}")),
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
    pub const TINT: [f32; 3] = [1.45, 1.45, 1.42];
    /// The top's worn soil: the loam's top tones multiplied by this (linear),
    /// a deeper red-brown than the cut, the dry topsoil under the key light.
    pub const TOP_TINT: [f32; 3] = [1.28, 1.3, 1.0];
    /// The joint round every cube: how far each face stands in from its
    /// cube's edges (a share of the cube), a fine line of the slab's core
    /// showing between.
    pub const JOINT: f32 = 0.02;
    /// The moss specks on the worn soil (sRGB).
    pub const MOSS: [u8; 3] = [72, 86, 24];
    /// The paint bin the moss specks are drawn in (after the loam's twenty
    /// tones).
    const MOSS_BIN: usize = 20;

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
        } else {
            (soil::voxel::TONES.get(t).copied().unwrap_or([60, 45, 40]), if t < 10 { top } else { tint })
        };
        let lin = [0, 1, 2].map(|i| (srgb_to_linear(c[i]) * k[i].max(0.0)).min(0.9));
        let mut s = presets::WALL_PAINT_MATTE.seed(evani_procedural::seed::shifted(SEED).wrapping_add(t as u32));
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
        let s = evani_procedural::seed::shifted(SEED) ^ (side * 0x101);
        let patch = noise::value2(u / 3.0 + 1.3, v / 3.0 - 2.1, s ^ 0x10a1) * 0.6 + noise::value2(u / 8.0 - 4.7, v / 8.0 + 0.9, s ^ 0x20b2) * 0.4;
        let r = hash3(a, b, side as i32, s ^ 0x30c3);
        // The cut's cubes differ more, one from the next, than the top's.
        let grain = if side == 0 { 3.0 } else { 4.6 };
        let t = ((patch - 0.5) * 7.0 + 4.6 + (r - 0.5) * grain).round().clamp(0.0, 9.0) as usize;
        if side == 0 { t } else { t + 10 }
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

    /// The soil laid as the turf's slab: `CELLS` x `CELLS` cubes, `depth`
    /// deep, standing on the floor (y = 0) round the origin, its four cut
    /// sides straight. Its top follows `ground`: each cell `rise` half-cubes
    /// over the set depth (the sward's broad swells, the worn soil's raised
    /// and sunken cubes), a step face wherever a cell stands over its
    /// neighbour, the moss specks in their own paint. Every open face is drawn
    /// in its tone (the top's ramp at `top`, the cut's at `tint`), set in
    /// from its edges by [`JOINT`] over the slab's core (a mid cut tone), so
    /// each cube reads on its own; nothing under the floor is drawn.
    pub fn slab(depth: usize, tint: [f32; 3], top: [f32; 3], ground: &Ground) -> Vec<Part> {
        let d = depth.clamp(1, 20);
        let n = CELLS as i32;
        let (h, base, j) = (SIDE * 0.5, d as f32 * CUBE, JOINT * CUBE);
        let mut bins: Vec<Mesh> = (0..=MOSS_BIN).map(|_| Mesh::default()).collect();
        let at = |i: i32| -h + i as f32 * CUBE;
        let rise = |x: i32, z: i32| ground.rise(x, z);
        let y_of = |r: i32| base + r as f32 * STEP;
        // The top: one face per cell, at its own height.
        for z in 0..n {
            for x in 0..n {
                let y = y_of(rise(x, z).unwrap_or(0));
                let (x0, z0) = (at(x) + j, at(z) + j);
                let (x1, z1) = (at(x + 1) - j, at(z + 1) - j);
                let t = if ground.moss(x, z) { MOSS_BIN } else { tone(x, z, 0) };
                if let Some(m) = bins.get_mut(t) {
                    quad(m, [[x0, y, z0], [x1, y, z0], [x1, y, z1], [x0, y, z1]], [0.0, 1.0, 0.0]);
                }
            }
        }
        // The steps: a cell's side over a lower neighbour, from the
        // neighbour's top up to its own, a shade under its top's tone.
        for z in 0..n {
            for x in 0..n {
                let r = rise(x, z).unwrap_or(0);
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let Some(rn) = rise(x + dx, z + dz) else { continue };
                    if rn >= r {
                        continue;
                    }
                    let (y0, y1) = (y_of(rn) + j, y_of(r) - j);
                    let normal = [dx as f32, 0.0, dz as f32];
                    let q = if dx != 0 {
                        let p = if dx > 0 { at(x + 1) } else { at(x) };
                        let (a0, a1) = (at(z) + j, at(z + 1) - j);
                        [[p, y0, a0], [p, y0, a1], [p, y1, a1], [p, y1, a0]]
                    } else {
                        let p = if dz > 0 { at(z + 1) } else { at(z) };
                        let (a0, a1) = (at(x) + j, at(x + 1) - j);
                        [[a0, y0, p], [a1, y0, p], [a1, y1, p], [a0, y1, p]]
                    };
                    if let Some(m) = bins.get_mut(tone(x, z, 0).saturating_sub(1)) {
                        quad(m, q, normal);
                    }
                }
            }
        }
        // The cut sides: one face per cube, row by row from the floor (the
        // rim's cells stand at the set depth).
        for (side, (normal, plane)) in [([1.0, 0.0, 0.0], h), ([-1.0, 0.0, 0.0], -h), ([0.0, 0.0, 1.0], h), ([0.0, 0.0, -1.0], -h)].into_iter().enumerate() {
            for k in 0..n {
                for y in 0..d as i32 {
                    let (a0, a1) = (at(k) + j, at(k + 1) - j);
                    let (y0, y1) = (y as f32 * CUBE + j, (y + 1) as f32 * CUBE - j);
                    let q = if normal[0] != 0.0 {
                        [[plane, y0, a0], [plane, y0, a1], [plane, y1, a1], [plane, y1, a0]]
                    } else {
                        [[a0, y0, plane], [a1, y0, plane], [a1, y1, plane], [a0, y1, plane]]
                    };
                    if let Some(m) = bins.get_mut(tone(k, y, side as u32 + 1)) {
                        quad(m, q, normal);
                    }
                }
            }
        }
        // The core the joints show: a box a joint inside the faces, its top
        // under the lowest cell's.
        let low = (0..n).flat_map(|z| (0..n).map(move |x| (x, z))).filter_map(|(x, z)| rise(x, z)).min().unwrap_or(0).min(0);
        let mut core = Mesh::default();
        let (c, ct) = (h - j, y_of(low) - j);
        quad(&mut core, [[-c, ct, -c], [c, ct, -c], [c, ct, c], [-c, ct, c]], [0.0, 1.0, 0.0]);
        quad(&mut core, [[c, 0.0, -c], [c, 0.0, c], [c, ct, c], [c, ct, -c]], [1.0, 0.0, 0.0]);
        quad(&mut core, [[-c, 0.0, -c], [-c, 0.0, c], [-c, ct, c], [-c, ct, -c]], [-1.0, 0.0, 0.0]);
        quad(&mut core, [[-c, 0.0, c], [c, 0.0, c], [c, ct, c], [-c, ct, c]], [0.0, 0.0, 1.0]);
        quad(&mut core, [[-c, 0.0, -c], [c, 0.0, -c], [c, ct, -c], [-c, ct, -c]], [0.0, 0.0, -1.0]);
        let mut parts: Vec<Part> = bins.into_iter().enumerate().filter(|(_, m)| !m.indices.is_empty()).map(|(t, m)| Part::surfaced(m, paint(t, tint, top))).collect();
        parts.push(Part::surfaced(core, paint(15, tint, top)));
        parts
    }

    /// The short grass's Voxel recipe as the turf lays it: the part's own
    /// list ([`crate::wrapped::short_grass_recipe`], column 82) with the
    /// turf's scale and tint set over it: the soil's cube as its voxel, a low
    /// sward one to three cubes high, a column a cube wide, denser for the
    /// smaller cube, the greens one olive hue that varies mostly in lightness
    /// (clump to clump and blade to blade), deep shade at the columns' feet.
    pub fn grass_recipe() -> Vec<(&'static str, ParamValue)> {
        use ParamValue::{Color, F32};
        let laid: [(&'static str, ParamValue); 17] = [
            ("material.grass.voxel", F32(CUBE)),
            ("material.grass.lawn.height", F32(0.05)),
            ("material.grass.lawn.height_var", F32(0.55)),
            ("material.grass.lawn.width", F32(CUBE)),
            ("material.grass.lawn.density", F32(520.0)),
            ("material.grass.lawn.root", Color([0.06, 0.085, 0.011])),
            ("material.grass.lawn.tip", Color([0.28, 0.33, 0.055])),
            ("material.grass.lawn.dry", Color([0.36, 0.4, 0.06])),
            ("material.grass.lawn.dryness", F32(0.06)),
            ("material.grass.lawn.soil", Color([0.03, 0.05, 0.007])),
            ("material.grass.lawn.variation", F32(0.45)),
            ("material.grass.lawn.patch_light", F32(0.85)),
            ("material.grass.lawn.patch_sat", F32(0.1)),
            ("material.grass.lawn.patch_hue", F32(0.0)),
            ("material.grass.lawn.clump_tone", F32(1.0)),
            ("material.grass.lawn.root_dark", F32(0.3)),
            ("material.grass.ao", F32(0.8)),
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
        let opts = Options { seed: evani_procedural::seed::shifted(SCATTER_SEED), water_level: None, max_instances: 4096 };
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
        /// number of worn strips (0..1).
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
        /// How high the ground swells under the sward (m): broad, gentle
        /// rises, higher at the back and the right of the reference view, in
        /// half-cube steps, easing off before the cut.
        pub swell: f32,
        /// How much of the rim has tufts hanging over the cut, a cube or two
        /// down its side (0..1).
        pub drape: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { radius: 0.6, wear: 0.85, sink: 0.014, mound: 0.014, patch: 0.45, swell: 0.055, drape: 0.55 }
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

    /// The ground's broad swell at (`x`, `z`) (m, before it is rounded to
    /// half-cubes): two scales of noise, leaning higher towards the back and
    /// the right of the reference view, easing to nothing over the last four
    /// cubes before the cut so the slab's sides stay straight.
    pub fn swell_at(x: f32, z: f32, lay: Lay) -> f32 {
        let n = noise::value2(x * 1.3 + 4.1, z * 1.3 - 2.6, 0x7475_726d) * 0.7 + noise::value2(x * 2.9 - 1.7, z * 2.9 + 3.3, 0x7475_726e) * 0.3;
        let lean = (0.5 + (0.45 * x - 0.89 * z) / SIDE).clamp(0.0, 1.0);
        let s = ((n * 0.7 + lean * 0.3 - 0.47) / 0.25).clamp(0.0, 1.0);
        let rim = ((SIDE * 0.5 - x.abs().max(z.abs())) / (CUBE * 4.0)).clamp(0.0, 1.0);
        s * s * (3.0 - 2.0 * s) * rim * lay.swell.max(0.0)
    }

    /// The worn strips: `wear` x 12 of them, each about `patch` long and a
    /// quarter to under half as wide, running along, across or diagonally,
    /// worn where the composer's copies left the sward thinnest and the
    /// ground lies low: from a jittered grid of places over the top, those
    /// first, each clear of the others.
    pub fn spots(tufts: &[Instance], lay: Lay) -> Vec<Spot> {
        const K: i32 = 9;
        let count = (lay.wear.clamp(0.0, 1.0) * 12.0).round() as usize;
        let size = lay.patch.clamp(0.05, SIDE * 0.6);
        let r = lay.radius.max(0.05);
        let margin = size * 0.3 + CUBE * 3.0;
        let span = (SIDE - 2.0 * margin).max(CUBE);
        let high = lay.swell.max(1e-3);
        let mut places: Vec<([f32; 2], f32, u32)> = Vec::new();
        for b in 0..K {
            for a in 0..K {
                let jx = hash3(a, b, 11, evani_procedural::seed::shifted(SCATTER_SEED)) - 0.5;
                let jz = hash3(a, b, 12, evani_procedural::seed::shifted(SCATTER_SEED)) - 0.5;
                let x = -SIDE * 0.5 + margin + (a as f32 + 0.5 + jx * 0.9) / K as f32 * span;
                let z = -SIDE * 0.5 + margin + (b as f32 + 0.5 + jz * 0.9) / K as f32 * span;
                places.push(([x, z], thickness(x, z, tufts, r) + 1.5 * swell_at(x, z, lay) / high, (b * K + a) as u32));
            }
        }
        places.sort_by(|p, q| p.1.total_cmp(&q.1).then(p.2.cmp(&q.2)));
        let mut out: Vec<Spot> = Vec::new();
        for (c, _, id) in places {
            if out.len() >= count {
                break;
            }
            let len = size * 0.5 * (0.55 + 0.75 * hash3(id as i32, 0, 21, evani_procedural::seed::shifted(SCATTER_SEED)));
            let wide = len * (0.25 + 0.2 * hash3(id as i32, 1, 21, evani_procedural::seed::shifted(SCATTER_SEED)));
            // Along, across, or one of the diagonals, a little off true.
            let way = (hash3(id as i32, 2, 21, evani_procedural::seed::shifted(SCATTER_SEED)) * 4.0).floor().min(3.0);
            let angle = way * std::f32::consts::FRAC_PI_4 + (hash3(id as i32, 3, 21, evani_procedural::seed::shifted(SCATTER_SEED)) - 0.5) * 0.4;
            let clear = out.iter().all(|s| ((s.centre[0] - c[0]).powi(2) + (s.centre[1] - c[1]).powi(2)).sqrt() >= (s.half[0] + len) * 0.75);
            if clear {
                out.push(Spot { centre: c, half: [len, wide], angle, id });
            }
        }
        out
    }

    /// How far (`x`, `z`) lies inside the nearest worn strip: below zero
    /// inside (a rounded strip with a ragged edge a cube or two deep), above
    /// it outside.
    fn worn(x: f32, z: f32, spots: &[Spot]) -> f32 {
        spots
            .iter()
            .map(|s| {
                let (dx, dz) = (x - s.centre[0], z - s.centre[1]);
                let (c, n) = (s.angle.cos(), s.angle.sin());
                let (u, v) = ((dx * c + dz * n) / s.half[0], (-dx * n + dz * c) / s.half[1]);
                let d = (u.abs().powf(2.5) + v.abs().powf(2.5)).powf(0.4);
                let ragged = (noise::value2(x * 18.0 + s.id as f32 * 3.7, z * 18.0 - s.id as f32 * 1.9, 0x7475_7269) - 0.5) * 0.45;
                d - (1.0 + ragged)
            })
            .fold(f32::MAX, f32::min)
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

        /// Whether cell (`x`, `z`) has a speck of moss.
        pub fn moss(&self, x: i32, z: i32) -> bool {
            let n = CELLS as i32;
            x >= 0 && z >= 0 && x < n && z < n && self.moss.get((z * n + x) as usize).copied().unwrap_or(false)
        }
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
        for k in 0..n * n {
            let (i, j) = (k % n, k / n);
            let (x, z) = (-half + (i as f32 + 0.5) * CUBE, -half + (j as f32 + 0.5) * CUBE);
            let rim = i == 0 || j == 0 || i + 1 == n || j + 1 == n;
            let swell = if rim { 0 } else { (swell_at(x, z, lay) / STEP).round() as i32 };
            let w = worn(x, z, &spots);
            let step = STEP;
            if w < 0.0 {
                // Worn soil: a few cubes raised or sunk half a cube, a few
                // specks of moss.
                let h = hash3(i as i32, j as i32, 31, evani_procedural::seed::shifted(SCATTER_SEED));
                let relief = if rim { 0 } else if h < 0.13 { 1 } else if h < 0.22 { -1 } else { 0 };
                g.rise[k] = swell + relief;
                g.moss[k] = relief >= 0 && hash3(i as i32, j as i32, 32, evani_procedural::seed::shifted(SCATTER_SEED)) < 0.08;
                continue;
            }
            g.rise[k] = swell;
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
            let swells = ((noise::value2(x * 2.2 - 7.3, z * 2.2 + 2.9, 0x7475_7268) - 0.5) * 2.4).round() * step;
            let mound = (lift * lay.mound.clamp(0.0, lay.sink.max(0.0)) / step).round() * step;
            g.sward[k] = Some(edge + swells + mound);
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
    /// hang a cube or two down the cut from the rim's top, so the rim's tufts
    /// lip over the edge; elsewhere there, buried. With `n` = 2 x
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
                let run = noise::value2(along as f32 * 0.3 + side as f32 * 7.7, side as f32 * 3.1, 0x7475_7264) * 0.8 + hash3(along, side, 41, evani_procedural::seed::shifted(SCATTER_SEED)) * 0.2;
                if run > lay.drape.clamp(0.0, 1.0) {
                    return BURY;
                }
                let drop = if hash3(along, side, 42, evani_procedural::seed::shifted(SCATTER_SEED)) < 0.2 { 2.0 } else { 1.0 };
                top - drop * CUBE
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
        let opts = Options { seed: evani_procedural::seed::shifted(SCATTER_SEED), water_level: None, max_instances: 4096 };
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
        let swell = 0.75 + 0.5 * noise::value2(x * 0.9 + 3.1, z * 0.9 - 1.7, evani_procedural::seed::shifted(SEED));
        let thick = (field * swell / 1.5).clamp(0.0, 1.0);
        let fr = 1.0 / lay.patch.max(0.05);
        let worn = noise::value2(x * fr - 5.3, z * fr + 2.9, evani_procedural::seed::shifted(SEED) ^ 1) * 0.72
            + noise::value2(x * fr * 2.7 + 1.3, z * fr * 2.7 - 7.1, evani_procedural::seed::shifted(SEED) ^ 2) * 0.2
            + noise::value2(x * 28.0, z * 28.0, evani_procedural::seed::shifted(SEED) ^ 3) * 0.08;
        // Where no copy reaches the sward is thinnest and wears most easily,
        // but it still only opens in the worn patches (never a straight bare
        // strip along the cut where the copies happened to fall short).
        let open = 1.0 - lay.wear.clamp(0.0, 1.0) * (0.75 - 0.45 * thick);
        let bare = noise::smoothstep(open - 0.035, open + 0.035, worn);
        // The ground: low swells over the patch, the sward's hummocks, and a
        // worn patch a little lower with a crumbled floor.
        let swells = lay.swell * noise::fbm(x * 1.3 + 0.7, z * 1.3 - 2.2, evani_procedural::seed::shifted(SEED) ^ 4, 3, 2.0, 0.5);
        let mound = lay.mound * hump.min(1.2) / 1.2;
        let crumbs = 0.0025 * noise::fbm(x * 22.0, z * 22.0, evani_procedural::seed::shifted(SEED) ^ 5, 2, 2.1, 0.5);
        let top = lay.depth + swells + (1.0 - bare) * mound - bare * (lay.hollow - crumbs);
        (bare, top.max(0.008))
    }

    /// The soil laid: a square slab of the folded loam, `SIDE` across, its
    /// centre over the origin, standing on the floor (y = 0) with its top
    /// shaped by [`at`] and its four cut sides crumbled a little.
    pub fn soil(lay: Lay) -> Vec<Part> {
        let (top, sides) = slab(lay);
        let paint = crate::linked::surface(super::SOIL, super::PHOTOREAL).unwrap_or_else(crate::soil::ground);
        let mut mesh = top;
        let base = mesh.vertices.len() as u32;
        mesh.vertices.extend(sides.vertices);
        mesh.indices.extend(sides.indices.iter().map(|i| i + base));
        vec![Part::surfaced(mesh, paint)]
    }

    /// The slab's two meshes for `lay`: its top (shaped by [`at`]) and its
    /// four cut sides, unpainted (each style paints them its own way).
    pub fn slab(lay: Lay) -> (evani_render::mesh::Mesh, evani_render::mesh::Mesh) {
        let tufts = tufts(lay.side, lay.radius);
        slab_by(lay, |x, z| at(x, z, &tufts, lay))
    }

    /// The slab's two meshes for `lay` with its top shaped by `ground` (plan
    /// x, z to how worn bare and the soil's top, as [`at`]): a style that
    /// lays its own ground keeps the photoreal slab's cut and mesh.
    pub fn slab_by(lay: Lay, ground: impl Fn(f32, f32) -> (f32, f32)) -> (evani_render::mesh::Mesh, evani_render::mesh::Mesh) {
        let side = lay.side.max(0.1);
        let n = CELLS;
        let row = n + 1;
        let half = side * 0.5;
        let pos = |k: usize| -half + side * k as f32 / n as f32;
        let mut tops = vec![0.0_f32; row * row];
        for j in 0..row {
            for i in 0..row {
                tops[j * row + i] = ground(pos(i), pos(j)).1;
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
                    let push = if r == 0 { 0.0 } else { 0.003 * noise::fbm(x * 31.0 + z * 31.0, y * 90.0, evani_procedural::seed::shifted(SEED) ^ 6, 2, 2.0, 0.5) };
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
        (top, sides)
    }

    /// The grass's ground over the patch as a height grid for evani-grass
    /// (`n` x `n` samples over the patch's square, row by row from the -x,
    /// -z corner, x fastest; world y, m): the soil's top, the blades' feet
    /// [`ROOT`] into it, where the sward grows; under the floor ([`BURY`])
    /// where the soil is worn bare.
    pub fn grass_ground(n: usize, lay: Lay) -> Vec<f32> {
        let tufts = tufts(lay.side, lay.radius);
        grass_ground_by(n, lay, |x, z| at(x, z, &tufts, lay))
    }

    /// [`grass_ground`] over a ground of the style's own (as [`slab_by`]).
    pub fn grass_ground_by(n: usize, lay: Lay, ground: impl Fn(f32, f32) -> (f32, f32)) -> Vec<f32> {
        let side = lay.side.max(0.1);
        let n = n.clamp(2, 129);
        let half = side * 0.5;
        let mut out = Vec::with_capacity(n * n);
        for r in 0..n {
            for c in 0..n {
                let x = -half + side * c as f32 / (n - 1) as f32;
                let z = -half + side * r as f32 / (n - 1) as f32;
                let (bare, top) = ground(x, z);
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
        openings_in(&grass_ground(n, lay))
    }

    /// The worn bare openings in a grass ground (as [`grass_ground`] lays
    /// it): each one's size in samples (four or more), largest first.
    pub fn openings_in(g: &[f32]) -> Vec<usize> {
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

/// Turf in the Gothic Hand-Drawn style (`WK16`, Evani.commons column 233).
pub mod gothic {
    use super::photoreal::{self, Lay};
    use evani_core::params::ParamValue;
    use evani_procedural::Part;
    use evani_procedural::geo::MeshBuilder;
    use evani_procedural::noise::hash3;
    use evani_render::mesh::Mesh;

    /// The style's id (kits/evani-kit-material-view/data/styles.json).
    pub const STYLE: &str = super::GOTHIC;
    /// The Gothic loam's paint seed: the folded heap's own (column 183).
    pub const PAINT_SEED: u32 = 69;
    /// The loose stones' seed.
    pub const CLOD_SEED: u32 = 233;
    /// Candidate stone spots along each side of the patch (one per cell, kept
    /// only where the soil is worn bare).
    pub const CLOD_GRID: usize = 22;
    /// A stone's half size across (m): from this to half again as big.
    pub const CLOD: f32 = 0.022;
    /// How far in from the cut the grass stops (m): a couple of centimetres,
    /// so the long combed blades lie over the lip without hanging down the
    /// cut as a fringe.
    pub const RIM: f32 = 0.02;
    /// The comb: the heading the sward is laid towards (degrees, 0 = +x, 90 =
    /// +z; the grass's `wind.direction`), from the patch's back left corner
    /// to its front right one as the reference view sees it.
    pub const COMB: f32 = 315.0;
    /// The rolling swells' spacing across the comb (m): about four crests
    /// over the patch.
    pub const WAVE: f32 = 0.42;
    /// The worn bare patches, as the reference lays them, scattered
    /// unevenly (no two in a line across the comb) and two to three times
    /// apart in size: each its centre (m
    /// along the comb, and towards the patch's back corner) and its half
    /// length along the comb and half width across it (m).
    pub const PATCHES: [[f32; 4]; 6] = [
        [0.3, 0.5, 0.12, 0.06],
        [-0.45, 0.38, 0.26, 0.12],
        [-0.15, 0.05, 0.1, 0.05],
        [0.42, -0.08, 0.22, 0.1],
        [-0.55, -0.32, 0.15, 0.07],
        [0.1, -0.5, 0.24, 0.11],
    ];

    /// The Gothic laying (round 3): a smaller, thicker slab than the
    /// photoreal one, as the reference draws it (its cut about a tenth of its
    /// side), rolling swells, and six small worn patches (`wear` scales
    /// them; `patch` is their length along the comb against the table's).
    pub fn lay() -> Lay {
        Lay { side: 1.6, depth: 0.22, radius: 0.4, wear: 1.2, patch: 1.0, hollow: 0.008, mound: 0.0, swell: 0.022 }
    }

    /// Plan (x, z) as (along the comb, towards the patch's back corner).
    fn comb_axes(x: f32, z: f32) -> (f32, f32) {
        let (s, c) = COMB.to_radians().sin_cos();
        (x * c + z * s, z * s - x * c)
    }

    /// Plan (x, z) of comb axes (along, back): the inverse of [`comb_axes`].
    fn plan_of(u: f32, v: f32) -> (f32, f32) {
        let (ux, vx) = comb_axes(1.0, 0.0);
        let (uz, vz) = comb_axes(0.0, 1.0);
        let det = ux * vz - uz * vx;
        if det.abs() < 1e-6 {
            return (u, v);
        }
        ((u * vz - uz * v) / det, (ux * v - u * vx) / det)
    }

    /// The rolling swells at plan point (x, z): -1 in a trough, 1 on a
    /// crest. Their crests run along the comb, about four across the patch,
    /// curving and of uneven width.
    pub fn roll(x: f32, z: f32) -> f32 {
        use evani_procedural::noise::fbm;
        let seed = evani_procedural::seed::shifted(photoreal::SEED);
        let (u, v) = comb_axes(x, z);
        let warp = 2.8 * fbm(u * 1.3 + 2.3, v * 0.9 - 0.4, seed ^ 11, 2, 2.0, 0.5);
        // The spacing stretches and shrinks along the patch: some swaths
        // broad, some narrow.
        let spacing = WAVE * (1.0 + 0.35 * fbm(u * 0.8 - 1.1, v * 0.8 + 0.6, seed ^ 19, 2, 2.0, 0.5));
        (std::f32::consts::TAU * v / spacing + warp).sin() * 0.7 + 0.3 * fbm(u * 2.2, v * 2.2, seed ^ 12, 2, 2.0, 0.5)
    }

    /// How far plan point (x, z) is from the nearest worn patch, against
    /// that patch's size (under 1 inside it, 1 on its ragged edge). Each
    /// patch's outline is broken into lobes a hand across and nicks of a
    /// couple of centimetres.
    pub fn patch_distance(x: f32, z: f32, lay: Lay) -> f32 {
        use evani_procedural::noise::value2;
        let seed = evani_procedural::seed::shifted(photoreal::SEED);
        let (u, v) = comb_axes(x, z);
        let size = lay.wear.clamp(0.0, 2.0);
        let mut near = f32::MAX;
        for (k, p) in PATCHES.iter().enumerate() {
            let (a, b) = (p[2] * size * lay.patch.max(0.05), p[3] * size);
            if a <= 0.0 || b <= 0.0 {
                continue;
            }
            let (du, dv) = ((u - p[0]) / a, (v - p[1]) / b);
            let kf = k as f32;
            let rag = 0.5 * (value2(x * 9.0 + kf * 5.3, z * 9.0 - kf * 2.1, seed ^ 15) - 0.5)
                + 0.3 * (value2(x * 26.0 + kf * 7.7, z * 26.0, seed ^ 13) - 0.5)
                + 0.18 * (value2(x * 60.0, z * 60.0 + kf * 3.1, seed ^ 14) - 0.5);
            near = near.min((du * du + dv * dv).sqrt() + rag);
        }
        near
    }

    /// The turf at plan point (x, z), as [`photoreal::at`] but laid as the
    /// reference draws it: how worn bare (0 sward, 1 bare soil) and the
    /// soil's top (m). The sward rolls in low swells ([`roll`]) and is worn
    /// bare only in [`PATCHES`]: small ragged patches drawn out along the
    /// comb ([`patch_distance`]), sunk a little.
    pub fn at(x: f32, z: f32, lay: Lay) -> (f32, f32) {
        use evani_procedural::noise::{fbm, smoothstep};
        let bare = 1.0 - smoothstep(0.9, 1.0, patch_distance(x, z, lay));
        let crumbs = 0.002 * fbm(x * 22.0, z * 22.0, evani_procedural::seed::shifted(photoreal::SEED) ^ 5, 2, 2.1, 0.5);
        let top = lay.depth + lay.swell * roll(x, z) - bare * (lay.hollow - crumbs);
        (bare, top.max(0.008))
    }

    /// A paint with its pale grains drawn in its own colour and its crumb
    /// relief off: smooth, matte dark earth (no speckle).
    fn matte(s: evani_procedural::surface::Surface) -> evani_procedural::surface::Surface {
        let a = s.colour(0);
        s.set_colour(1, a).extras(0)
    }

    /// The bare soil's tone (linear): a dark grey loam, about as dark as
    /// the sward's shade, as the reference's worn patches are.
    pub const LOAM: [f32; 3] = [0.048, 0.048, 0.055];
    /// The flat stones' paint (linear): a pale mid grey well lighter than
    /// the soil, so a stone's lit top reads as the reference's pale face.
    pub const STONE: [f32; 3] = [0.12, 0.124, 0.138];

    /// The soil laid: the slab's top in the Gothic loam's body (matte, no
    /// speckle), its cut sides in the loam's damp tone with a fine crumb of
    /// darker grains (never pale ones), and a few flat grey
    /// stones on the worn patches.
    pub fn soil(lay: Lay) -> Vec<Part> {
        let (top, sides) = photoreal::slab_by(lay, |x, z| at(x, z, lay));
        let [body, clod, damp, ..] = crate::soil::gothic::surfaces(evani_procedural::seed::shifted(PAINT_SEED));
        let d = damp.colour(0);
        let cut = damp.set_colour(1, [d[0] * 0.45, d[1] * 0.45, d[2] * 0.5]).set_colour(2, [d[0] * 0.7, d[1] * 0.7, d[2] * 0.75]).scale(0.25);
        let stone = clod.set_colour(0, STONE).set_colour(1, [STONE[0] * 0.8, STONE[1] * 0.8, STONE[2] * 0.85]).extras(0);
        let mut parts = vec![Part::surfaced(top, matte(body.set_colour(0, LOAM))), Part::surfaced(sides, cut)];
        let c = clods(lay);
        if !c.indices.is_empty() {
            parts.push(Part::surfaced(c, stone));
        }
        parts
    }

    /// The grass's ground over the patch as a height grid for evani-grass
    /// (as [`photoreal::grass_ground`], on [`at`]), the grass stopped
    /// [`RIM`] in from the cut.
    pub fn grass_ground(n: usize, lay: Lay) -> Vec<f32> {
        let mut g = photoreal::grass_ground_by(n, lay, |x, z| at(x, z, lay));
        let n = (g.len() as f32).sqrt() as usize;
        let side = lay.side.max(0.1);
        let inner = side * 0.5 - RIM;
        for (k, y) in g.iter_mut().enumerate() {
            let x = -side * 0.5 + side * (k % n) as f32 / (n - 1).max(1) as f32;
            let z = -side * 0.5 + side * (k / n) as f32 / (n - 1).max(1) as f32;
            if x.abs() > inner || z.abs() > inner {
                *y = photoreal::BURY;
            }
        }
        g
    }

    /// The grass kinds laid on the Gothic turf, each on its own ground
    /// ([`layer_ground`]) with its own recipe ([`kind_recipes`]).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Layer {
        /// The sward in the swells' troughs: the darker blue-grey grass
        /// (the grass module's lawn kind).
        Sward,
        /// The sward on the swells' crests: lighter, laid further over along
        /// the comb, its tips catching the light in broad bands (the mud
        /// kind's slot, laid as grass).
        Crest,
        /// Taller curling tufts ringing the worn patches and a few on the
        /// rim (the meadow kind's slot).
        Tufts,
    }

    /// How far the crests' grass takes over from the troughs' at plan point
    /// (x, z): 0 in the troughs, 1 on the crests.
    pub fn crest(x: f32, z: f32) -> f32 {
        // A wide, wavering hand-over: the bands fade into each other and
        // break up along their length rather than run as even stripes.
        let wobble = 0.45 * (evani_procedural::noise::value2(x * 3.5, z * 3.5, evani_procedural::seed::shifted(photoreal::SEED) ^ 18) - 0.5);
        evani_procedural::noise::smoothstep(-0.35, 0.75, roll(x, z) + wobble)
    }

    /// One grass kind's ground over the patch (as [`grass_ground`]): the
    /// sward split between the troughs' and the crests' grass by
    /// [`crest`] (both growing where they meet, mixed, so neither leaves a
    /// hole), and the tufts in clumps round each worn patch's edge
    /// and here and there on the rim.
    pub fn layer_ground(n: usize, lay: Lay, layer: Layer) -> Vec<f32> {
        use evani_procedural::noise::value2;
        let mut g = grass_ground(n, lay);
        let n = (g.len() as f32).sqrt() as usize;
        let side = lay.side.max(0.1);
        for (k, y) in g.iter_mut().enumerate() {
            if *y <= photoreal::BURY {
                continue;
            }
            let (c, r) = (k % n, k / n);
            let x = -side * 0.5 + side * c as f32 / (n - 1).max(1) as f32;
            let z = -side * 0.5 + side * r as f32 / (n - 1).max(1) as f32;
            let keep = match layer {
                // Both grow across the hand-over, so it is a mix of the two,
                // never a gap (a buried sample pulls its neighbours' blades
                // under the soil).
                Layer::Sward => crest(x, z) < 0.9,
                Layer::Crest => crest(x, z) > 0.45,
                Layer::Tufts => {
                    let d = patch_distance(x, z, lay);
                    let ring = (0.95..1.15).contains(&d) && value2(x * 16.0, z * 16.0, evani_procedural::seed::shifted(photoreal::SEED) ^ 16) > 0.5;
                    let edge = side * 0.5 - x.abs().max(z.abs());
                    let rim = edge < 0.08 && value2(x * 9.0, z * 9.0, evani_procedural::seed::shifted(photoreal::SEED) ^ 17) > 0.6;
                    ring || rim
                }
            };
            if !keep {
                *y = photoreal::BURY;
            }
        }
        g
    }

    /// The crests' and the tufts' grass kinds' recipes (`material.grass.<
    /// mud|meadow>.*`): every name the lawn's Gothic recipe ([`grass_recipe`])
    /// sets, under the kind's own name, with the crests lighter (silver
    /// tips) and laid further over, the tufts taller, curling and clumped;
    /// and each kind's own extras (no flat blades, ears or seed heads).
    /// Also the troughs' lawn a shade darker and bluer than the recipe's.
    pub fn kind_recipes() -> Vec<(String, ParamValue)> {
        use ParamValue::{Color, F32};
        let lawn = "material.grass.lawn.";
        let base: Vec<(String, ParamValue)> =
            grass_recipe().into_iter().filter_map(|(name, v)| name.strip_prefix(lawn).map(|f| (f.to_string(), v))).collect();
        let crest: [(&str, ParamValue); 12] = [
            ("height", F32(0.12)),
            ("lean", F32(1.45)),
            ("curl", F32(1.0)),
            ("root", Color([0.11, 0.12, 0.15])),
            ("tip", Color([0.36, 0.385, 0.47])),
            ("dry", Color([0.31, 0.33, 0.4])),
            ("patch_light", F32(0.35)),
            ("clump_tone", F32(0.35)),
            ("root_dark", F32(0.3)),
            ("soft", F32(0.5)),
            ("lee", F32(0.15)),
            ("uneven", F32(0.5)),
        ];
        let tufts: [(&str, ParamValue); 14] = [
            ("height", F32(0.18)),
            ("height_var", F32(0.2)),
            ("width", F32(0.008)),
            ("density", F32(3000.0)),
            ("lean", F32(0.5)),
            ("curl", F32(1.6)),
            ("droop", F32(0.9)),
            ("tuft", F32(1.0)),
            ("clump", F32(1.0)),
            ("root", Color([0.05, 0.056, 0.072])),
            ("tip", Color([0.34, 0.365, 0.43])),
            ("soft", F32(0.3)),
            ("patch_light", F32(0.3)),
            ("uneven", F32(0.2)),
        ];
        let trough: [(&str, ParamValue); 2] = [("root", Color([0.09, 0.1, 0.13])), ("tip", Color([0.24, 0.255, 0.31]))];
        let extras = [("flat", F32(0.0)), ("ear_length", F32(0.0)), ("ear_width", F32(0.0)), ("mixed", F32(0.0))];
        let mut out = Vec::new();
        for (kind, own) in [("mud", &crest[..]), ("meadow", &tufts[..]), ("lawn", &trough[..])] {
            for (field, v) in &base {
                let v = own.iter().find(|(f, _)| f == field).map_or(*v, |(_, o)| *o);
                out.push((format!("material.grass.{kind}.{field}"), v));
            }
            for (field, v) in extras {
                out.push((format!("material.grass.{kind}.{field}"), v));
            }
        }
        out
    }

    /// The share of the patch the sward covers, on an `n` x `n` grid.
    pub fn cover(lay: Lay, n: usize) -> f32 {
        let g = grass_ground(n, lay);
        g.iter().filter(|y| **y > photoreal::BURY).count() as f32 / g.len().max(1) as f32
    }

    /// The worn bare openings on an `n` x `n` grid, largest first (the
    /// rim's sliver, open all round, counts as one).
    pub fn openings(lay: Lay, n: usize) -> Vec<usize> {
        photoreal::openings_in(&grass_ground(n, lay))
    }

    /// Stones on the worn patches: one squarish flat stone in each, lying
    /// near its middle, turned its own way, sunk a little into the top (its
    /// lit top face the lightest tone on the soil), and five to ten small
    /// pebbles strewn round it.
    pub fn clods(lay: Lay) -> Mesh {
        let size = lay.wear.clamp(0.0, 2.0);
        let mut b = MeshBuilder::new();
        for (k, p) in PATCHES.iter().enumerate() {
            let k = k as i32;
            let (a, w) = (p[2] * size * lay.patch.max(0.05), p[3] * size);
            if a <= 0.0 || w <= 0.0 {
                continue;
            }
            for m in 0..1 {
                let du = (hash3(k, m, 1, evani_procedural::seed::shifted(CLOD_SEED)) - 0.5) * 1.2 * a;
                let dv = (hash3(k, m, 2, evani_procedural::seed::shifted(CLOD_SEED)) - 0.5) * 0.7 * w;
                let (x, z) = plan_of(p[0] + du, p[1] + dv);
                let (bare, top) = at(x, z, lay);
                if bare < 0.9 {
                    continue;
                }
                // A flat, squarish stone: nearly as deep as wide, a third as
                // thick, lying almost level.
                let sz = CLOD * (1.0 + 0.5 * hash3(k, m, 3, evani_procedural::seed::shifted(CLOD_SEED)));
                let dims = [sz, sz * (0.35 + 0.1 * hash3(k, m, 4, evani_procedural::seed::shifted(CLOD_SEED))), sz * (0.85 + 0.15 * hash3(k, m, 5, evani_procedural::seed::shifted(CLOD_SEED)))];
                let turn = hash3(k, m, 6, evani_procedural::seed::shifted(CLOD_SEED)) * std::f32::consts::TAU;
                let tip = (hash3(k, m, 7, evani_procedural::seed::shifted(CLOD_SEED)) - 0.5) * 0.12;
                block(&mut b, [x, top + dims[1] * 0.4, z], dims, turn, tip);
            }
            // Five to ten rounded pebbles strewn round them, about a
            // quarter of their size.
            for m in 10..22 {
                let du = (hash3(k, m, 1, evani_procedural::seed::shifted(CLOD_SEED)) - 0.5) * 1.5 * a;
                let dv = (hash3(k, m, 2, evani_procedural::seed::shifted(CLOD_SEED)) - 0.5) * 1.1 * w;
                let (x, z) = plan_of(p[0] + du, p[1] + dv);
                let (bare, top) = at(x, z, lay);
                if bare < 0.9 {
                    continue;
                }
                let sz = CLOD * (0.2 + 0.12 * hash3(k, m, 3, evani_procedural::seed::shifted(CLOD_SEED)));
                let dims = [sz, sz * 0.6, sz * (0.7 + 0.3 * hash3(k, m, 5, evani_procedural::seed::shifted(CLOD_SEED)))];
                pebble(&mut b, [x, top, z], dims, hash3(k, m, 6, evani_procedural::seed::shifted(CLOD_SEED)) * std::f32::consts::TAU);
            }
        }
        b.finish()
    }

    /// One rounded pebble of half sizes `w` lying on `c` (its foot sunk
    /// into the soil), turned `turn` about up: a low hexagonal dome over a
    /// buried point, twelve triangles, each facet its own normal.
    fn pebble(b: &mut MeshBuilder, c: [f32; 3], w: [f32; 3], turn: f32) {
        let sub = |a: [f32; 3], o: [f32; 3]| [a[0] - o[0], a[1] - o[1], a[2] - o[2]];
        let cross = |u: [f32; 3], v: [f32; 3]| [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let ring: Vec<[f32; 3]> = (0..6)
            .map(|i| {
                let a = turn + i as f32 * std::f32::consts::TAU / 6.0;
                [c[0] + a.cos() * w[0], c[1] + w[1] * 0.35, c[2] + a.sin() * w[2]]
            })
            .collect();
        let top = [c[0], c[1] + w[1], c[2]];
        let foot = [c[0], c[1] - w[1] * 0.6, c[2]];
        for i in 0..6 {
            let (p, q) = (ring[i], ring[(i + 1) % 6]);
            for apex in [top, foot] {
                let mid = [(apex[0] + p[0] + q[0]) / 3.0, (apex[1] + p[1] + q[1]) / 3.0, (apex[2] + p[2] + q[2]) / 3.0];
                let out = sub(mid, [c[0], c[1] + w[1] * 0.2, c[2]]);
                let f = cross(sub(p, apex), sub(q, apex));
                let flip = f[0] * out[0] + f[1] * out[1] + f[2] * out[2] < 0.0;
                let n = if flip { [-f[0], -f[1], -f[2]] } else { f };
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
                let n = [n[0] / l, n[1] / l, n[2] / l];
                let (ia, ip, iq) = (b.vertex(apex, n), b.vertex(p, n), b.vertex(q, n));
                // Counter-clockwise seen from outside.
                if flip {
                    b.tri(ia, iq, ip);
                } else {
                    b.tri(ia, ip, iq);
                }
            }
        }
    }

    /// One flat-faced box of half sizes `w` about `c`, tipped `tip` about its
    /// own x and turned `turn` about up, each face its own four corners.
    fn block(b: &mut MeshBuilder, c: [f32; 3], w: [f32; 3], turn: f32, tip: f32) {
        let (st, ct) = turn.sin_cos();
        let (sp, cp) = tip.sin_cos();
        let rot = |v: [f32; 3]| -> [f32; 3] {
            let (y, z) = (v[1] * cp - v[2] * sp, v[1] * sp + v[2] * cp);
            [v[0] * ct + z * st, y, -v[0] * st + z * ct]
        };
        // Each face: its outward axis and the two axes along it, ordered so
        // the corners turn counter-clockwise seen from outside.
        let faces: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
        ];
        for (n, u, v) in faces {
            let at = |su: f32, sv: f32| {
                let l = [(n[0] + u[0] * su + v[0] * sv) * w[0], (n[1] + u[1] * su + v[1] * sv) * w[1], (n[2] + u[2] * su + v[2] * sv) * w[2]];
                let r = rot(l);
                [c[0] + r[0], c[1] + r[1], c[2] + r[2]]
            };
            let nn = rot(n);
            let a = b.vertex(at(-1.0, -1.0), nn);
            let e = b.vertex(at(1.0, -1.0), nn);
            let f = b.vertex(at(1.0, 1.0), nn);
            let d = b.vertex(at(-1.0, 1.0), nn);
            b.quad(a, e, f, d);
        }
    }

    /// The short grass's own Gothic recipe (column 182, folded) laid on the
    /// turf: every name the part sets, its opaque ink and wash shading kept,
    /// laid as the reference draws a turf (round 6): long slender leaves
    /// (twenty times as long as wide, the curved strokes of stylised
    /// grass) lying nearly flat (about 83 degrees) and combed hard along
    /// the comb by a steady breeze, so they read as brush strokes, not
    /// leaves or darts; from a near-black blue foot
    /// to a cool silver tip; their light turned most of the way to the
    /// ground's (`soft`) so the sward takes the light as masses, not blade
    /// by blade; uneven, in lighter laid-over swaths and darker hollows
    /// (`uneven`, `patch_light`, `clump_tone`); few, low tussocks; combed by
    /// a steady breeze along [`COMB`] whose short gust waves lay it in soft
    /// bands, no flutter.
    pub fn grass_recipe() -> Vec<(&'static str, ParamValue)> {
        use ParamValue::{Color, F32};
        let turf = |name: &str| -> Option<ParamValue> {
            Some(match name {
                "material.grass.lawn.height" => F32(0.12),
                "material.grass.lawn.height_var" => F32(0.25),
                "material.grass.lawn.width" => F32(0.006),
                "material.grass.lawn.density" => F32(3000.0),
                "material.grass.lawn.lean" => F32(1.45),
                "material.grass.lawn.curl" => F32(1.0),
                "material.grass.lawn.stiffness" => F32(0.0),
                "material.grass.lawn.droop" => F32(0.6),
                "material.grass.lawn.tuft" => F32(0.0),
                "material.grass.lawn.variation" => F32(0.1),
                "material.grass.lawn.clump" => F32(0.8),
                "material.grass.lawn.uneven" => F32(0.9),
                "material.grass.lawn.root" => Color([0.03, 0.034, 0.042]),
                "material.grass.lawn.tip" => Color([0.32, 0.34, 0.38]),
                "material.grass.lawn.dry" => Color([0.25, 0.265, 0.29]),
                "material.grass.lawn.soil" => Color([0.035, 0.038, 0.05]),
                "material.grass.lawn.root_dark" => F32(0.2),
                "material.grass.lawn.patch_light" => F32(1.0),
                "material.grass.lawn.clump_tone" => F32(0.9),
                "material.grass.lawn.lee" => F32(0.3),
                "material.grass.lawn.soft" => F32(0.5),
                "material.grass.specular" => F32(0.05),
                "material.grass.ao" => F32(0.1),
                "material.grass.soil" => Color([0.035, 0.038, 0.05]),
                _ => return None,
            })
        };
        let mut laid: Vec<(&'static str, ParamValue)> =
            crate::wrapped::short_grass_recipe(STYLE).into_iter().map(|(name, v)| (name, turf(name).unwrap_or(v))).collect();
        laid.extend([
            ("material.grass.wind.strength", F32(3.0)),
            ("material.grass.wind.direction", F32(COMB)),
            ("material.grass.wind.gust", F32(1.0)),
            ("material.grass.wind.gust_speed", F32(0.2)),
            ("material.grass.wind.gust_scale", F32(0.8)),
            ("material.grass.wind.flutter", F32(0.0)),
            // Flat, painted blades: hardly any rounding across their width.
            ("material.grass.round", F32(0.15)),
            ("material.grass.wind.sway", F32(0.05)),
        ]);
        laid
    }
}

#[cfg(test)]
mod gothic_tests {
    use super::gothic::*;

    /// The soil is the slab, its top, cut and clods each in the Gothic loam's
    /// paint, standing on the floor, the patch's size, under the object
    /// budget, the same each time.
    #[test]
    fn gothic_turf_soil_is_a_painted_slab_with_clods_under_the_budget() {
        let parts = soil(lay());
        assert_eq!(parts.len(), 3, "top, cut and clods");
        assert!(parts.iter().all(|p| p.surface.is_some()));
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            for v in &p.mesh.vertices {
                lo = [lo[0].min(v[0]), lo[1].min(v[1]), lo[2].min(v[2])];
                hi = [hi[0].max(v[0]), hi[1].max(v[1]), hi[2].max(v[2])];
            }
        }
        let clods = parts[2].mesh.triangles() / 12;
        println!("gothic-turf triangles={tris} clods={clods} bbox {lo:?} {hi:?}");
        assert!(tris > 40_000 && tris <= 100_000, "{tris}");
        assert!((20..=80).contains(&clods), "{clods} stones and pebbles");
        assert!(lo[1] >= -1e-4, "{lo:?}");
        assert!((hi[0] - lo[0] - lay().side).abs() < 0.05, "{lo:?} {hi:?}");
        assert!(hi[1] > lay().depth, "the thick cut: {hi:?}");
        assert_eq!(super::parts(Some(super::GOTHIC)).map(|p| p.len()).ok(), Some(3));
        assert_eq!(STYLE, "WK16");
        let again = soil(lay());
        assert!(parts.iter().zip(&again).all(|(a, b)| a.mesh.vertices == b.mesh.vertices));
    }

    /// The grass is the short grass's own Gothic recipe laid on the turf:
    /// every name the part sets is still there; no weeds or heads; a pale
    /// tip over a near-black foot; combed by a steady breeze.
    #[test]
    fn gothic_turf_grass_is_the_gothic_short_grass_laid_and_combed() {
        use evani_core::params::ParamValue;
        let part = crate::wrapped::short_grass_recipe(STYLE);
        let laid = grass_recipe();
        assert!(part.iter().all(|(n, _)| laid.iter().any(|(m, _)| m == n)));
        let get = |k: &str| laid.iter().find(|(n, _)| *n == k).map(|(_, v)| *v);
        assert!(matches!(get("material.grass.lawn.weeds"), Some(ParamValue::F32(x)) if x == 0.0));
        assert!(matches!(get("material.grass.wind.flutter"), Some(ParamValue::F32(x)) if x == 0.0));
        let (Some(ParamValue::Color(t)), Some(ParamValue::Color(r))) = (get("material.grass.lawn.tip"), get("material.grass.lawn.root")) else {
            panic!("tip and root colours")
        };
        assert!(t[2] > t[0] && t[0] > r[0] * 8.0, "pale blue-grey tips over dark feet");
    }

    /// No blade stands within the rim: the grass stops short of the cut.
    #[test]
    fn gothic_turf_grass_stops_short_of_the_cut() {
        let l = lay();
        let g = grass_ground(129, l);
        let ring: Vec<f32> = (0..129).flat_map(|k| [g[k], g[128 * 129 + k], g[k * 129], g[k * 129 + 128]]).collect();
        assert!(ring.iter().all(|y| *y == super::photoreal::BURY));
        assert!(g.iter().any(|y| *y > 0.0));
    }

    /// The sward's three grass kinds: troughs and crests cover the sward
    /// between them, each a good part of it; the tufts ring the patches.
    #[test]
    fn gothic_turf_grass_kinds_share_the_sward() {
        let l = lay();
        let count = |g: &[f32]| g.iter().filter(|y| **y > super::photoreal::BURY).count();
        let all = count(&grass_ground(129, l));
        let (sward, crest, tufts) =
            (count(&layer_ground(129, l, Layer::Sward)), count(&layer_ground(129, l, Layer::Crest)), count(&layer_ground(129, l, Layer::Tufts)));
        println!("gothic-turf sward {sward} crest {crest} tufts {tufts} of {all}");
        assert!(sward + crest >= all && sward < all && crest < all, "{sward} {crest} {all}");
        assert!(crest * 5 > all && sward * 5 > all, "{sward} {crest}");
        assert!(tufts > 100 && tufts * 6 < all, "{tufts}");
        let r = kind_recipes();
        assert!(r.iter().any(|(n, _)| n == "material.grass.mud.tip") && r.iter().any(|(n, _)| n == "material.grass.meadow.height"));
    }

    /// The sward covers most of the slab with a few small worn bare patches.
    #[test]
    fn gothic_turf_sward_and_bare_patches() {
        let l = lay();
        let c = cover(l, 129);
        let o = openings(l, 129);
        println!("gothic-turf cover {c:.3} openings {o:?}");
        // About a sixth of the top worn bare, in five or six small patches
        // (and the rim's sliver round them all).
        assert!((0.74..0.88).contains(&c), "cover {c}");
        assert!((6..=8).contains(&o.len()), "{o:?}");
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

    /// The soil is a clean slab: the slab's square, the set depth of cubes at
    /// its straight sides, a step face wherever the top rises over a
    /// neighbour, nothing past its sides or under the floor, every tone of
    /// the loam's two ramps it uses and the moss its own part, under the
    /// object budget, the same each time.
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
        // Every top face, every cut face, every step and the core.
        let faces = CELLS * CELLS + 4 * CELLS * DEPTH + st + 5;
        assert_eq!(tris as usize, faces * 2);
        assert!(tris <= 100_000, "{tris}");
        let top = g.rise.iter().copied().max().unwrap_or(0) as f32 * STEP + DEPTH as f32 * CUBE;
        assert!(lo[1] >= 0.0 && (hi[1] - top).abs() < 1e-5, "{lo:?} {hi:?}");
        let h = SIDE * 0.5;
        assert!(lo[0] >= -h - 1e-5 && hi[0] <= h + 1e-5 && lo[2] >= -h - 1e-5 && hi[2] <= h + 1e-5, "straight sides: {lo:?} {hi:?}");
        assert!(parts.len() >= 13, "both ramps and the moss drawn: {}", parts.len());
        assert_eq!(super::parts(Some(super::VOXEL)).map(|p| p.len()).ok(), Some(parts.len()));
        assert!(super::parts(Some("WK01")).is_err());
        let again = soil(DEPTH);
        assert!(parts.iter().zip(&again).all(|(a, b)| a.mesh.vertices == b.mesh.vertices), "the same slab each time");
    }

    /// The top follows the ground: every cell's top at the set depth and its
    /// rise; the rim level with the cut; broad swells a cube or more high
    /// under the sward; a few worn cubes sunk.
    #[test]
    fn turf_tops_follow_the_ground() {
        let g = ground(Lay::default());
        let t = tops(&soil(DEPTH));
        assert_eq!(t.len(), CELLS * CELLS);
        let level = DEPTH as f32 * CUBE;
        assert!(t.iter().zip(&g.rise).all(|(y, r)| (y - (level + *r as f32 * STEP)).abs() < 1e-5), "the top at each cell's rise");
        for k in 0..CELLS {
            for (i, j) in [(k, 0), (k, CELLS - 1), (0, k), (CELLS - 1, k)] {
                assert!((t[j * CELLS + i] - level).abs() < 1e-5, "the rim level with the cut");
            }
        }
        let swelled = g.rise.iter().zip(&g.sward).filter(|(r, s)| **r >= 2 && s.is_some()).count();
        let sunk = g.rise.iter().filter(|r| **r < 0).count();
        println!("turf-rise swelled={swelled} sunk={sunk} top={}", g.rise.iter().max().unwrap_or(&0));
        assert!(swelled > CELLS * CELLS / 20, "broad swells under the sward: {swelled}");
        assert!(sunk > 10, "a few worn cubes sunk: {sunk}");
        assert!(g.rise.iter().all(|r| (-1..=5).contains(r)));
    }

    /// The composer lays the grass's copies from the mix's own link, and the
    /// sward covers most of the soil, worn open in six to twelve strips
    /// large enough to read, a sixth to a fifth of the top in all, with no
    /// column left standing in them; on the ring round the slab some of the
    /// rim's tufts hang down the cut, never over the rim's top.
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
        assert!((0.78..0.88).contains(&c), "cover {c}");
        let big = open.iter().filter(|n| **n >= 20).count();
        assert!((6..=12).contains(&big), "{big} bare strips that read: {open:?}");
        assert!(strips.iter().all(|s| s.half[0] >= s.half[1] * 2.0), "strips, longer than wide");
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
        // The ring: some tufts hang a cube or two down the cut.
        let level = DEPTH as f32 * CUBE;
        let ring: Vec<f32> = (0..GRASS_CELLS).flat_map(|k| [(k, 0), (k, GRASS_CELLS - 1), (0, k), (GRASS_CELLS - 1, k)]).map(|(i, j)| g[(2 * j + 1) * 129 + 2 * i + 1]).collect();
        let hung = ring.iter().filter(|y| **y != BURY).count();
        println!("turf-drape {hung} of {}", ring.len());
        assert!(hung > ring.len() / 5 && hung < ring.len() * 3 / 4, "{hung}");
        assert!(ring.iter().all(|y| *y == BURY || (*y < level - CUBE * 0.9 && *y > level - CUBE * 2.1)));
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
