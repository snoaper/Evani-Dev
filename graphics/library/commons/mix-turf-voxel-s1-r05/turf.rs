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
//!   short grass's own voxel grid, `DEPTH` cubes deep, its cut sides straight
//!   and its top level (a turf is cut flat out of the field), every cube a
//!   face of one tone with a fine dark joint round it, the ramp warmed and
//!   lightened as the turf's dry topsoil ([`voxel::TINT`]);
//! * the grass is the library's short grass in its Voxel recipe
//!   ([`crate::wrapped::short_grass_recipe`], column 82), drawn by evani-grass
//!   and laid at the turf's scale ([`voxel::grass_recipe`]: the soil's cube
//!   as its voxel, a low sward of one to three cubes, an olive tint): its
//!   columns stand on the slab's top, and the composer's scattered copies
//!   (`compose::assemble` over the patch, the link's density and scale) say
//!   where the sward grows, with the soil worn open in flat bare patches; its
//!   rim's columns stand at the cut's very edge.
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

    /// The voxel grid both parts stand on (m): the turf's cube, 2.75 cm, so
    /// 64 cubes cross the patch; the short grass is laid with it as its voxel
    /// ([`grass_recipe`]), so a soil cube and a grass column are one size.
    pub const CUBE: f32 = 0.0275;
    /// Cubes along each side of the patch.
    pub const CELLS: usize = 64;
    /// The patch's side (m): 1.76 m.
    pub const SIDE: f32 = CELLS as f32 * CUBE;
    /// Rows of cubes in the slab's cut sides by default.
    pub const DEPTH: usize = 6;
    /// The soil's seed: column 83's own.
    pub const SEED: u32 = 83;
    /// The composer's seed for the grass's copies.
    pub const SCATTER_SEED: u32 = 87;
    /// Where a column outside the sward is set (m below the floor): under
    /// the floor, never seen, and the grass module's flat carpet (drawn at a
    /// patch's lowest point) with it.
    pub const BURY: f32 = -1.0;
    /// The turf's dry topsoil: the loam's tones multiplied by this (linear
    /// red, green, blue), a lighter, warmer brown than the damp loam heap.
    pub const TINT: [f32; 3] = [1.75, 1.7, 1.3];
    /// The dark joint round every cube: how far each face stands in from its
    /// cube's edges (a share of the cube), the slab's dark core showing
    /// between.
    pub const JOINT: f32 = 0.045;

    /// The soil laid at the turf's own tint: what `commons stats` counts.
    pub fn soil(depth: usize) -> Vec<Part> {
        slab(depth, TINT)
    }

    /// One of the loam's tones (an index into [`soil::voxel::TONES`]) as the
    /// turf's paint: the tone multiplied by `tint` (linear), flat and matte,
    /// so a cube's face is one colour.
    fn paint(t: usize, tint: [f32; 3]) -> Surface {
        let c = soil::voxel::TONES.get(t).copied().unwrap_or([60, 45, 40]);
        let lin = [0, 1, 2].map(|k| (srgb_to_linear(c[k]) * tint[k].max(0.0)).min(0.9));
        let mut s = presets::WALL_PAINT_MATTE.seed(SEED.wrapping_add(t as u32));
        for k in 0..3 {
            s = s.set_colour(k, lin);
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
    /// deep, standing on the floor (y = 0) round the origin, its top level
    /// and its four cut sides straight. Every cube's open face is drawn in
    /// its tone (the loam's ramp times `tint`), set in from its edges by
    /// [`JOINT`] over the slab's core (a dark cut tone), so each
    /// cube reads on its own; nothing under the floor is drawn.
    pub fn slab(depth: usize, tint: [f32; 3]) -> Vec<Part> {
        let d = depth.clamp(1, 20);
        let n = CELLS as i32;
        let (h, top, j) = (SIDE * 0.5, d as f32 * CUBE, JOINT * CUBE);
        let mut bins: Vec<Mesh> = (0..20).map(|_| Mesh::default()).collect();
        let at = |i: i32| -h + i as f32 * CUBE;
        // The top: one face per cell.
        for z in 0..n {
            for x in 0..n {
                let (x0, z0) = (at(x) + j, at(z) + j);
                let (x1, z1) = (at(x + 1) - j, at(z + 1) - j);
                if let Some(m) = bins.get_mut(tone(x, z, 0)) {
                    quad(m, [[x0, top, z0], [x1, top, z0], [x1, top, z1], [x0, top, z1]], [0.0, 1.0, 0.0]);
                }
            }
        }
        // The cut sides: one face per cube, row by row from the floor.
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
        // The core the joints show: a box a joint inside the faces.
        let mut core = Mesh::default();
        let (c, ct) = (h - j, top - j);
        quad(&mut core, [[-c, ct, -c], [c, ct, -c], [c, ct, c], [-c, ct, c]], [0.0, 1.0, 0.0]);
        quad(&mut core, [[c, 0.0, -c], [c, 0.0, c], [c, ct, c], [c, ct, -c]], [1.0, 0.0, 0.0]);
        quad(&mut core, [[-c, 0.0, -c], [-c, 0.0, c], [-c, ct, c], [-c, ct, -c]], [-1.0, 0.0, 0.0]);
        quad(&mut core, [[-c, 0.0, c], [c, 0.0, c], [c, ct, c], [-c, ct, c]], [0.0, 0.0, 1.0]);
        quad(&mut core, [[-c, 0.0, -c], [c, 0.0, -c], [c, ct, -c], [-c, ct, -c]], [0.0, 0.0, -1.0]);
        let mut parts: Vec<Part> = bins.into_iter().enumerate().filter(|(_, m)| !m.indices.is_empty()).map(|(t, m)| Part::surfaced(m, paint(t, tint))).collect();
        parts.push(Part::surfaced(core, paint(12, tint)));
        parts
    }

    /// The short grass's Voxel recipe as the turf lays it: the part's own
    /// list ([`crate::wrapped::short_grass_recipe`], column 82) with the
    /// turf's scale and tint set over it: the soil's cube as its voxel, a low
    /// sward one to three cubes high, a column a cube wide, denser for the
    /// smaller cube, every column its own shade, the greens shifted to the
    /// turf's olive and chartreuse.
    pub fn grass_recipe() -> Vec<(&'static str, ParamValue)> {
        use ParamValue::{Color, F32};
        let laid: [(&'static str, ParamValue); 12] = [
            ("material.grass.voxel", F32(CUBE)),
            ("material.grass.lawn.height", F32(0.05)),
            ("material.grass.lawn.height_var", F32(0.55)),
            ("material.grass.lawn.width", F32(CUBE)),
            ("material.grass.lawn.density", F32(520.0)),
            ("material.grass.lawn.root", Color([0.09, 0.12, 0.016])),
            ("material.grass.lawn.tip", Color([0.29, 0.32, 0.05])),
            ("material.grass.lawn.dry", Color([0.42, 0.43, 0.07])),
            ("material.grass.lawn.dryness", F32(0.15)),
            ("material.grass.lawn.soil", Color([0.035, 0.06, 0.008])),
            ("material.grass.lawn.variation", F32(0.95)),
            ("material.grass.lawn.patch_light", F32(0.55)),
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
    /// slab's top, edge to edge, so the rim's columns stand at the cut.
    pub fn grass_half() -> f32 {
        SIDE * 0.5
    }

    /// The soil's top over each cell of the patch (`CELLS` x `CELLS`, row by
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
        /// How much of the ground is worn bare: ten times it is the number
        /// of worn patches (0..1).
        pub wear: f32,
        /// How deep the columns are set into the soil (m): only their tips
        /// show.
        pub sink: f32,
        /// How high the sward swells into low mounds round the larger
        /// copies (m; never more than `sink`, so no column leaves the soil).
        pub mound: f32,
        /// The worn patches' size (m).
        pub patch: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { radius: 0.6, wear: 0.9, sink: 0.014, mound: 0.014, patch: 0.28 }
        }
    }

    /// A worn bare patch: its middle (plan x, z, m), half its size each way
    /// (m) and its own number (its ragged edge's seed).
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Spot {
        pub centre: [f32; 2],
        pub half: [f32; 2],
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

    /// The worn patches: `wear` x 10 of them, each about `patch` across (a
    /// little longer one way than the other), worn where the composer's
    /// copies left the sward thinnest: from a jittered grid of places over
    /// the top (a cube or two in from the rim), thinnest first, each at
    /// least one and a half patches from the others.
    pub fn spots(tufts: &[Instance], lay: Lay) -> Vec<Spot> {
        const K: i32 = 7;
        let count = (lay.wear.clamp(0.0, 1.0) * 10.0).round() as usize;
        let size = lay.patch.clamp(0.05, SIDE * 0.4);
        let r = lay.radius.max(0.05);
        let margin = size * 0.6 + CUBE * 2.0;
        let span = (SIDE - 2.0 * margin).max(CUBE);
        let mut places: Vec<([f32; 2], f32, u32)> = Vec::new();
        for b in 0..K {
            for a in 0..K {
                let jx = hash3(a, b, 11, SCATTER_SEED) - 0.5;
                let jz = hash3(a, b, 12, SCATTER_SEED) - 0.5;
                let x = -SIDE * 0.5 + margin + (a as f32 + 0.5 + jx * 0.8) / K as f32 * span;
                let z = -SIDE * 0.5 + margin + (b as f32 + 0.5 + jz * 0.8) / K as f32 * span;
                places.push(([x, z], thickness(x, z, tufts, r), (b * K + a) as u32));
            }
        }
        places.sort_by(|p, q| p.1.total_cmp(&q.1).then(p.2.cmp(&q.2)));
        let gap = size * 1.5;
        let mut out: Vec<Spot> = Vec::new();
        for (c, _, id) in places {
            if out.len() >= count {
                break;
            }
            if out.iter().all(|s| ((s.centre[0] - c[0]).powi(2) + (s.centre[1] - c[1]).powi(2)).sqrt() >= gap) {
                let w = |k: i32| size * 0.5 * (0.75 + 0.5 * hash3(id as i32, k, 21, SCATTER_SEED));
                out.push(Spot { centre: c, half: [w(0), w(1)], id });
            }
        }
        out
    }

    /// How far (`x`, `z`) lies inside the nearest worn patch: below zero
    /// inside (a rounded square with a ragged edge a cube or two deep),
    /// above it outside.
    fn worn(x: f32, z: f32, spots: &[Spot]) -> f32 {
        spots
            .iter()
            .map(|s| {
                let (dx, dz) = (((x - s.centre[0]) / s.half[0]).abs(), ((z - s.centre[1]) / s.half[1]).abs());
                let d = (dx.powi(3) + dz.powi(3)).cbrt();
                let ragged = (noise::value2(x * 18.0 + s.id as f32 * 3.7, z * 18.0 - s.id as f32 * 1.9, 0x7475_7269) - 0.5) * 0.45;
                d - (1.0 + ragged)
            })
            .fold(f32::MAX, f32::min)
    }

    /// Whether the sward grows over cell (`i`, `j`) and how far its columns
    /// rise there over the set depth (m, whole half-cubes, as the grass's
    /// columns grow): `None` for worn bare soil (a lone column now and then
    /// still stands in a worn patch).
    pub fn sward(i: usize, j: usize, tufts: &[Instance], spots: &[Spot], lay: Lay) -> Option<f32> {
        let half = SIDE * 0.5;
        let (x, z) = (-half + (i as f32 + 0.5) * CUBE, -half + (j as f32 + 0.5) * CUBE);
        let r = lay.radius.max(0.05);
        let mut lift = 0.0_f32;
        let lo = tufts.iter().map(|t| t.scale).fold(1.0_f32, f32::min);
        for t in tufts {
            let d = ((x - t.position[0]).powi(2) + (z - t.position[2]).powi(2)).sqrt() / r;
            if d < 0.55 {
                // The larger copies swell into a low mound.
                let big = ((t.scale - lo) / (1.0 - lo).max(1e-3)).clamp(0.0, 1.0);
                lift = lift.max(big * (1.0 - d / 0.55));
            }
        }
        let w = worn(x, z, spots);
        if w < 0.0 && hash3(i as i32, j as i32, 7, SCATTER_SEED) > 0.03 {
            return None;
        }
        let step = CUBE * 0.5;
        // A ragged edge: a step lower round a worn patch's margin.
        let edge = if w < 0.3 { -step } else { 0.0 };
        // Low swells over a stride, and the mounds.
        let swells = ((noise::value2(x * 2.2 - 7.3, z * 2.2 + 2.9, 0x7475_7268) - 0.5) * 2.4).round() * step;
        let mound = (lift * lay.mound.clamp(0.0, lay.sink.max(0.0)) / step).round() * step;
        Some(edge + swells + mound)
    }

    /// The sward over every cell of the patch (row by row from the -x, -z
    /// corner, x fastest): [`sward`]'s answer for each.
    pub fn sward_map(lay: Lay) -> Vec<Option<f32>> {
        let tufts = tufts(lay.radius);
        let spots = spots(&tufts, lay);
        (0..CELLS * CELLS).map(|k| sward(k % CELLS, k / CELLS, &tufts, &spots, lay)).collect()
    }

    /// The grass's ground over the patch as a height grid for evani-grass
    /// (`n` x `n` samples over the slab's top, row by row from the -x, -z
    /// corner, x fastest; world y, m): every sample the height its cell's
    /// columns stand at, so a column (which stands in the middle of its cell)
    /// rises from its own cell's soil, set `sink` into it and lifted by the
    /// sward's swells; under the floor ([`BURY`]) where the soil is bare.
    /// With `n` = 2 x [`CELLS`] + 1 (129) the samples fall on the cells'
    /// middles and edges, so no column stands between two cells' heights.
    /// `tops` from [`tops`].
    pub fn grass_ground(tops: &[f32], n: usize, lay: Lay) -> Vec<f32> {
        let map = sward_map(lay);
        let cells: Vec<f32> = (0..CELLS * CELLS)
            .map(|k| {
                let top = tops.get(k).copied().unwrap_or(0.0);
                // Never over the soil's top: a column stands in it.
                map.get(k).copied().flatten().map_or(BURY, |up| (top - lay.sink + up).min(top))
            })
            .collect();
        let n = n.clamp(2, 129);
        let mut out = Vec::with_capacity(n * n);
        for r in 0..n {
            for c in 0..n {
                let cell = |t: usize| ((t as f32 / (n - 1) as f32 * CELLS as f32).floor() as usize).min(CELLS - 1);
                out.push(cells.get(cell(r) * CELLS + cell(c)).copied().unwrap_or(BURY));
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

    /// The share of the patch's cells the sward covers.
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

    /// The soil is a clean slab: the patch's square, the set depth of cubes,
    /// nothing past its straight sides or under the floor, every tone of the
    /// loam's two ramps it uses its own part, under the object budget.
    #[test]
    fn turf_soil_is_a_straight_sided_slab() {
        let parts = soil(DEPTH);
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            for v in &p.mesh.vertices {
                lo = [lo[0].min(v[0]), lo[1].min(v[1]), lo[2].min(v[2])];
                hi = [hi[0].max(v[0]), hi[1].max(v[1]), hi[2].max(v[2])];
            }
        }
        println!("turf-soil triangles={tris} parts={} bbox {lo:?} {hi:?}", parts.len());
        // Every top face, every cut face, and the core.
        let faces = CELLS * CELLS + 4 * CELLS * DEPTH + 5;
        assert_eq!(tris as usize, faces * 2);
        assert!(tris <= 100_000, "{tris}");
        assert!(lo[1] >= 0.0 && (hi[1] - DEPTH as f32 * CUBE).abs() < 1e-5, "{lo:?} {hi:?}");
        let h = SIDE * 0.5;
        assert!(lo[0] >= -h - 1e-5 && hi[0] <= h + 1e-5 && lo[2] >= -h - 1e-5 && hi[2] <= h + 1e-5, "straight sides: {lo:?} {hi:?}");
        assert!(parts.len() >= 12, "both ramps drawn: {}", parts.len());
        assert_eq!(super::parts(Some(super::VOXEL)).map(|p| p.len()).ok(), Some(parts.len()));
        assert!(super::parts(Some("WK01")).is_err());
        let again = soil(DEPTH);
        assert!(parts.iter().zip(&again).all(|(a, b)| a.mesh.vertices == b.mesh.vertices), "the same slab each time");
    }

    /// The top is level: every cell's top at the set depth.
    #[test]
    fn turf_tops_are_level() {
        let t = tops(&soil(DEPTH));
        assert_eq!(t.len(), CELLS * CELLS);
        let level = DEPTH as f32 * CUBE;
        assert!(t.iter().all(|y| (y - level).abs() < 1e-5), "a level top");
    }

    /// The composer lays the grass's copies from the mix's own link, and the
    /// sward covers most of the soil, with six to ten worn bare patches
    /// large enough to read, a fifth to a quarter of the top in all.
    #[test]
    fn turf_sward_covers_most_and_leaves_bare_patches() {
        let tufts = tufts(0.0);
        let want = 4.0 * SIDE * SIDE;
        assert!((tufts.len() as f32 - want).abs() < want * 0.3 + 2.0, "{} copies for {want}", tufts.len());
        let c = cover(Lay::default());
        let open = openings(Lay::default());
        println!("turf-cover {c:.3} copies {}", tufts.len());
        println!("turf-openings {open:?}");
        assert!((0.74..0.81).contains(&c), "cover {c}");
        // A patch that reads from the reference view: a hand across or more.
        let big = open.iter().filter(|n| **n >= 25).count();
        assert!((6..=10).contains(&big), "{big} bare patches that read: {open:?}");
        let g = grass_ground(&tops(&soil(DEPTH)), 129, Lay::default());
        assert_eq!(g.len(), 129 * 129);
        assert!(g.iter().any(|y| *y == BURY) && g.iter().any(|y| *y > 0.0));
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
        assert!(g.iter().any(|y| *y == BURY) && g.iter().any(|y| *y > 0.0));
    }
}
