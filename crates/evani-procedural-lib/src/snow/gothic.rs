//! Fresh powder snow in the Gothic Hand-Drawn style (`WK16`, Evani.commons
//! column 232, 2026-12-04): the catalogue's `ground.snow.fresh` as its locked
//! reference draws it, a broad, low drift of powder swept by the wind into
//! rows of soft crests, drawn in ink. Adapted from the photoreal heap
//! ([`super::heap`], column 76), whose powder paint, crystals and clumps it
//! reuses.
//!
//! What is real geometry:
//!
//! - **The body**: a wide oval drift (about a metre long and two thirds of
//!   one deep) with a lobed outline, a low mound under rows of wind crests.
//!   Each crest is a sastrugi profile: a long gentle rise on the windward
//!   side and a short steep fall on the lee, so its top edge stands out
//!   against the hollow behind it, as the reference's crest lines do. The
//!   crests run along the drift's length on gently curving flow lines and
//!   swell and fade along it.
//! - **The hatching**: the body's rows of corners follow those flow lines,
//!   and every third row stands a little proud of the surface as a fine
//!   ridge, in long broken strokes, strongest on the crests' lee faces and
//!   in the hollows (where a pen hatches shade) and faint on the lit tops.
//!   The engine's ink outline draws a convex crease as a line, so the ridges
//!   read as the style's pen hatching along the snow's flow, at any light,
//!   and they shade as real grooves too.
//! - **The rim**: the drift ends in a rounded wall about two centimetres
//!   high, under a frill of clumps of powder (soft lumps with crystals
//!   standing off them), two or three deep, with crumbs scattered on the
//!   floor round it.
//!
//! The paint is the photoreal heap's powder ([`super::surface`]) in the
//! Gothic palette: a cold blue-white with slate-blue shade, the style's pale
//! highlights on the crystals.

use super::*;

/// The drift's half length (m, along x) and half depth (along z).
pub const HALF_LONG: f32 = 0.5;
pub const HALF_DEEP: f32 = 0.31;
/// The drift's seed by default.
pub const SEED: u32 = 232;

/// The mound under the crests (m): its height at the middle.
const MOUND: f32 = 0.04;
/// The rim's wall (m): how high the snow stands just inside its edge.
const RIM: f32 = 0.017;
/// The crests' height (m) where they are fullest, and their spacing across
/// the flow (m).
const CREST: f32 = 0.046;
const WAVE: f32 = 0.125;
/// Where a crest's top stands in its wave (0..1): the windward rise is this
/// long, the lee fall the rest.
const TOP: f32 = 0.74;
/// A hatching ridge's height (m) where it is strongest, and how many rows of
/// corners apart the ridges stand.
const RIDGE: f32 = 0.003;
const RIDGE_EVERY: usize = 3;
/// The share of each wave's rows of corners on its steep lee face.
const LEE_ROWS: f32 = 0.45;
/// The body's corners: along the drift and across the flow.
const ALONG: usize = 176;
const ACROSS: usize = 320;
/// How many clumps stand in the frill and how many crumbs lie on the floor.
const FRILL: usize = 820;
const CRUMBS: usize = 170;

/// The Gothic powder's colours (sRGB bytes): the body's snow, its shade and
/// the crystals' pale highlight.
pub const SNOW: [u8; 3] = [214, 222, 242];
pub const SHADE: [u8; 3] = [132, 148, 190];
pub const CRYSTAL: [u8; 3] = [248, 250, 255];

/// The Gothic powder as a paint: the photoreal powder in the Gothic palette.
pub fn surface(seed: u32) -> Surface {
    col(
        col(col(super::surface(seed), 0, SNOW), 1, SHADE),
        2,
        CRYSTAL,
    )
}

/// The paint of each part (index = [`Tone`]): the body, and the loose snow
/// (the frill and the crumbs) a little brighter, as the reference's rim.
pub fn surfaces(seed: u32) -> [Surface; TONES] {
    [surface(seed), col(surface(seed ^ 0x5f), 0, [226, 232, 248])]
}

/// The drift: its size and seed.
#[derive(Debug, Clone, Copy)]
struct Drift {
    /// Its size over the default.
    k: f32,
    seed: u32,
}

