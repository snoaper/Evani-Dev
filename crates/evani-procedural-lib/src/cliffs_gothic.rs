// evani-block mod: feature = "terrain-cliffs"

//! Cliffs, Gothic Hand-Drawn (terrain-cliffs; Evani.commons column 203): a
//! long limestone cliff line as its two-view reference draws one, a layered
//! face of thick and thin beds with ledges, a tall buttress standing out of
//! the line, the clifftop above it rising gently back and the lower ground
//! at its foot falling gently away. y is up; the face looks to +z.
//!
//! Built from its blocks (`catalog/procedural/blocks.json` `terrain-cliffs`),
//! never drawing their content:
//!
//! - **The rock walls** (`rocks-rock-walls`, merged) are the face: the
//!   block's own Gothic output (its jointed beds, ledges, seams and runoff
//!   stains, in the linked limestone paint), made by the block's generator
//!   at a cliff's size (its own `length` and `height` params, its own mesh
//!   density knob) and laid stretch after stretch along the edge
//!   ([`STRETCHES`]). Only the wall's backing plate (the parent rock a
//!   free-standing studio wall needs behind its fissures) is left out: here
//!   the cliff's own rock stands behind it. A build without the block has
//!   no face (the land alone).
//! - **The limestone** (`material:rock.limestone`, a layer on slopes over 40
//!   degrees) is what every steep part of the land wears: the material's
//!   folded Gothic paint ([`crate::limestone::surface`]), the same the walls
//!   wear, so the layer is laid part by part.
//! - **The soil** (the Turf mix's dark loam) is what the gentle land wears:
//!   the folded Gothic loam's body paint ([`crate::soil::gothic::surfaces`]).
//!   The Turf mix's short grass is a cover a scene lays over that ground
//!   (evani-grass), the scree slope, the boulders, the sky dome and the
//!   distance fog are the scene's parts and copies (the engine's composition).
//!
//! What is the cliff's own is its land: where the edge runs, how high the
//! clifftop stands and how it dwindles into a steep slope at both ends past
//! the walls, and the gentle swells of the ground above and below.
//!
//! The frame puts the origin inside the clifftop, [`EDGE`] metres back from
//! the face and below the ground there: the engine's own merge of the rock
//! walls block (one wall at its default size, at the parent's origin) is
//! then buried in the cliff's rock, where a game that composes the asset
//! never sees it; this asset lays the block's faces along its edge itself
//! (the merge places a whole block at its parent's spot, which does not make
//! a cliff line).

use evani_procedural::geo::{MeshBuilder, merge, normalize};
use evani_procedural::noise::{fbm2, smoothstep};
use evani_procedural::surface::Surface;
use evani_procedural::{FnAsset, Output, ParamSpec, Part, ProcAsset, Registry, Value, Values};

/// The art style this file draws (Gothic Hand-Drawn).
pub const STYLE: &str = "WK16";
/// The block the face is laid from.
pub const WALLS: &str = "rocks-rock-walls";
/// How far in front of the origin the face stands (m, +z).
pub const EDGE: f32 = 16.0;
/// The land's extent (m): x along the cliff, z across it (back to front).
pub const SPAN_X: [f32; 2] = [-110.0, 110.0];
pub const SPAN_Z: [f32; 2] = [-70.0, 140.0];

/// One stretch of the face: the rock walls block's output at its own
/// `length` and `height`, its slab columns (its mesh density knob: `7 + 29 x
/// density` columns a slab), laid with its middle at `x` and its back plane
/// `z` metres in front of [`EDGE`].
#[derive(Debug, Clone, Copy)]
pub struct Stretch {
    pub x: f32,
    pub z: f32,
    pub length: f32,
    pub height: f32,
    pub columns: f32,
    pub seed: u32,
}

/// The face, left to right as the cameras see it: a long run of beds, the
/// buttress standing a stride out of the line and a few metres above it, and
/// a second long run stepped back a little.
pub const STRETCHES: [Stretch; 3] = [
    Stretch { x: -27.0, z: -0.6, length: 16.0, height: 3.5, columns: 14.0, seed: 11 },
    Stretch { x: -2.5, z: 1.3, length: 5.6, height: 4.2, columns: 9.0, seed: 23 },
    Stretch { x: 21.0, z: 0.0, length: 16.0, height: 3.3, columns: 14.0, seed: 37 },
];

