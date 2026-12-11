// evani-block mod: feature = "water-waterfalls"

//! Waterfalls, Gothic Hand-Drawn (water-waterfalls; Evani.commons column
//! 201): a tall, stepped cliff of jointed beds with wide curtains of water
//! pouring down it into a broad plunge pool, as its reference shows from the
//! pool's shore. y is up; the face looks to +z; the pool's surface is at
//! [`WATER_Y`].
//!
//! Built from its blocks (`catalog/procedural/blocks.json`
//! `water-waterfalls`), never drawing their content:
//!
//! - **The rock walls** (`rocks-rock-walls`, merged) are the face: the
//!   block's own Gothic output (its jointed beds, ledges and seams in the
//!   linked limestone paint), made by the block's generator at a cliff's
//!   size (its own `length` and `height` params and mesh density knob) and
//!   laid stretch after stretch along the pool's back ([`STRETCHES`]), as
//!   the Gothic cliffs lay them. The rock round the pool is the walls'
//!   own limestone paint.
//! - **The waterfall sheet** (`material:water.waterfall`) is every curtain:
//!   the material's own Gothic heap ([`crate::waterfall_sheet::sheet`]: the
//!   painted curtain, its streaks, its whitewater, runout and spray), at its
//!   mesh density, stretched to the drop and width of each fall
//!   ([`CURTAINS`]), its top at the clifftop, its foot in the pool.
//! - **The clear pool** (`material:water.pool.clear`) is the plunge pool:
//!   the material's own Gothic water finish and its slate bed's paint (read
//!   from [`crate::clear_pool::piece`]), on the pool's surface and its bed.
//!
//! The splashes, the wave foam, the river rocks, the boulders, the moss, the
//! ferns, the shrubs, the birch and pine trees, the distant mountains, the
//! clouds, the sky dome and the distance fog are the scene's parts and
//! copies (the engine's composition), never drawn here.
//!
//! What is the waterfall's own is its land: where the face runs, how high
//! the clifftop stands behind it, and the plunge pool's basin, shores and
//! the flat rock shelf the player stands on.

use evani_procedural::geo::{MeshBuilder, merge, normalize};
use evani_procedural::noise::{fbm2, smoothstep};
use evani_procedural::surface::Surface;
use evani_procedural::{FnAsset, Output, ParamSpec, Part, ProcAsset, Registry, Value, Values};

/// The art style this file draws (Gothic Hand-Drawn).
pub const STYLE: &str = "WK16";
/// The block the face is laid from.
pub const WALLS: &str = "rocks-rock-walls";
/// The pool's surface (m).
pub const WATER_Y: f32 = 0.06;
/// Where the face's lowest bed sits (m): under the pool.
const WALL_FOOT: f32 = -1.6;
/// The land's extent (m): x along the face, z across it (back to front).
pub const SPAN_X: [f32; 2] = [-90.0, 90.0];
pub const SPAN_Z: [f32; 2] = [-50.0, 110.0];
/// The plunge pool: its middle (x, z) and half widths (m).
pub const POOL: [f32; 4] = [6.0, 21.0, 44.0, 26.0];

/// One stretch of the face: the rock walls block's output at its own
/// `length` and `height`, its slab columns (its mesh density knob: `7 + 29 x
/// density` columns a slab), laid with its middle at `x` and its back plane
/// at `z`.
#[derive(Debug, Clone, Copy)]
pub struct Stretch {
    pub x: f32,
    pub z: f32,
    pub length: f32,
    pub height: f32,
    pub columns: f32,
    pub seed: u32,
}

/// The face, left to right as the player sees it: a lower bluff standing
/// forward on the left, the tall middle of the falls, and a second tall run
/// stepped forward on the right.
pub const STRETCHES: [Stretch; 3] = [
    Stretch { x: -33.0, z: 10.0, length: 9.0, height: 1.45, columns: 7.0, seed: 11 },
    Stretch { x: -4.0, z: -1.0, length: 13.0, height: 4.4, columns: 8.0, seed: 23 },
    Stretch { x: 26.0, z: 2.0, length: 11.0, height: 3.8, columns: 7.5, seed: 37 },
];