impl Drift {
    /// How far the flow line through (x, z) is bent at x (m, default size):
    /// the crests curve gently along the drift, as wind-swept rows do.
    fn warp(&self, x: f32) -> f32 {
        let s = self.seed;
        0.045 * (x * 3.3 + 0.7).sin() + 0.022 * perlin2(x * 4.4, 1.3, s ^ 0x51)
    }

    /// The outline's reach at heading `a` (1 on the plain oval): lobes of a
    /// hand's width and of a few fingers'.
    fn reach(&self, a: f32) -> f32 {
        let s = self.seed;
        let (c, d) = (a.cos(), a.sin());
        1.0 + 0.075 * perlin2(c * 1.7 + 2.0, d * 1.7, s ^ 0x61)
            + 0.032 * perlin2(c * 5.0, d * 5.0 + 3.0, s ^ 0x62)
            + 0.012 * perlin2(c * 13.0 + 1.0, d * 13.0, s ^ 0x63)
    }

    /// How far out (x, z) is (m, default size): 0 at the middle, 1 on the
    /// outline, more beyond.
    fn out(&self, x: f32, z: f32) -> f32 {
        let (u, v) = (x / HALF_LONG, z / HALF_DEEP);
        let r = (u * u + v * v).sqrt();
        if r < 1e-6 {
            return 0.0;
        }
        r / self.reach(v.atan2(u))
    }

    /// The point on the outline at heading `a`, scaled by `t` (m, default
    /// size).
    fn spot(&self, a: f32, t: f32) -> (f32, f32) {
        let r = t * self.reach(a);
        (HALF_LONG * r * a.cos(), HALF_DEEP * r * a.sin())
    }

    /// The crest profile over a wave's phase `t` (0..1): a long gentle
    /// windward rise to the top at [`TOP`], a short steep lee fall; 0..1.
    fn crest(t: f32) -> f32 {
        if t < TOP {
            let q = t / TOP;
            q * q * (3.0 - 2.0 * q) * (0.35 + 0.65 * q)
        } else {
            let q = (t - TOP) / (1.0 - TOP);
            let f = 1.0 - q;
            f * f * (1.6 - 0.6 * f)
        }
    }

    /// How far the crests' rows are nudged (in waves) at x and phase `p`, so
    /// they wander, split and close up a little: slow along the phase, so a
    /// row of the body never folds back on the next.
    fn nudge(&self, x: f32, p: f32) -> f32 {
        let s = self.seed;
        0.55 * perlin2(x * 2.6 + 4.0, p * 0.3, s ^ 0x31)
            + 0.15 * perlin2(x * 6.0, p * 0.8 + 2.0, s ^ 0x33)
    }

    /// The flow coordinate (m) of phase `p` at x: the body's rows are lines
    /// of one phase, so they follow the crests exactly.
    fn flow(&self, x: f32, p: f32) -> f32 {
        WAVE * (p - 0.4 - self.nudge(x, p))
    }

    /// The crests' phase at (x, flow w): [`Self::flow`] turned round.
    fn phase(&self, x: f32, w: f32) -> f32 {
        let mut p = w / WAVE + 0.4;
        for _ in 0..8 {
            p = w / WAVE + 0.4 + self.nudge(x, p);
        }
        p
    }

    /// The body's rows, spread evenly in `u`, as crest phases: the short
    /// steep lee face of each wave gets [`LEE_ROWS`] of its rows, so it is
    /// as finely built (and as densely hatched) as the long rise.
    fn rows_to_phase(u: f32) -> f32 {
        let f = u.floor();
        let q = u - f;
        let rise = 1.0 - LEE_ROWS;
        f + if q < rise {
            q / rise * TOP
        } else {
            TOP + (q - rise) / LEE_ROWS * (1.0 - TOP)
        }
    }

    /// The smooth surface at (x, flow w) (m, default size), as (height, lee).
    fn smooth(&self, x: f32, w: f32) -> (f32, f32) {
        self.smooth_at(x, w, self.phase(x, w))
    }

