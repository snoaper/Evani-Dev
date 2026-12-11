// evani-block mod: all()
// Declared by build.rs in every build (hosts.rs `lay_cover_on` needs it), not in lib.rs.
//! The ground grass call's geometry (hosts.rs `lay_cover_on`, 2026-12-08):
//! a grass cover laid on any ground's own surface as a scene draws it. The
//! ground's up-facing triangles are binned on a grid; evani-grass's height
//! grid is sampled from them, the highest surface at each point, and a point
//! outside the cover's slope band, under the water or off the ground is sunk
//! out of sight under it ([`SINK`]), as the Gothic hills' lawn leaves its
//! scars bare (hills_gothic.rs `lawn`).

/// A triangle in world space.
pub type Tri = [[f32; 3]; 3];

/// How far over its ground the grass's height grid stands (m).
pub const LIFT: f32 = 0.02;
/// How far under its ground a bare point is sunk (m): the blades there stay
/// under the surface.
pub const SINK: f32 = 3.0;
/// The most tiles a side a cover is laid in (evani-grass's 16 patches).
pub const MAX_TILES: usize = 4;
/// The bins a side of the triangle index.
const BINS: usize = 64;

/// The up-facing triangles of `meshes` (the engine's vertices, position then
/// normal, and index lists), placed at `at`, turned `turn` degrees about up
/// and scaled `scale`.
pub fn up_tris<'a>(meshes: impl IntoIterator<Item = (&'a [[f32; 6]], &'a [u32])>, at: [f32; 3], turn: f32, scale: f32) -> Vec<Tri> {
    let (s, c) = turn.to_radians().sin_cos();
    let place = |v: [f32; 6]| [at[0] + scale * (v[0] * c + v[2] * s), at[1] + scale * v[1], at[2] + scale * (-v[0] * s + v[2] * c)];
    let mut out = Vec::new();
    for (vs, idx) in meshes {
        for t in idx.as_chunks::<3>().0 {
            let (Some(a), Some(b), Some(d)) = (vs.get(t[0] as usize), vs.get(t[1] as usize), vs.get(t[2] as usize)) else { continue };
            let tri = [place(*a), place(*b), place(*d)];
            if normal(&tri).is_some_and(|n| n[1] > 0.05) {
                out.push(tri);
            }
        }
    }
    out
}

/// The unit normal of a triangle (either side), `None` for a sliver.
fn normal(t: &Tri) -> Option<[f32; 3]> {
    let (u, v) = ([t[1][0] - t[0][0], t[1][1] - t[0][1], t[1][2] - t[0][2]], [t[2][0] - t[0][0], t[2][1] - t[0][1], t[2][2] - t[0][2]]);
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    (l > 1e-9).then(|| {
        let k = n[1].signum() / l;
        [n[0] * k, n[1] * k, n[2] * k]
    })
}

/// The height of `t` over (x, z) and its slope (degrees), when the point is
/// inside it.
fn on(t: &Tri, x: f32, z: f32) -> Option<(f32, f32)> {
    let (a, b, c) = (t[0], t[1], t[2]);
    let d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
    if d.abs() < 1e-12 {
        return None;
    }
    let w0 = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / d;
    let w1 = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / d;
    let w2 = 1.0 - w0 - w1;
    const E: f32 = -1e-4;
    if w0 < E || w1 < E || w2 < E {
        return None;
    }
    let n = normal(t)?;
    Some((w0 * a[1] + w1 * b[1] + w2 * c[1], n[1].clamp(-1.0, 1.0).acos().to_degrees()))
}

/// The ground's triangles binned over its box, for height queries.
#[derive(Debug, Clone)]
pub struct Index {
    tris: Vec<Tri>,
    lo: [f32; 2],
    cell: [f32; 2],
    bins: Vec<Vec<u32>>,
    hi: [f32; 2],
}