/// One fall: the waterfall sheet's heap stretched to it. `x` its middle,
/// `width` (m), `top` how far under the clifftop at `x` it starts (m),
/// `out` how far its foot runs out from the face (m), the heap's mesh
/// density.
#[derive(Debug, Clone, Copy)]
pub struct Curtain {
    pub x: f32,
    pub width: f32,
    pub top: f32,
    pub out: f32,
    pub density: f32,
}

/// The falls: the wide main curtain left of the middle and a second,
/// narrower one to its right (a third, thin ribbon down the right-hand run
/// was tried in round 1 and left out: it took the asset over its 100,000
/// triangle budget).
pub const CURTAINS: [Curtain; 2] = [
    Curtain { x: -6.0, width: 16.0, top: 0.6, out: 3.4, density: 0.46 },
    Curtain { x: 10.5, width: 9.5, top: 1.4, out: 2.6, density: 0.38 },
];

/// The waterfall sheet heap's own frame (crate::waterfall_sheet): half its
/// width, its drop, where its lip stands back (z).
const SHEET_HALF: f32 = 2.45;
const SHEET_HEIGHT: f32 = 5.2;
const SHEET_LIP_Z: f32 = -1.32;
/// Under this height the heap is its runout and whitewater lying on the
/// pool, kept at their own height; above it the curtain is stretched.
const SHEET_FLOOR: f32 = 0.12;

/// How deep the wall block's slabs run back from its frame's z = 0 (m).
const WALL_BACK: f32 = 0.7;
/// The thin strip in which the land drops from the clifftop to the pool
/// right behind the walls (m).
const STEP: f32 = 0.06;
/// The clifftop past the walls' ends: its height and how far it dwindles.
const END_TOP: f32 = 6.0;
const END_RUN: f32 = 40.0;
/// The steepest the land may be and still be a shelf (degrees).
const ROCK_SLOPE: f32 = 40.0;

pub(crate) struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &evani_procedural::AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[evani_procedural::REALISM, STYLE]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style != STYLE {
            return self.0.generate(values, seed, style);
        }
        Falls::new(values.density(), seed as u32).output()
    }
}

/// The rock walls block's output for one stretch, moved into the falls'
/// frame, its backing plate left out, its lowest bed at [`WALL_FOOT`].
/// `None`: the block isn't compiled in.
pub fn stretch(s: &Stretch, density: f32, seed: u32) -> Option<Vec<Part>> {
    let r = crate::registry();
    let a = r.get(WALLS)?;
    let specs = Registry::specs(a);
    let d = ((s.columns - 7.0) / 29.0 * density.clamp(0.05, 4.0)).clamp(0.0, 1.0);
    let mut v = Values::defaults(&specs).with_density(d);
    v.set("length", Value::F32(s.length));
    v.set("height", Value::F32(s.height));
    let Output::Parts(parts) = a.generate(&v, u64::from(seed ^ s.seed), STYLE) else { return None };
    let parts: Vec<Part> = parts.into_iter().filter(|p| !(p.mesh.vertices.len() == 4 && p.mesh.indices.len() == 6)).collect();
    let low = parts.iter().flat_map(|p| p.mesh.vertices.iter().map(|v| v[1])).fold(f32::MAX, f32::min);
    let (dx, dy, dz) = (s.x, WALL_FOOT - low, s.z + WALL_BACK);
    Some(
        parts
            .into_iter()
            .map(|mut p| {
                for vtx in &mut p.mesh.vertices {
                    vtx[0] += dx;
                    vtx[1] += dy;
                    vtx[2] += dz;
                }
                p
            })
            .collect(),
    )
}