    /// The smooth surface at (x, flow w) and crest phase `phase` (m, default
    /// size), as (height, lee): height over the floor (under 0: no snow
    /// stands there), and how much of a crest's lee face and hollow the
    /// point is on (0..1).
    fn smooth_at(&self, x: f32, w: f32, phase: f32) -> (f32, f32) {
        let s = self.seed;
        let z = w - self.warp(x);
        let e = self.out(x, z);
        if e > 1.0 {
            return (-0.004 * (1.0 + (e - 1.0) * 20.0), 0.0);
        }
        let dome = (1.0 - e * e).max(0.0).powf(0.6);
        // Higher towards the back, with a broad swell off to one side.
        let back = 1.0 - 0.35 * (z / HALF_DEEP)
            + 0.3
                * smoothstep(
                    0.35,
                    0.0,
                    ((x - 0.2) / HALF_LONG).hypot((z + 0.12) / HALF_DEEP),
                );
        let mound = MOUND
            * dome
            * back
            * (1.0 + 0.35 * fbm(x * 3.0 + 1.7, z * 3.0 - 2.3, s ^ 0x21, 2, 2.0, 0.5));
        // The rim: a rounded wall just inside the outline.
        let wall = RIM * smoothstep(1.0, 0.9, e);
        // The crests: each swells and fades along its length.
        // The steep lee faces turn towards +z (the reference view's side), so
        // the hatched shade lies under each bright crest, as drawn.
        let t = phase - phase.floor();
        let swell = 0.5 + 0.5 * perlin2(x * 2.4, phase * 0.37 + 1.1, s ^ 0x32);
        let full = smoothstep(0.98, 0.72, e);
        let amp = CREST * (0.35 + 0.65 * swell) * full;
        let waves = amp * (Self::crest(t) - 0.3);
        let lee = if t >= TOP {
            1.0
        } else {
            smoothstep(0.45, 0.0, t)
        } * full;
        let height = (mound + wall).max(RIM * 0.4 * (1.0 - e)) + waves.max(-0.6 * (mound + wall));
        (height, lee)
    }

    /// The hatching ridge's height (m, default size) at row `j`, x and phase
    /// `w`.
    fn ridge(&self, j: usize, x: f32, w: f32, lee: f32) -> f32 {
        if !j.is_multiple_of(RIDGE_EVERY) {
            return 0.0;
        }
        let s = self.seed;
        // Long strokes broken here and there along the flow, each its own
        // weight.
        let stroke = smoothstep(
            -0.5,
            0.05,
            perlin2(x * 12.0 + j as f32 * 0.37, w * 0.25, s ^ 0x71),
        );
        let weight = 0.55 + 0.45 * perlin2(x * 3.0, j as f32 * 0.21, s ^ 0x72).abs();
        RIDGE * stroke * weight * (0.45 + 0.55 * lee)
    }

    /// The body: rows of corners along the crests (lines of one phase), every
    /// third row a hatching ridge; drawn wherever snow stands above the floor, smooth
    /// across its faces (a corner's normal from its neighbours' heights).
    fn body(&self, density: f32, m: &mut Mesh) {
        let d = density.clamp(0.25, 2.0).sqrt();
        let (ni, nj) = (
            ((ALONG as f32 * d) as usize).max(16),
            ((ACROSS as f32 * d) as usize).max(16 * RIDGE_EVERY),
        );
        let (xh, wh) = (HALF_LONG * 1.12, HALF_DEEP * 1.18 + 0.07);
        // The phases that cover the flow's span, with room for the nudge.
        let (p0, p1) = (-wh / WAVE + 0.4 - 0.75, wh / WAVE + 0.4 + 0.75);
        let (sx, sp) = (2.0 * xh / ni as f32, (p1 - p0) / nj as f32);
        let w1 = ni + 1;
        let k = self.k;
        let ps: Vec<[f32; 3]> = (0..w1 * (nj + 1))
            .map(|q| {
                let (i, j) = (q % w1, q / w1);
                let x = -xh + i as f32 * sx;
                let p = Self::rows_to_phase(p0 + j as f32 * sp);
                let w = self.flow(x, p);
                let (h, lee) = self.smooth_at(x, w, p);
                let y = if h > 0.0 {
                    h + self.ridge(j, x, p, lee) * smoothstep(0.004, 0.012, h)
                } else {
                    h
                };
                [x * k, y * k, (w - self.warp(x)) * k]
            })
            .collect();
        let at = |i: usize, j: usize| ps[j * w1 + i];
        // A corner's normal across its neighbours on each side (the grid is
        // sheared, so the two ways are taken from the points themselves).
        let normal = |i: usize, j: usize| {
            let (i0, i1) = (i.saturating_sub(1), (i + 1).min(ni));
            let (j0, j1) = (j.saturating_sub(1), (j + 1).min(nj));
            let a = sub(at(i1, j), at(i0, j));
            let b = sub(at(i, j1), at(i, j0));
            let mut n = norm(cross(b, a));
            if n[1] < 0.0 {
                n = scale(n, -1.0);
            }
            n
        };
        for j in 0..nj {
            for i in 0..ni {
                let (a, b, c, dd) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                if a[1].max(b[1]).max(c[1]).max(dd[1]) <= 0.0 {
                    continue;
                }
                let (na, nb, nc, nd) = (
                    normal(i, j),
                    normal(i + 1, j),
                    normal(i, j + 1),
                    normal(i + 1, j + 1),
                );
                // Split along the diagonal that bends less.
                if (a[1] - dd[1]).abs() <= (b[1] - c[1]).abs() {
                    tri(m, [a, c, dd], [na, nc, nd]);
                    tri(m, [a, dd, b], [na, nd, nb]);
                } else {
                    tri(m, [a, c, b], [na, nc, nb]);
                    tri(m, [b, c, dd], [nb, nc, nd]);
                }
            }
        }
    }