/// How deep the wall block's slabs run back from its frame's z = 0 (m): its
/// beds are closed at z = -0.68, its backing plate at -0.67.
const WALL_BACK: f32 = 0.7;
/// The thin strip in which the land drops from the clifftop to the foot
/// right behind the walls (m).
const STEP: f32 = 0.06;
/// The clifftop past the walls' ends: how high its edge is where the land
/// dwindles to (m over the foot) and how far out it gets there (m).
const END_TOP: f32 = 5.0;
const END_RUN: f32 = 45.0;
/// The steepest the land may be and still be soil (degrees): the limestone
/// layer's own slope term (blocks.json: slope over 40).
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
        Cliff::new(values.density(), seed as u32).output()
    }
}

/// The rock walls block's output for one stretch, moved into the cliff's
/// frame, its backing plate left out. `None`: the block isn't compiled in.
pub fn stretch(s: &Stretch, density: f32, seed: u32) -> Option<Vec<Part>> {
    let r = crate::registry();
    let a = r.get(WALLS)?;
    let specs = Registry::specs(a);
    let d = ((s.columns - 7.0) / 29.0 * density.clamp(0.05, 4.0)).clamp(0.0, 1.0);
    let mut v = Values::defaults(&specs).with_density(d);
    v.set("length", Value::F32(s.length));
    v.set("height", Value::F32(s.height));
    let Output::Parts(parts) = a.generate(&v, u64::from(seed ^ s.seed), STYLE) else { return None };
    let (dx, dz) = (s.x, EDGE + s.z + WALL_BACK);
    Some(
        parts
            .into_iter()
            // The backing plate: one quad.
            .filter(|p| !(p.mesh.vertices.len() == 4 && p.mesh.indices.len() == 6))
            .map(|mut p| {
                for vtx in &mut p.mesh.vertices {
                    vtx[0] += dx;
                    vtx[2] += dz;
                }
                p
            })
            .collect(),
    )
}

/// The cliff: its face (the walls' parts) and the land's profile along x.
pub struct Cliff {
    pub walls: Vec<Part>,
    /// Per metre of x from [`SPAN_X`]`[0]`: the walls' top (m) and the z of
    /// the land's step behind them, `None` where no wall stands.
    bins: Vec<Option<(f32, f32)>>,
    seed: u32,
    density: f32,
}

impl Cliff {
    pub fn new(density: f32, seed: u32) -> Self {
        let mut walls: Vec<Part> = Vec::new();
        let n = (SPAN_X[1] - SPAN_X[0]) as usize + 1;
        let mut bins: Vec<Option<(f32, f32)>> = vec![None; n];
        for s in &STRETCHES {
            let Some(parts) = stretch(s, density, seed) else { continue };
            let back = EDGE + s.z;
            for p in &parts {
                for vtx in &p.mesh.vertices {
                    let k = (vtx[0] - SPAN_X[0]).round();
                    if k < 0.0 || k >= n as f32 {
                        continue;
                    }
                    let b = &mut bins[k as usize];
                    *b = Some(match *b {
                        // The stretch furthest out holds the step.
                        Some((top, z)) => (top.max(vtx[1]), z.max(back)),
                        None => (vtx[1], back),
                    });
                }
            }
            for p in parts {
                match walls.iter_mut().find(|w| w.surface == p.surface && w.uvs.is_empty() && p.uvs.is_empty()) {
                    Some(w) => merge(&mut w.mesh, &p.mesh),
                    None => walls.push(p),
                }
            }
        }
        Self { walls, bins, seed, density }
    }

    /// The profile at x: the clifftop's height at its edge, the z where the
    /// land steps down, and how wide that step is (m).
    pub fn profile(&self, x: f32) -> (f32, f32, f32) {
        let k = ((x - SPAN_X[0]).round().max(0.0) as usize).min(self.bins.len().saturating_sub(1));
        if let Some(Some((top, z))) = self.bins.get(k) {
            return (top - 0.25, *z, STEP);
        }
        // Past the walls: the nearest wall bin, the land dwindling from it.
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
        let Some((top, z)) = at else { return (END_TOP, EDGE, 8.0) };
        let d = best as f32;
        let t = smoothstep(0.0, END_RUN, d);
        let top = top - 0.25 + (END_TOP - top) * t;
        // The edge curls back and the drop opens into a steep slope.
        (top, z - 0.18 * d - 0.004 * d * d, STEP + (0.45 * d).min(top * 0.55))
    }