/// The waterfall sheet's heap for one fall, stretched from the clifftop at
/// `lip` (x, y, z) down into the pool. `None`: the material isn't compiled in.
pub fn curtain(c: &Curtain, lip: [f32; 3], seed: u32) -> Option<Vec<Part>> {
    #[cfg(feature = "material-waterfall-sheet")]
    {
        let parts = crate::waterfall_sheet::sheet(seed ^ crate::waterfall_sheet::SEED, c.density);
        let sx = c.width * 0.5 / SHEET_HALF;
        let sy = (lip[1] - WATER_Y - SHEET_FLOOR).max(0.5) / (SHEET_HEIGHT - SHEET_FLOOR);
        let sz = c.out / (0.41 - SHEET_LIP_Z);
        Some(
            parts
                .into_iter()
                .map(|mut p| {
                    for v in &mut p.mesh.vertices {
                        let y = v[1].min(SHEET_FLOOR) + (v[1] - SHEET_FLOOR).max(0.0) * sy;
                        v[0] = lip[0] + v[0] * sx;
                        v[1] = WATER_Y + y;
                        v[2] = lip[2] + (v[2] - SHEET_LIP_Z) * sz;
                        // The normals follow the stretch.
                        let n = normalize([v[3] / sx, v[4] / sy, v[5] / sz]);
                        v[3] = n[0];
                        v[4] = n[1];
                        v[5] = n[2];
                    }
                    p
                })
                .collect(),
        )
    }
    #[cfg(not(feature = "material-waterfall-sheet"))]
    {
        let _ = (c, lip, seed);
        None
    }
}

/// The clear pool's Gothic water finish and its bed's paint: its sample's
/// surface (the last part) and its largest matte part (the slate basin).
pub fn pool_paints() -> Option<(Surface, Surface)> {
    #[cfg(feature = "material-water-clear-pool")]
    {
        let mut parts = crate::clear_pool::piece(crate::clear_pool::SEED);
        let water = parts.pop()?.surface?;
        let bed = parts.iter().max_by_key(|p| p.mesh.indices.len())?.surface?;
        Some((water, bed))
    }
    #[cfg(not(feature = "material-water-clear-pool"))]
    None
}

/// The waterfall sheet's Gothic paint: its curtain body's own tone (the
/// heap part with the most triangles, at its lowest mesh density) as a
/// glassy finish. `None`: the material isn't compiled in.
pub fn sheet_paint() -> Option<Surface> {
    #[cfg(feature = "material-waterfall-sheet")]
    {
        let parts = crate::waterfall_sheet::sheet(crate::waterfall_sheet::SEED, 0.35);
        let body = parts.iter().max_by_key(|p| p.mesh.indices.len())?;
        let [r, g, b, _] = body.color;
        Some(Surface::hex("", 0.12, 0.0).set_colour(0, [r, g, b]))
    }
    #[cfg(not(feature = "material-waterfall-sheet"))]
    None
}

/// The falls: the face (the walls' parts), the curtains and the land's
/// profile along x.
pub struct Falls {
    pub walls: Vec<Part>,
    pub curtains: Vec<Part>,
    /// Per metre of x from [`SPAN_X`]`[0]`: the walls' top (m) and the z of
    /// the land's step behind them, `None` where no wall stands.
    bins: Vec<Option<(f32, f32)>>,
    /// The same for a stretch standing further back at that x (the tall
    /// middle behind the left bluff, say), `None` where only one stands:
    /// the land behind it is that stretch's own clifftop.
    behind: Vec<Option<(f32, f32)>>,
    /// Where each fall lands on the pool (x, y, z).
    pub landings: Vec<[f32; 3]>,
    seed: u32,
    density: f32,
}