    /// The surface height at (x, z) (m at the drift's size), without the
    /// hatching: where a clump stands.
    fn height(&self, x: f32, z: f32) -> f32 {
        let (x, z) = (x / self.k, z / self.k);
        self.smooth(x, z + self.warp(x)).0 * self.k
    }

    /// The way out from the middle at (x, z), along the floor (unit).
    fn outward(&self, x: f32, z: f32) -> [f32; 3] {
        norm([
            x / (HALF_LONG * HALF_LONG),
            0.0,
            z / (HALF_DEEP * HALF_DEEP),
        ])
    }

    /// The frill: clumps of powder on the outline and a little either side,
    /// in groups with gaps between them, most small, a few large, each a
    /// soft lump with a few crystals off it, sunk a little into the wall and
    /// leaning out over the floor.
    fn frill(&self, density: f32, m: &mut Mesh) {
        let k = self.k;
        let mut rng = Rng(hash(self.seed ^ 0xc257));
        let want = (FRILL as f32 * density.clamp(0.25, 2.0)).round() as usize;
        let (mut made, mut tries) = (0usize, 0usize);
        while made < want && tries < want * 40 {
            tries += 1;
            let a = rng.range(0.0, TAU);
            // As many to a finger's width of rim on the long side as on the
            // short one.
            let ds = (HALF_LONG * a.sin()).hypot(HALF_DEEP * a.cos());
            if rng.unit() * HALF_LONG > ds {
                continue;
            }
            let t = 1.0 + 0.045 * (rng.unit() + rng.unit() - 1.0) * 1.6;
            let (x, z) = self.spot(a, t);
            let group =
                0.4 + 0.6 * smoothstep(-0.2, 0.25, perlin2(x * 30.0, z * 30.0, self.seed ^ 0x41));
            if rng.unit() > group {
                continue;
            }
            made += 1;
            let (x, z) = (x * k, z * k);
            let g = self.height(x, z).max(0.0);
            let out = self.outward(x, z);
            let share = rng.unit();
            let r = k * (0.0022 + 0.0068 * share * share);
            let frost = Frost {
                lean: norm([out[0] * 0.35, 0.94, out[2] * 0.35]),
                floor: 0.0002 * k,
            };
            let c = [
                x + out[0] * 0.3 * r,
                (g + 0.4 * r).min(g + r),
                z + out[2] * 0.3 * r,
            ];
            self.lump(&frost, m, &mut rng, c, r);
        }
    }

    /// A clump of powder round `c`, `r` in radius: a soft lump of twenty
    /// faces, lower than wide, its corners uneven, with two to four
    /// crystals standing off it.
    fn lump(&self, frost: &Frost, m: &mut Mesh, rng: &mut Rng, c: [f32; 3], r: f32) {
        let lift = |q: [f32; 3]| [q[0], q[1].max(frost.floor), q[2]];
        let soft = |q: [f32; 3]| norm(add(scale(norm(sub(q, c)), 0.8), frost.lean));
        let mut ps = [[0.0f32; 3]; 12];
        for (q, v) in ps.iter_mut().zip(LUMP) {
            let s = r * rng.range(0.75, 1.25);
            *q = lift([c[0] + v[0] * s, c[1] + 0.75 * v[1] * s, c[2] + v[2] * s]);
        }
        for f in LUMP_FACES {
            let (p0, p1, p2) = (ps[f[0]], ps[f[1]], ps[f[2]]);
            tri_from(m, c, [p0, p1, p2], [soft(p0), soft(p1), soft(p2)]);
        }
        for _ in 0..(2 + (rng.unit() * 3.0) as usize) {
            let j = rand3(rng);
            let d = norm([j[0], j[1] + 0.5, j[2]]);
            let at = add(c, scale(d, r * rng.range(0.8, 1.05)));
            let len = (0.001 * self.k * rng.range(1.5, 3.2)).min(0.9 * r);
            let axis = norm(add(d, scale(rand3(rng), 0.7)));
            let wide = len * rng.range(0.45, 0.7);
            frost.crystal(m, rng, at, axis, len, wide);
        }
    }