    /// The foot's ground at (x, z): gentle swells, a low bank against the
    /// face, falling gently away out front.
    pub fn foot(&self, x: f32, z: f32, edge: f32) -> f32 {
        let s = self.seed;
        let swell = 0.9 * fbm2(x * 0.035, z * 0.035, s ^ 0x51, 3, 2.0, 0.5) + 0.25 * fbm2(x * 0.2, z * 0.2, s ^ 0x52, 2, 2.0, 0.5);
        let bank = 1.2 * (-(z - edge).max(0.0) / 9.0).exp();
        let away = -0.06 * (z - edge - 30.0).max(0.0);
        swell + bank + away
    }

    /// The clifftop's ground at (x, z): its edge height at the face, rising
    /// gently back with broad swells.
    pub fn top(&self, x: f32, z: f32, edge: f32, at_edge: f32) -> f32 {
        let s = self.seed;
        let back = (edge - z).max(0.0);
        // The walls' jagged top only at the edge; a few metres back the
        // clifftop is the smooth level of the stretch round it.
        let at_edge = at_edge + (self.plateau(x) - at_edge) * smoothstep(0.0, 6.0, back);
        let swell = 1.4 * fbm2(x * 0.03, z * 0.03, s ^ 0x61, 3, 2.0, 0.5) * smoothstep(0.0, 12.0, back);
        at_edge + 0.07 * back + swell + 0.2 * fbm2(x * 0.25, z * 0.25, s ^ 0x62, 2, 2.0, 0.5) * smoothstep(0.0, 3.0, back)
    }

    /// The clifftop's smooth level at x: the edge heights within 12 m round
    /// it, averaged.
    pub fn plateau(&self, x: f32) -> f32 {
        let (mut sum, mut n) = (0.0, 0.0);
        for k in -12..=12 {
            sum += self.profile(x + k as f32).0;
            n += 1.0;
        }
        sum / n
    }

    /// The land's height at (x, z).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (at_edge, edge, w) = self.profile(x);
        let lo = self.foot(x, z, edge + w);
        let hi = self.top(x, z, edge, at_edge);
        if z <= edge {
            hi
        } else if z >= edge + w {
            lo
        } else {
            let t = (z - edge) / w;
            hi + (lo - hi) * t * t * (3.0 - 2.0 * t)
        }
    }

    /// Whether the land at (x, z) is the clifftop (behind the edge).
    pub fn on_top(&self, x: f32, z: f32) -> bool {
        z < self.profile(x).1
    }

    /// The land's surface normal at (x, z).
    pub fn normal(&self, x: f32, z: f32) -> [f32; 3] {
        let e = 0.4;
        let dx = self.height(x + e, z) - self.height(x - e, z);
        let dz = self.height(x, z + e) - self.height(x, z - e);
        normalize([-dx, 2.0 * e, -dz])
    }

    /// The land's grid lines along one axis: `fine` m apart over `near`,
    /// opening to `coarse` m at the ends, plus the given extra lines.
    fn axis(span: [f32; 2], near: [f32; 2], fine: f32, coarse: f32, extra: &[f32]) -> Vec<f32> {
        let mut out = vec![span[0]];
        let mut t = span[0];
        while t < span[1] {
            let d = if t < near[0] { near[0] - t } else if t > near[1] { t - near[1] } else { 0.0 };
            let step = fine + (coarse - fine) * smoothstep(0.0, 50.0, d);
            t = (t + step).min(span[1]);
            out.push(t);
        }
        out.extend(extra.iter().copied().filter(|e| *e > span[0] && *e < span[1]));
        out.sort_by(f32::total_cmp);
        out.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        out
    }

    /// The land: steep ground in the limestone, the rest in the loam.
    pub fn land(&self) -> Vec<Part> {
        let d = self.density.clamp(0.25, 2.0);
        let fine = 1.3 / d.sqrt();
        let mut zs_extra = Vec::new();
        for s in &STRETCHES {
            let z = EDGE + s.z;
            zs_extra.extend([z, z + STEP]);
        }
        let xs = Self::axis(SPAN_X, [-58.0, 58.0], fine, 6.0, &[]);
        let zs = Self::axis(SPAN_Z, [EDGE - 14.0, EDGE + 40.0], fine, 6.5, &zs_extra);
        let p: Vec<Vec<[f32; 3]>> = zs.iter().map(|&z| xs.iter().map(|&x| [x, self.height(x, z), z]).collect()).collect();
        let (mut rock, mut soil) = (MeshBuilder::new(), MeshBuilder::new());
        let cos_rock = ROCK_SLOPE.to_radians().cos();
        let smooth = |q: [f32; 3]| self.normal(q[0], q[2]);
        for j in 0..zs.len().saturating_sub(1) {
            for i in 0..xs.len().saturating_sub(1) {
                let (a, b, c, e) = (p[j][i], p[j][i + 1], p[j + 1][i + 1], p[j + 1][i]);
                for tri in [[a, e, c], [a, c, b]] {
                    let n = face(tri);
                    if n[1] < cos_rock {
                        let k: Vec<u32> = tri.iter().map(|q| rock.vertex(*q, n)).collect();
                        rock.tri(k[0], k[1], k[2]);
                    } else {
                        let k: Vec<u32> = tri.iter().map(|q| soil.vertex(*q, smooth(*q))).collect();
                        soil.tri(k[0], k[1], k[2]);
                    }
                }
            }
        }
        let mut out = Vec::new();
        let soil = soil.finish();
        if !soil.indices.is_empty() {
            out.push(Part::surfaced(soil, loam()));
        }
        let rock = rock.finish();
        if !rock.indices.is_empty() {
            out.push(Part::surfaced(rock, limestone()));
        }
        out
    }

    /// The whole asset: the face and the land, the face's parts first.
    pub fn output(self) -> Output {
        let mut parts = self.land();
        let rock = limestone();
        for w in self.walls {
            // The walls' own limestone joins the land's steep ground (one
            // draw); their stain stays a part of its own.
            match parts.iter_mut().find(|p| p.surface == w.surface && w.surface == Some(rock) && p.uvs.is_empty() && w.uvs.is_empty()) {
                Some(p) => merge(&mut p.mesh, &w.mesh),
                None => parts.push(w),
            }
        }
        Output::Parts(parts)
    }
}