impl Falls {
    pub fn new(density: f32, seed: u32) -> Self {
        let mut walls: Vec<Part> = Vec::new();
        let n = (SPAN_X[1] - SPAN_X[0]) as usize + 1;
        let mut bins: Vec<Option<(f32, f32)>> = vec![None; n];
        let mut behind: Vec<Option<(f32, f32)>> = vec![None; n];
        for s in &STRETCHES {
            let Some(parts) = stretch(s, density, seed) else { continue };
            let back = s.z;
            for p in &parts {
                for vtx in &p.mesh.vertices {
                    let k = (vtx[0] - SPAN_X[0]).round();
                    if k < 0.0 || k >= n as f32 {
                        continue;
                    }
                    let (b, r) = (&mut bins[k as usize], &mut behind[k as usize]);
                    match *b {
                        // The same stretch (or one level with it): its top.
                        Some((top, z)) if (z - back).abs() < 0.01 => *b = Some((top.max(vtx[1]), z)),
                        // A stretch further forward holds the step; the one
                        // it stands in front of keeps its own top behind it.
                        Some(front) if back > front.1 => {
                            *r = Some(front);
                            *b = Some((vtx[1], back));
                        }
                        Some(_) => *r = Some(match *r {
                            Some((top, z)) if (z - back).abs() < 0.01 => (top.max(vtx[1]), z),
                            _ => (vtx[1], back),
                        }),
                        None => *b = Some((vtx[1], back)),
                    }
                }
            }
            for p in parts {
                match walls.iter_mut().find(|w| w.surface == p.surface && w.uvs.is_empty() && p.uvs.is_empty()) {
                    Some(w) => merge(&mut w.mesh, &p.mesh),
                    None => walls.push(p),
                }
            }
        }
        let mut f = Self { walls, curtains: Vec::new(), bins, behind, landings: Vec::new(), seed, density };
        let mut curtains: Vec<Part> = Vec::new();
        for c in &CURTAINS {
            let (top, back, _) = f.profile(c.x);
            // The lip: just in front of the face's furthest ledge there.
            let lip = [c.x, top - c.top, back + WALL_BACK + 0.9];
            f.landings.push([c.x, WATER_Y, lip[2] + c.out]);
            let Some(parts) = curtain(c, lip, seed) else { continue };
            for p in parts {
                match curtains.iter_mut().find(|w| w.color == p.color && w.material == p.material) {
                    Some(w) => merge(&mut w.mesh, &p.mesh),
                    None => curtains.push(p),
                }
            }
        }
        f.curtains = curtains;
        f
    }

    /// The profile at x: the clifftop's height at its edge, the z where the
    /// land steps down, and how wide that step is (m).
    pub fn profile(&self, x: f32) -> (f32, f32, f32) {
        let k = ((x - SPAN_X[0]).round().max(0.0) as usize).min(self.bins.len().saturating_sub(1));
        if let Some(Some((top, z))) = self.bins.get(k) {
            return (top - 0.25, *z, STEP);
        }
        let (mut best, mut at) = (usize::MAX, None);
        for (i, b) in self.bins.iter().enumerate() {
            if let Some(b) = b {
                let d = i.abs_diff(k);
                if d < best {
                    best = d;
                    at = Some(*b);
                }
            }
        }
        let Some((top, z)) = at else { return (END_TOP, 0.0, 8.0) };
        let d = best as f32;
        let t = smoothstep(0.0, END_RUN, d);
        let top = top - 0.25 + (END_TOP - top) * t;
        (top, z - 0.2 * d, STEP + (0.5 * d).min(top * 0.6))
    }

    /// The pool's basin and its shores at (x, z), in front of the face
    /// (`edge`: where the face's step ends).
    pub fn foot(&self, x: f32, z: f32, edge: f32) -> f32 {
        let s = self.seed;
        let [cx, cz, rx, rz] = POOL;
        let e = ((x - cx) / rx).powi(2) + ((z - cz) / rz).powi(2);
        // The bed: deepest in the middle, under the falls too.
        let bed = WATER_Y - 0.35 - 1.3 * (1.0 - e).clamp(0.0, 1.0).sqrt();
        // The shores: a low step of rock out of the water, then shelves.
        let shore = WATER_Y + 0.35 + 0.55 * smoothstep(1.0, 1.9, e) + 0.18 * fbm2(x * 0.09, z * 0.09, s ^ 0x71, 3, 2.0, 0.5);
        // The flat shelf at the near left, where the player's shore runs.
        let shelf = smoothstep(2.0, -4.0, x) * smoothstep(31.0, 37.0, z);
        let t = smoothstep(0.86, 1.04, e).max(shelf);
        let ground = bed + (shore - bed) * t;
        // A rubble apron against the face, under the water.
        let apron = 0.6 * (-(z - edge).max(0.0) / 2.5).exp();
        ground + apron + 0.06 * fbm2(x * 0.6, z * 0.6, s ^ 0x72, 2, 2.0, 0.5)
    }