impl Index {
    pub fn new(tris: Vec<Tri>) -> Self {
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for t in &tris {
            for v in t {
                lo = [lo[0].min(v[0]), lo[1].min(v[2])];
                hi = [hi[0].max(v[0]), hi[1].max(v[2])];
            }
        }
        let mut bins = vec![Vec::new(); BINS * BINS];
        let cell = [((hi[0] - lo[0]) / BINS as f32).max(1e-3), ((hi[1] - lo[1]) / BINS as f32).max(1e-3)];
        let bin = |v: f32, o: f32, c: f32| (((v - o) / c).floor().max(0.0) as usize).min(BINS - 1);
        for (k, t) in tris.iter().enumerate() {
            let (x0, x1) = (t.iter().map(|v| v[0]).fold(f32::MAX, f32::min), t.iter().map(|v| v[0]).fold(f32::MIN, f32::max));
            let (z0, z1) = (t.iter().map(|v| v[2]).fold(f32::MAX, f32::min), t.iter().map(|v| v[2]).fold(f32::MIN, f32::max));
            for j in bin(z0, lo[1], cell[1])..=bin(z1, lo[1], cell[1]) {
                for i in bin(x0, lo[0], cell[0])..=bin(x1, lo[0], cell[0]) {
                    bins[j * BINS + i].push(k as u32);
                }
            }
        }
        Self { tris, lo, cell, bins, hi }
    }

    /// The ground's box on the plan (x, z), when it has a surface.
    pub fn bounds(&self) -> Option<([f32; 2], [f32; 2])> {
        (!self.tris.is_empty()).then_some((self.lo, self.hi))
    }

    /// The highest surface over (x, z) and its slope (degrees).
    pub fn top(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        if self.tris.is_empty() || x < self.lo[0] || z < self.lo[1] || x > self.hi[0] || z > self.hi[1] {
            return None;
        }
        let i = (((x - self.lo[0]) / self.cell[0]) as usize).min(BINS - 1);
        let j = (((z - self.lo[1]) / self.cell[1]) as usize).min(BINS - 1);
        self.bins[j * BINS + i].iter().filter_map(|&k| on(&self.tris[k as usize], x, z)).fold(None, |best: Option<(f32, f32)>, h| if best.is_none_or(|b| h.0 > b.0) { Some(h) } else { best })
    }

    /// evani-grass's height grid (`n` by `n`, rows along z) over `min`..`max`:
    /// the surface [`LIFT`] over it where grass grows (inside `slope`, over
    /// `water`), sunk [`SINK`] under it elsewhere (a point off the ground
    /// takes the lowest surface found, sunk). With the number of grassy points.
    pub fn grid(&self, min: [f32; 2], max: [f32; 2], n: usize, slope: [f32; 2], water: Option<f32>) -> (Vec<f32>, usize) {
        let n = n.clamp(2, 129);
        let mut h = Vec::with_capacity(n * n);
        let mut grassy = 0;
        let mut floor = f32::MAX;
        for j in 0..n {
            for i in 0..n {
                let x = min[0] + (max[0] - min[0]) * i as f32 / (n - 1) as f32;
                let z = min[1] + (max[1] - min[1]) * j as f32 / (n - 1) as f32;
                match self.top(x, z) {
                    Some((y, s)) => {
                        floor = floor.min(y);
                        let grows = s >= slope[0] - 1e-3 && s <= slope[1] + 1e-3 && water.is_none_or(|w| y > w + 0.05);
                        if grows {
                            grassy += 1;
                            h.push(y + LIFT);
                        } else {
                            h.push(y - SINK);
                        }
                    }
                    None => h.push(f32::NAN),
                }
            }
        }
        let floor = if floor == f32::MAX { 0.0 } else { floor };
        for v in &mut h {
            if v.is_nan() {
                *v = floor - SINK;
            }
        }
        (h, grassy)
    }
}

/// The most tiles a side that fit `room` patches (0 when none fits).
pub fn tiles_for(room: usize) -> usize {
    (1..=MAX_TILES).rev().find(|k| k * k <= room).unwrap_or(0)
}