    /// The crumbs: small loose clumps on the floor a few centimetres round
    /// the drift, most of them near it.
    fn crumbs(&self, density: f32, m: &mut Mesh) {
        let k = self.k;
        let mut rng = Rng(hash(self.seed ^ 0x5011));
        let want = (CRUMBS as f32 * density.clamp(0.25, 2.0)).round() as usize;
        for _ in 0..want {
            let a = rng.range(0.0, TAU);
            let near = rng.unit();
            let (x, z) = self.spot(a, 1.04 + 0.16 * near * near);
            let share = rng.unit();
            let r = k * (0.0015 + 0.0045 * share * share);
            let frost = Frost {
                lean: [0.0, 1.0, 0.0],
                floor: 0.0002 * k,
            };
            self.lump(&frost, m, &mut rng, [x * k, 0.55 * r, z * k], r);
        }
    }
}

/// The Gothic drift of fresh powder at `size` (1: about a metre long),
/// standing on y = 0 with its middle at the origin, its crests running along
/// x. `density` thins the mesh and the loose snow (1 = the default: under
/// 100,000 triangles).
pub fn drift(size: f32, seed: u32, density: f32) -> Vec<Part> {
    let d = Drift {
        k: size.max(1e-3),
        seed,
    };
    let mut bins: [Mesh; TONES] = Default::default();
    d.body(density, &mut bins[Tone::Body as usize]);
    let loose = &mut bins[Tone::Loose as usize];
    d.frill(density, loose);
    d.crumbs(density, loose);
    bins.into_iter()
        .zip(surfaces(seed))
        .filter(|(m, _)| !m.indices.is_empty())
        .map(|(m, s)| Part::surfaced(m, s))
        .collect()
}

/// The drift at its default size and seed: what the Gothic item shows.
pub fn piece() -> Vec<Part> {
    drift(1.0, SEED, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangles(parts: &[Part]) -> usize {
        parts.iter().map(|p| p.mesh.indices.len() / 3).sum()
    }

    #[test]
    fn the_drift_is_under_the_object_budget_and_stands_on_the_floor() {
        let parts = piece();
        let t = triangles(&parts);
        assert!(t > 30_000 && t < 100_000, "{t} triangles");
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in parts.iter().flat_map(|p| p.mesh.vertices.iter()) {
            for a in 0..3 {
                lo[a] = lo[a].min(v[a]);
                hi[a] = hi[a].max(v[a]);
            }
        }
        // About a metre long, two thirds of one deep, a few centimetres high.
        assert!(hi[0] - lo[0] > 0.9 && hi[0] - lo[0] < 1.4, "{lo:?} {hi:?}");
        assert!(
            hi[2] - lo[2] > 0.55 && hi[2] - lo[2] < 0.95,
            "{lo:?} {hi:?}"
        );
        assert!(hi[1] > 0.04 && hi[1] < 0.12, "{lo:?} {hi:?}");
        assert!(lo[1] > -0.02, "{lo:?}");
    }

    #[test]
    fn the_drift_is_the_same_every_time_and_another_seed_differs() {
        let (a, b) = (piece(), piece());
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
        }
        let c = drift(1.0, SEED + 1, 1.0);
        assert_ne!(a[0].mesh.vertices, c[0].mesh.vertices);
    }

    #[test]
    fn a_crest_rises_gently_and_falls_steeply() {
        assert!(Drift::crest(0.0) < 0.01 && Drift::crest(TOP) > 0.99);
        // The lee fall is far shorter than the windward rise.
        assert!(Drift::crest(TOP + 0.6 * (1.0 - TOP)) < 0.5);
        assert!(Drift::crest(0.6 * TOP) > 0.4);
    }
}