    /// The clifftop's ground at (x, z): its edge height at the face, rising
    /// gently back.
    pub fn top(&self, x: f32, z: f32, edge: f32, at_edge: f32) -> f32 {
        let s = self.seed;
        let back = (edge - z).max(0.0);
        // Smoothed back from the jagged edge, never above it: the bluff's top
        // stays the bluff's, not the tall middle's next to it.
        let at_edge = at_edge + (self.plateau(x).min(at_edge) - at_edge) * smoothstep(0.0, 6.0, back);
        let swell = 1.6 * fbm2(x * 0.03, z * 0.03, s ^ 0x61, 3, 2.0, 0.5) * smoothstep(0.0, 12.0, back);
        at_edge + 0.05 * back + swell
    }

    /// The clifftop's smooth level at x: the edge heights within 10 m round it.
    pub fn plateau(&self, x: f32) -> f32 {
        let (mut sum, mut n) = (0.0, 0.0);
        for k in -10..=10 {
            sum += self.profile(x + k as f32).0;
            n += 1.0;
        }
        sum / n
    }

    /// The land's height at (x, z).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (at_edge, edge, w) = self.profile(x);
        let lo = self.foot(x, z, edge + w);
        let mut hi = self.top(x, z, edge, at_edge);
        let k = ((x - SPAN_X[0]).round().max(0.0) as usize).min(self.behind.len().saturating_sub(1));
        if let Some(Some((btop, bback))) = self.behind.get(k)
            && z < bback + STEP
        {
            // Behind the stretch further back: its own clifftop.
            let back_hi = self.top(x, z, *bback, (btop - 0.25).max(at_edge));
            let t = ((z - bback) / STEP).clamp(0.0, 1.0);
            hi = back_hi + (hi - back_hi) * t * t * (3.0 - 2.0 * t);
        }
        if z <= edge {
            hi
        } else if z >= edge + w {
            lo
        } else {
            let t = (z - edge) / w;
            hi + (lo - hi) * t * t * (3.0 - 2.0 * t)
        }
    }

    /// Whether the land at (x, z) is the clifftop (behind the face).
    pub fn on_top(&self, x: f32, z: f32) -> bool {
        z < self.profile(x).1
    }

    /// Whether (x, z) is under the pool's water.
    pub fn wet(&self, x: f32, z: f32) -> bool {
        !self.on_top(x, z) && self.height(x, z) < WATER_Y
    }

    /// The land's surface normal at (x, z).
    pub fn normal(&self, x: f32, z: f32) -> [f32; 3] {
        let e = 0.4;
        let dx = self.height(x + e, z) - self.height(x - e, z);
        let dz = self.height(x, z + e) - self.height(x, z - e);
        normalize([-dx, 2.0 * e, -dz])
    }

    fn axis(span: [f32; 2], near: [f32; 2], fine: f32, coarse: f32, extra: &[f32]) -> Vec<f32> {
        let mut out = vec![span[0]];
        let mut t = span[0];
        while t < span[1] {
            let d = if t < near[0] { near[0] - t } else if t > near[1] { t - near[1] } else { 0.0 };
            let step = fine + (coarse - fine) * smoothstep(0.0, 40.0, d);
            t = (t + step).min(span[1]);
            out.push(t);
        }
        out.extend(extra.iter().copied().filter(|e| *e > span[0] && *e < span[1]));
        out.sort_by(f32::total_cmp);
        out.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        out
    }

    /// The land: the pool's bed in the clear pool's slate, the rest in the
    /// walls' limestone.
    pub fn land(&self) -> Vec<Part> {
        let d = self.density.clamp(0.25, 2.0);
        let fine = 2.2 / d.sqrt();
        let mut zs_extra = Vec::new();
        for s in &STRETCHES {
            zs_extra.extend([s.z, s.z + STEP]);
        }
        let xs = Self::axis(SPAN_X, [-52.0, 52.0], fine, 9.0, &[]);
        let zs = Self::axis(SPAN_Z, [-6.0, 52.0], fine, 9.0, &zs_extra);
        let p: Vec<Vec<[f32; 3]>> = zs.iter().map(|&z| xs.iter().map(|&x| [x, self.height(x, z), z]).collect()).collect();
        let (mut rock, mut shelf, mut bed) = (MeshBuilder::new(), MeshBuilder::new(), MeshBuilder::new());
        let cos_rock = ROCK_SLOPE.to_radians().cos();
        let smooth = |q: [f32; 3]| self.normal(q[0], q[2]);
        for j in 0..zs.len().saturating_sub(1) {
            for i in 0..xs.len().saturating_sub(1) {
                let (a, b, c, e) = (p[j][i], p[j][i + 1], p[j + 1][i + 1], p[j + 1][i]);
                for tri in [[a, e, c], [a, c, b]] {
                    let n = face(tri);
                    let under = tri.iter().all(|q| q[1] < WATER_Y - 0.05);
                    if under {
                        let k: Vec<u32> = tri.iter().map(|q| bed.vertex(*q, smooth(*q))).collect();
                        bed.tri(k[0], k[1], k[2]);
                    } else if n[1] < cos_rock {
                        let k: Vec<u32> = tri.iter().map(|q| rock.vertex(*q, n)).collect();
                        rock.tri(k[0], k[1], k[2]);
                    } else {
                        let k: Vec<u32> = tri.iter().map(|q| shelf.vertex(*q, smooth(*q))).collect();
                        shelf.tri(k[0], k[1], k[2]);
                    }
                }
            }
        }
        let stone = wet_limestone();
        let mut out = Vec::new();
        for m in [shelf.finish(), rock.finish()] {
            if m.indices.is_empty() {
                continue;
            }
            match out.iter_mut().find(|p: &&mut Part| p.surface == Some(stone)) {
                Some(p) => merge(&mut p.mesh, &m),
                None => out.push(Part::surfaced(m, stone)),
            }
        }
        let bed = bed.finish();
        if !bed.indices.is_empty() {
            match pool_paints() {
                Some((_, paint)) => out.push(Part::surfaced(bed, paint)),
                None => out.push(Part::surfaced(bed, stone)),
            }
        }
        out
    }

    /// The pool's surface: one sheet over the basin, cut back to the shores
    /// (a cell is kept while any corner is under water), in the clear pool's
    /// finish. `None`: the material isn't compiled in.
    pub fn water(&self) -> Option<Part> {
        let (paint, _) = pool_paints()?;
        let step = 2.0 / self.density.clamp(0.25, 2.0).sqrt();
        let [cx, cz, rx, rz] = POOL;
        let (x0, x1, z0, z1) = (cx - rx * 1.3, cx + rx * 1.3, -6.0, cz + rz * 1.35);
        let nx = ((x1 - x0) / step).ceil() as usize;
        let nz = ((z1 - z0) / step).ceil() as usize;
        let mut b = MeshBuilder::new();
        let mut uv = Vec::new();
        let mut ids = vec![u32::MAX; (nx + 1) * (nz + 1)];
        let at = |i: usize, j: usize| [x0 + (x1 - x0) * i as f32 / nx as f32, z0 + (z1 - z0) * j as f32 / nz as f32];
        let wet: Vec<bool> = (0..=nz).flat_map(|j| (0..=nx).map(move |i| (i, j))).map(|(i, j)| {
            let [x, z] = at(i, j);
            !self.on_top(x, z) && self.height(x, z) < WATER_Y + 0.25
        }).collect();
        for j in 0..nz {
            for i in 0..nx {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                if !c.iter().any(|&(a, b)| wet[b * (nx + 1) + a]) {
                    continue;
                }
                let k: Vec<u32> = c
                    .iter()
                    .map(|&(a, bb)| {
                        let id = &mut ids[bb * (nx + 1) + a];
                        if *id == u32::MAX {
                            let [x, z] = at(a, bb);
                            *id = b.vertex([x, WATER_Y, z], [0.0, 1.0, 0.0]);
                            // The finish's ripples at the reference's scale:
                            // finer than the sample's, stretched across the
                            // view as the pool's are.
                            uv.push([x * 1.4, z * 2.6]);
                        }
                        *id
                    })
                    .collect();
                b.tri(k[0], k[2], k[1]);
                b.tri(k[0], k[3], k[2]);
            }
        }
        let m = b.finish();
        (!m.indices.is_empty()).then(|| Part::surfaced_uv(m, paint, uv))
    }

    /// The whole asset: the land, the face, the pool's water and the
    /// curtains.
    pub fn output(self) -> Output {
        let mut parts = self.land();
        let rock = limestone();
        if let Some(w) = self.water() {
            parts.push(w);
        }
        for w in self.walls {
            match parts.iter_mut().find(|p| p.surface == w.surface && w.surface == Some(rock) && p.uvs.is_empty() && w.uvs.is_empty()) {
                Some(p) => merge(&mut p.mesh, &w.mesh),
                None => parts.push(w),
            }
        }
        parts.extend(self.curtains);
        Output::Parts(parts)
    }
}