/// The box `lo`..`hi` as the square that holds it, in `k` by `k` square tiles.
pub fn tiles(lo: [f32; 2], hi: [f32; 2], k: usize) -> Vec<([f32; 2], [f32; 2])> {
    let k = k.max(1);
    let side = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-3);
    let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5];
    let (o, t) = ([c[0] - side * 0.5, c[1] - side * 0.5], side / k as f32);
    let mut out = Vec::with_capacity(k * k);
    for j in 0..k {
        for i in 0..k {
            let min = [o[0] + i as f32 * t, o[1] + j as f32 * t];
            out.push((min, [min[0] + t, min[1] + t]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p6(p: [f32; 3]) -> [f32; 6] {
        [p[0], p[1], p[2], 0.0, 1.0, 0.0]
    }

    /// A ground of two halves: flat on x < 0, a 45 degree bank on x > 0
    /// (rising along x), 20 m a side.
    fn ground() -> Vec<Tri> {
        let v: Vec<[f32; 6]> = [[-10.0, 0.0, -10.0], [0.0, 0.0, -10.0], [10.0, 10.0, -10.0], [-10.0, 0.0, 10.0], [0.0, 0.0, 10.0], [10.0, 10.0, 10.0]].map(p6).to_vec();
        let idx: [u32; 12] = [0, 3, 1, 1, 3, 4, 1, 4, 2, 2, 4, 5];
        up_tris([(&v[..], &idx[..])], [0.0; 3], 0.0, 1.0)
    }

    #[test]
    fn the_grass_grows_on_the_surface_inside_its_band() {
        let g = Index::new(ground());
        assert_eq!(g.bounds(), Some(([-10.0, -10.0], [10.0, 10.0])));
        let (y, s) = g.top(-5.0, 0.0).unwrap_or_default();
        assert!(y.abs() < 1e-4 && s < 1e-3);
        let (y, s) = g.top(5.0, 0.0).unwrap_or_default();
        assert!((y - 5.0).abs() < 1e-3 && (s - 45.0).abs() < 1e-2, "{y} {s}");
        assert_eq!(g.top(20.0, 0.0), None);
        // A band of 0..40 degrees: the flat half grows, the bank is sunk.
        let (h, grassy) = g.grid([-10.0, -10.0], [10.0, 10.0], 5, [0.0, 40.0], None);
        assert_eq!(h.len(), 25);
        assert!((10..=15).contains(&grassy), "{grassy}");
        assert!((h[0] - LIFT).abs() < 1e-4, "a flat corner stands on its ground");
        assert!(h[4] < 10.0 - 1.0, "the bank's top corner is sunk: {}", h[4]);
        // Kept out of water at 1 m: only the bank above it could grow, and
        // it is too steep.
        let (_, wet) = g.grid([-10.0, -10.0], [10.0, 10.0], 5, [0.0, 40.0], Some(1.0));
        assert_eq!(wet, 0);
        // Off the ground: the lowest surface, sunk.
        let (h, _) = g.grid([20.0, 20.0], [30.0, 30.0], 2, [0.0, 90.0], None);
        assert!(h.iter().all(|v| v.is_finite() && *v <= -SINK + 1e-4), "{h:?}");
    }

    #[test]
    fn a_turned_scaled_ground_is_placed_and_only_its_top_counts() {
        let v = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]].map(p6);
        // Both windings face up once placed: a ground's top is either side's
        // upward face; a wall (normal level) is left out.
        let wall = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]].map(p6);
        let t = up_tris([(&v[..], &[0u32, 1, 2][..]), (&wall[..], &[0u32, 1, 2][..])], [5.0, 2.0, 0.0], 90.0, 2.0);
        assert_eq!(t.len(), 1);
        // Turned 90 degrees about up: +x goes to -z.
        assert!(t[0].iter().any(|p| (p[0] - 5.0).abs() < 1e-4 && (p[2] + 2.0).abs() < 1e-4 && (p[1] - 2.0).abs() < 1e-4), "{t:?}");
        assert_eq!(tiles_for(16), 4);
        assert_eq!(tiles_for(8), 2);
        assert_eq!(tiles_for(0), 0);
        let ts = tiles([0.0, 0.0], [10.0, 4.0], 2);
        assert_eq!(ts.len(), 4);
        assert_eq!(ts[0], ([0.0, -3.0], [5.0, 2.0]), "the square that holds the box");
    }
}