/// A triangle's face normal (up-facing for a counter-clockwise triangle seen
/// from above).
fn face(t: [[f32; 3]; 3]) -> [f32; 3] {
    let u = [t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]];
    let v = [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]];
    normalize([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]])
}

/// The limestone's folded Gothic paint (the layer's material).
fn limestone() -> Surface {
    crate::limestone::surface()
}

/// The dark loam's folded Gothic paint, its body (the Turf mix's soil).
fn loam() -> Surface {
    crate::soil::gothic::surfaces(crate::soil::SEED)[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(o: &Output) -> u64 {
        u64::from(o.triangles())
    }

    #[test]
    fn the_cliff_is_within_its_triangle_budget_and_built_from_the_walls() {
        let c = Cliff::new(1.0, 1);
        assert!(!c.walls.is_empty(), "the rock walls block is compiled in");
        let o = c.output();
        let n = tris(&o);
        println!("terrain-cliffs (WK16): {n} triangles");
        assert!(n < 100_000, "{n} triangles");
        let Output::Parts(ps) = &o else { panic!("parts") };
        assert!(ps.iter().any(|p| p.surface == Some(limestone())), "the face and the steep land wear the limestone");
        assert!(ps.iter().any(|p| p.surface == Some(loam())), "the gentle land wears the loam");
    }

    #[test]
    fn the_clifftop_stands_over_the_foot_and_the_origin_is_buried() {
        let c = Cliff::new(1.0, 1);
        let top = c.height(0.0, EDGE - 4.0);
        let foot = c.height(0.0, EDGE + 12.0);
        assert!(top - foot > 15.0, "top {top} foot {foot}");
        // The engine's merge puts one default wall (about 6 m tall) at the origin.
        assert!(c.height(0.0, 0.0) > 7.0, "{}", c.height(0.0, 0.0));
        // Past the walls the land dwindles.
        let far = c.height(-100.0, EDGE - 10.0) - c.height(-100.0, EDGE + 20.0);
        assert!(far < top - foot, "{far}");
    }

    #[test]
    fn the_realism_style_is_unchanged() {
        let r = crate::registry();
        let Some(a) = r.get("terrain-cliffs") else { panic!("compiled in") };
        assert_eq!(a.styles(), &[evani_procedural::REALISM, STYLE]);
        let v = Values::defaults(&Registry::specs(a));
        let o = a.generate(&v, 1, evani_procedural::REALISM);
        assert!(o.triangles() > 0);
        let g = a.generate(&v, 1, STYLE);
        assert_ne!(o.triangles(), g.triangles());
    }
}