/// A triangle's face normal.
fn face(t: [[f32; 3]; 3]) -> [f32; 3] {
    let u = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
    let v = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
    normalize([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]])
}

/// The walls' limestone (the face's own folded Gothic paint).
fn limestone() -> Surface {
    crate::limestone::surface()
}

/// The same limestone soaked by the falls' spray, for the shores, shelves
/// and the clifftop's rock: the walls darken their own runoff stain the
/// same way (its three colours scaled), here further, to the wet slate
/// greys round the reference's pool.
pub fn wet_limestone() -> Surface {
    let finish = limestone();
    (0..3).fold(finish, |paint, k| paint.set_colour(k, finish.colour(k).map(|c| c * 0.3)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_falls_are_within_their_triangle_budget_and_built_from_their_blocks() {
        let f = Falls::new(1.0, 1);
        assert!(!f.walls.is_empty(), "the rock walls block is compiled in");
        let walls: u32 = f.walls.iter().map(|p| p.mesh.triangles()).sum();
        let curtains: u32 = f.curtains.iter().map(|p| p.mesh.triangles()).sum();
        let land: u32 = f.land().iter().map(|p| p.mesh.triangles()).sum();
        let water = f.water().map_or(0, |p| p.mesh.triangles());
        println!("walls {walls} curtains {curtains} land {land} water {water} landings {:?}", f.landings);
        for x in [-40.0, -30.0, -15.0, -6.0, 0.0, 9.5, 20.0, 27.0, 40.0] {
            println!("x {x}: profile {:?}", f.profile(x));
        }
        let o = f.output();
        let n = o.triangles();
        println!("water-waterfalls (WK16): {n} triangles");
        assert!(n < 100_000, "{n} triangles");
        let Output::Parts(ps) = &o else { panic!("parts") };
        assert!(ps.iter().any(|p| p.surface == Some(limestone())), "the face and the shores wear the limestone");
        if cfg!(feature = "material-waterfall-sheet") {
            assert!(ps.iter().any(|p| p.material == "glass"), "the curtains are the waterfall sheet's");
            assert!(sheet_paint().is_some(), "the waterfall sheet has a Gothic paint");
            assert!(crate::linked::surface("material:water.waterfall", STYLE).is_some(), "the link resolves");
            assert!(crate::linked::surface("material:water.pool.clear", STYLE).is_some(), "the link resolves");
        }
    }

    #[test]
    fn the_pool_lies_below_the_face_and_the_shore_holds_the_player() {
        let f = Falls::new(1.0, 1);
        let (top, back, _) = f.profile(-4.0);
        assert!(top > 18.0, "the middle of the face is tall: {top}");
        assert!(f.wet(0.0, back + 12.0), "water in front of the falls");
        assert!(!f.wet(3.0, 50.0), "the player's shore is dry");
        assert!(f.height(3.0, 50.0) < 2.0);
    }

    #[test]
    fn the_realism_style_is_unchanged() {
        let r = crate::registry();
        let Some(a) = r.get("water-waterfalls") else { panic!("compiled in") };
        assert_eq!(a.styles(), &[evani_procedural::REALISM, STYLE]);
        let v = Values::defaults(&Registry::specs(a));
        let o = a.generate(&v, 1, evani_procedural::REALISM);
        assert!(o.triangles() > 0);
        let g = a.generate(&v, 1, STYLE);
        assert_ne!(o.triangles(), g.triangles());
    }
}
