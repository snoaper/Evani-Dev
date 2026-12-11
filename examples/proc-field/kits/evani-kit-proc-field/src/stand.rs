//! Where the render app's player stands (`cam_free` 2) and where a volume in
//! the air is drawn for it (2026-11-14; Evani.App's scene set-up contract,
//! docs/evani-commons.md 2.4: "the player stands on the ground at
//! cam_stand (share of bounds radius; default 1 = edge, 0 = middle for a
//! volume), eye cam_eye_m above it ... Make the eye follow the highest drawn
//! surface under the standing point. Draw a volume (clouds) at its in-world
//! altitude, never around the eye").
//!
//! - The ground: the placed assets' upward-facing triangles ([`Ground`], a
//!   coarse grid over x and z, each triangle tagged with its placement). A
//!   sky item's triangles (a cloud's lobes) are never ground: nobody stands
//!   on a cloud. The floor (y = 0) is always drawn under everything.
//! - The standing point ([`stand_on`]): `stand` bounds radii from the
//!   middle on the side `yaw` faces from. The bounds radius is the box's half
//!   diagonal, so along an axis "1 = the edge" lies outside the asset: a
//!   standing point of 1 or less that has no surface of the asset under it is
//!   walked back towards the middle until it has, and a little further in, so
//!   the player stands on the asset's own surface at its edge. Over 1 the
//!   player stands out on the floor. The ground there is the highest drawn
//!   surface within [`FOOT_M`] of the point (the floor at least), and where
//!   the point has a surface of its own, no more than [`STEP_M`] over it (a
//!   cave's floor, not its roof beside the head); the eye is `cam_eye_m`
//!   over it.
//! - A volume in the air (a sky item whose box lies wholly above the eye):
//!   kept at its altitude and moved level along the player's facing to the
//!   nearest distance at which its whole box shows inside the picture
//!   ([`air_offset`]), so the player stands on the ground and looks up at
//!   it, never from inside it.
//!
//! Every answer is a pure function of the asset's geometry and the camera's
//! params (no time, no randomness).

/// One triangle, three corners (x, y, z) in the world.
pub type Tri = [[f32; 3]; 3];

/// The player's footprint radius (m): the ground under the player is the
/// highest drawn surface within it (a stone under one foot counts).
pub const FOOT_M: f32 = 0.3;
/// The highest step (m) a surface round the feet may stand over the one
/// under them and still be stood on ([`Ground::under`]).
pub const STEP_M: f32 = 0.5;
/// A volume's box shows inside this share of the picture's half widths.
pub const AIR_MARGIN: f32 = 0.85;
/// A volume whose box starts this high over the floor (m) is up in the air.
pub const ALOFT_M: f32 = 0.05;

/// The height of `t`'s plane at (x, z) when (x, z) lies over `t` (a hair's
/// tolerance on its edges), else `None`.
pub fn tri_at(t: &Tri, x: f32, z: f32) -> Option<f32> {
    let [a, b, c] = t;
    let d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
    if d.abs() < 1e-12 {
        return None;
    }
    let l1 = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / d;
    let l2 = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / d;
    let l3 = 1.0 - l1 - l2;
    if l1 < -1e-5 || l2 < -1e-5 || l3 < -1e-5 {
        return None;
    }
    Some(l1 * a[1] + l2 * b[1] + l3 * c[1])
}

/// Whether a triangle faces up enough to stand on (its normal's y over its
/// length above 0.3, as the render app always counted ground).
pub fn faces_up(t: &Tri) -> bool {
    let [a, b, c] = t;
    let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    l > 1e-12 && n[1] / l > 0.3
}

/// The placed assets' upward-facing triangles, each with the index of the
/// placement it came from, binned in a grid over x and z; and copies: one
/// block's triangles held once ([`Ground::with_copies`]), each copy only its
/// placement's offset and scale.
#[derive(Debug, Default, Clone)]
pub struct Ground {
    tris: Vec<Tri>,
    part: Vec<u32>,
    lo: [f32; 2],
    cell: f32,
    n: [usize; 2],
    cells: Vec<Vec<u32>>,
    shapes: Vec<Ground>,
    copies: Vec<CopyAt>,
    /// The copies' boxes over x and z, binned as the triangles are.
    copy_grid: Option<Box<Ground>>,
}

/// One copy of a shared shape: where its placement put it.
#[derive(Debug, Clone, Copy)]
struct CopyAt {
    shape: u32,
    at: [f32; 3],
    scale: f32,
    part: u32,
}

/// A copy of one block's upward-facing triangles placed at `at` (added to
/// the block's own coordinates times `scale`, which is positive) for
/// placement `part`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub shape: u32,
    pub at: [f32; 3],
    pub scale: f32,
    pub part: u32,
}

impl Ground {
    /// The ground of `tris`, `part[i]` naming triangle i's placement.
    pub fn new(tris: Vec<Tri>, part: Vec<u32>) -> Self {
        if tris.is_empty() || tris.len() != part.len() {
            return Self::default();
        }
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for t in &tris {
            for p in t {
                lo = [lo[0].min(p[0]), lo[1].min(p[2])];
                hi = [hi[0].max(p[0]), hi[1].max(p[2])];
            }
        }
        let pad = 1e-3;
        let (lo, hi) = ([lo[0] - pad, lo[1] - pad], [hi[0] + pad, hi[1] + pad]);
        let side = ((tris.len() as f32).sqrt() * 0.5).ceil().clamp(1.0, 512.0);
        let cell = ((hi[0] - lo[0]).max(hi[1] - lo[1]) / side).max(1e-3);
        let n = [(((hi[0] - lo[0]) / cell).ceil() as usize).max(1), (((hi[1] - lo[1]) / cell).ceil() as usize).max(1)];
        let mut cells = vec![Vec::new(); n[0] * n[1]];
        let at = |v: f32, o: f32, k: usize| (((v - o) / cell).floor().max(0.0) as usize).min(k - 1);
        for (i, t) in tris.iter().enumerate() {
            let (x0, x1) = (t.iter().map(|p| p[0]).fold(f32::MAX, f32::min) - pad, t.iter().map(|p| p[0]).fold(f32::MIN, f32::max) + pad);
            let (z0, z1) = (t.iter().map(|p| p[2]).fold(f32::MAX, f32::min) - pad, t.iter().map(|p| p[2]).fold(f32::MIN, f32::max) + pad);
            for cz in at(z0, lo[1], n[1])..=at(z1, lo[1], n[1]) {
                for cx in at(x0, lo[0], n[0])..=at(x1, lo[0], n[0]) {
                    cells[cz * n[0] + cx].push(i as u32);
                }
            }
        }
        Self { tris, part, lo, cell, n, cells, ..Self::default() }
    }

    /// The ground of `tris` (`part[i]` naming triangle i's placement, as
    /// [`Self::new`]) and of `copies` of `shapes` (each shape one block's
    /// upward-facing triangles in its own coordinates, held once however
    /// many copies stand on it). A copy answers as its triangles moved into
    /// place would: a scattered forest of 4,100 copies is 4,100 offsets, not
    /// 67 million triangles (2026-12-08: the flown rivers' 2.4 GB of copied
    /// triangles was past a web page's memory, "capacity overflow").
    pub fn with_copies(tris: Vec<Tri>, part: Vec<u32>, shapes: Vec<Vec<Tri>>, copies: &[Placed]) -> Self {
        let mut g = Self::new(tris, part);
        let shapes: Vec<Ground> = shapes.into_iter().map(|t| {
            let n = t.len();
            Self::new(t, vec![0; n])
        }).collect();
        let mut kept = Vec::new();
        let mut boxes = Vec::new();
        for c in copies {
            let Some(sh) = shapes.get(c.shape as usize).filter(|s| !s.tris.is_empty()) else { continue };
            if !(c.scale.is_finite() && c.scale > 0.0) {
                continue;
            }
            // The copy's box over x and z, as two flat triangles: the copy
            // grid is a ground of boxes, each naming its copy.
            let (lo, hi) = (sh.lo, [sh.lo[0] + sh.cell * sh.n[0] as f32, sh.lo[1] + sh.cell * sh.n[1] as f32]);
            let (x0, z0) = (lo[0] * c.scale + c.at[0], lo[1] * c.scale + c.at[2]);
            let (x1, z1) = (hi[0] * c.scale + c.at[0], hi[1] * c.scale + c.at[2]);
            let k = kept.len() as u32;
            boxes.push(([[x0, 0.0, z0], [x0, 0.0, z1], [x1, 0.0, z0]], k));
            boxes.push(([[x1, 0.0, z0], [x0, 0.0, z1], [x1, 0.0, z1]], k));
            kept.push(CopyAt { shape: c.shape, at: c.at, scale: c.scale, part: c.part });
        }
        let (bt, bp): (Vec<Tri>, Vec<u32>) = boxes.into_iter().unzip();
        g.copy_grid = Some(Box::new(Self::new(bt, bp)));
        g.shapes = shapes;
        g.copies = kept;
        g
    }

    /// How many triangles it keeps in memory: its own and each shared
    /// shape's once (against [`Self::len`], which counts every copy's).
    pub fn held(&self) -> usize {
        self.tris.len() + self.shapes.iter().map(|s| s.tris.len()).sum::<usize>()
    }

    /// How many triangles it holds (a copy's counted once per copy).
    pub fn len(&self) -> usize {
        self.tris.len() + self.copies.iter().map(|c| self.shapes[c.shape as usize].tris.len()).sum::<usize>()
    }

    pub fn is_empty(&self) -> bool {
        self.tris.is_empty() && self.copies.is_empty()
    }

    /// Whether any triangle of a placement `keep` accepts is there.
    pub fn any(&self, keep: impl Fn(u32) -> bool) -> bool {
        self.part.iter().any(|&p| keep(p)) || self.copies.iter().any(|c| keep(c.part))
    }

    /// The highest surface exactly at (x, z) among the placements `keep`
    /// accepts, if any lies there.
    pub fn top(&self, x: f32, z: f32, keep: impl Fn(u32) -> bool) -> Option<f32> {
        let own = self.own_top(x, z, &keep);
        if self.copies.is_empty() {
            return own;
        }
        let Some(grid) = self.copy_grid.as_deref() else { return own };
        let mut best = own;
        // Each box triangle names its copy (two a copy: one may be asked twice).
        for &i in grid.cell_at(x, z).unwrap_or(&[]) {
            let c = &self.copies[grid.part[i as usize] as usize];
            if !keep(c.part) {
                continue;
            }
            let (lx, lz) = ((x - c.at[0]) / c.scale, (z - c.at[2]) / c.scale);
            if let Some(y) = self.shapes[c.shape as usize].own_top(lx, lz, &|_| true) {
                let y = y * c.scale + c.at[1];
                best = Some(best.map_or(y, |b: f32| b.max(y)));
            }
        }
        best
    }

    /// The triangles of the grid cell (x, z) falls in, if it is on the grid.
    fn cell_at(&self, x: f32, z: f32) -> Option<&[u32]> {
        if self.tris.is_empty() {
            return None;
        }
        let (fx, fz) = ((x - self.lo[0]) / self.cell, (z - self.lo[1]) / self.cell);
        if fx.is_nan() || fz.is_nan() || fx < 0.0 || fz < 0.0 || fx >= self.n[0] as f32 || fz >= self.n[1] as f32 {
            return None;
        }
        Some(&self.cells[fz as usize * self.n[0] + fx as usize])
    }

    /// [`Self::top`] of the triangles held directly (no copies).
    fn own_top(&self, x: f32, z: f32, keep: &impl Fn(u32) -> bool) -> Option<f32> {
        let c = self.cell_at(x, z)?;
        c.iter().filter(|&&i| keep(self.part[i as usize])).filter_map(|&i| tri_at(&self.tris[i as usize], x, z)).fold(None, |m: Option<f32>, y| Some(m.map_or(y, |v| v.max(y))))
    }

    /// The highest surface within `r` of (x, z) (its middle and eight points
    /// round it at `r` and `r / 2`), if any lies there. Where a surface lies
    /// at (x, z) itself, one round it counts only up to [`STEP_M`] over it: a
    /// stone under one foot, never a roof or a ledge beside the head
    /// (2026-11-15: at a cave's mouth the roof's lip 30 cm off stood the
    /// player on top of the cave, 4.3 m over its floor).
    pub fn under(&self, x: f32, z: f32, r: f32, keep: impl Fn(u32) -> bool + Copy) -> Option<f32> {
        let here = self.top(x, z, keep);
        let mut best = here;
        for k in 0..16 {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            let rr = if k < 8 { r } else { r * 0.5 };
            if let Some(y) = self.top(x + rr * a.cos(), z + rr * a.sin(), keep)
                && here.is_none_or(|h| y <= h + STEP_M)
            {
                best = Some(best.map_or(y, |b| b.max(y)));
            }
        }
        best
    }
}

/// Where the player stands for `stand` bounds radii `rh` from the middle
/// `c` on the side `yaw_deg` faces from, and the ground there (module docs):
/// `([x, z], ground)`. `keep` picks the placements that are ground.
pub fn stand_on(ground: &Ground, keep: impl Fn(u32) -> bool + Copy, c: [f32; 3], rh: f32, yaw_deg: f32, stand: f32) -> ([f32; 2], f32) {
    let y = yaw_deg.to_radians();
    let dir = [y.sin(), y.cos()];
    let d = stand.max(0.0) * rh;
    let at = |s: f32| (c[0] + dir[0] * s, c[2] + dir[1] * s);
    let mut t = d;
    let (x, z) = at(d);
    if stand <= 1.0 + 1e-4 && ground.any(keep) && ground.top(x, z, keep).is_none() {
        let step = (rh / 256.0).max(0.01);
        let mut s = d;
        while s > 0.0 {
            s = (s - step).max(0.0);
            let (x, z) = at(s);
            if ground.top(x, z, keep).is_some() {
                // A little further in, so both feet are on it.
                let inset = (rh * 0.02).clamp(0.05, 0.5);
                t = (s - inset).max(0.0);
                if ground.top(at(t).0, at(t).1, keep).is_none() {
                    t = s;
                }
                break;
            }
        }
    }
    let (x, z) = at(t);
    let g = ground.under(x, z, FOOT_M, keep).map_or(0.0, |h| h.max(0.0));
    ([x, z], g)
}

/// The camera's right, up and forward for `yaw_deg` (0 faces -z) and
/// `pitch_deg` (+ up).
fn basis(yaw_deg: f32, pitch_deg: f32) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let (y, p) = (yaw_deg.to_radians(), pitch_deg.to_radians());
    let f = [-y.sin() * p.cos(), p.sin(), -y.cos() * p.cos()];
    let r = [y.cos(), 0.0, -y.sin()];
    let u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
    (r, u, f)
}

/// Whether every corner of the box `lo..hi` shows inside the picture of a
/// camera at `eye` (`AIR_MARGIN` of its half widths).
pub fn box_in_view(lo: [f32; 3], hi: [f32; 3], eye: [f32; 3], yaw_deg: f32, pitch_deg: f32, fov_y_deg: f32, aspect: f32) -> bool {
    let (r, u, f) = basis(yaw_deg, pitch_deg);
    let ty = (fov_y_deg * 0.5).to_radians().tan() * AIR_MARGIN;
    let tx = (fov_y_deg * 0.5).to_radians().tan() * aspect * AIR_MARGIN;
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    (0..8).all(|k| {
        let p = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }];
        let q = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
        let z = dot(q, f);
        z > 1e-3 && dot(q, r).abs() <= tx * z && dot(q, u).abs() <= ty * z
    })
}

/// How far to move a volume in the air (its box `lo..hi` where it was
/// placed) for a player at `eye` facing `yaw_deg`, `pitch_deg`: level (its
/// altitude kept), its middle on the player's facing, at the nearest
/// distance where its whole box shows in the picture; if no distance does
/// (a pitch that looks over or under it), where the picture's middle meets
/// its altitude. Never nearer than its own half diagonal, so the player is
/// never under or inside it.
pub fn air_offset(lo: [f32; 3], hi: [f32; 3], eye: [f32; 3], yaw_deg: f32, pitch_deg: f32, fov_y_deg: f32, aspect: f32) -> [f32; 3] {
    let y = yaw_deg.to_radians();
    let fwd = [-y.sin(), -y.cos()];
    let c = [(lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5];
    let h = [(hi[0] - lo[0]) * 0.5, (hi[2] - lo[2]) * 0.5];
    let d0 = (h[0] * h[0] + h[1] * h[1]).sqrt().max(0.05) * 1.05;
    let off = |d: f32| [eye[0] + fwd[0] * d - c[0], 0.0, eye[2] + fwd[1] * d - c[1]];
    let moved = |o: [f32; 3]| ([lo[0] + o[0], lo[1], lo[2] + o[2]], [hi[0] + o[0], hi[1], hi[2] + o[2]]);
    let mut d = d0;
    for _ in 0..800 {
        let (a, b) = moved(off(d));
        if box_in_view(a, b, eye, yaw_deg, pitch_deg, fov_y_deg, aspect) {
            return off(d);
        }
        d *= 1.015;
    }
    let mid = (lo[1] + hi[1]) * 0.5 - eye[1];
    let t = pitch_deg.to_radians().tan();
    let d = if t > 0.02 && mid > 0.0 { (mid / t).max(d0) } else { d0 * 3.0 };
    off(d)
}

/// The `evani-field-eye` console line: where the player camera's eye is
/// and what is under and round it, measured on everything drawn (for
/// tools/studio/asset-pair-check.mjs's standing check): `surface` the
/// highest upward surface of any placed asset at the eye's x, z (a cloud's
/// lobes too), `ground` the highest ground (sky items left out) within the
/// footprint, `standable` whether any asset is ground, `volumes` the sky
/// items' boxes where they are drawn, `inside` whether the eye is in one
/// that is up in the air (a cloud; a fog lying on the ground is meant to be
/// stood in).
#[allow(clippy::too_many_arguments)]
pub fn eye_line(eye: [f32; 3], target: [f32; 3], params: [f32; 5], surface: Option<f32>, ground: Option<f32>, standable: bool, volumes: &[([f32; 3], [f32; 3])]) -> String {
    let inside = volumes.iter().any(|(a, b)| a[1] > ALOFT_M && (0..3).all(|i| eye[i] >= a[i] && eye[i] <= b[i]));
    let v3 = |v: [f32; 3]| format!("[{:.3},{:.3},{:.3}]", v[0], v[1], v[2]);
    let opt = |v: Option<f32>| v.map_or("null".to_string(), |y| format!("{y:.3}"));
    let vols: Vec<String> = volumes.iter().map(|(a, b)| format!("{{\"lo\":{},\"hi\":{}}}", v3(*a), v3(*b))).collect();
    format!(
        "evani-field-eye {{\"eye\":{},\"target\":{},\"stand\":{:.3},\"eye_m\":{:.3},\"yaw_deg\":{:.2},\"pitch_deg\":{:.2},\"fov_deg\":{:.2},\"surface\":{},\"ground\":{},\"floor\":0,\"standable\":{},\"inside\":{},\"volumes\":[{}]}}",
        v3(eye),
        v3(target),
        params[0],
        params[1],
        params[2],
        params[3],
        params[4],
        opt(surface),
        opt(ground),
        standable,
        inside,
        vols.join(",")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A flat square `half` wide at height `h`, centred at (cx, cz), as two
    /// upward triangles of placement `part`.
    fn slab(cx: f32, cz: f32, half: f32, h: f32) -> Vec<Tri> {
        let (a, b, c, d) = ([cx - half, h, cz - half], [cx + half, h, cz - half], [cx + half, h, cz + half], [cx - half, h, cz + half]);
        vec![[a, c, b], [a, d, c]]
    }

    /// A heightfield `f` over a square `half` wide, `n` cells a side.
    fn field(half: f32, n: usize, f: impl Fn(f32, f32) -> f32) -> Vec<Tri> {
        let s = 2.0 * half / n as f32;
        let p = |i: usize, j: usize| {
            let (x, z) = (-half + i as f32 * s, -half + j as f32 * s);
            [x, f(x, z), z]
        };
        let mut out = Vec::new();
        for j in 0..n {
            for i in 0..n {
                out.push([p(i, j), p(i, j + 1), p(i + 1, j)]);
                out.push([p(i + 1, j), p(i, j + 1), p(i + 1, j + 1)]);
            }
        }
        out
    }

    fn ground_of(parts: &[Vec<Tri>]) -> Ground {
        let (mut t, mut p) = (Vec::new(), Vec::new());
        for (i, s) in parts.iter().enumerate() {
            for x in s {
                if faces_up(x) {
                    t.push(*x);
                    p.push(i as u32);
                }
            }
        }
        Ground::new(t, p)
    }

    const ALL: fn(u32) -> bool = |_| true;

    /// The half diagonal of a square `half` wide.
    fn rh(half: f32) -> f32 {
        half * std::f32::consts::SQRT_2
    }

    /// A block's copies held once answer as its triangles copied into place:
    /// the same surface at every point, the same placements, the same count
    /// (2026-12-08: a flown scene's 4,100 copied oaks were 2.4 GB of ground).
    #[test]
    fn shared_copies_stand_as_their_triangles_moved_into_place() {
        let bump = |x: f32, z: f32| 0.5 + 0.3 * (x * 0.7).sin() * (z * 0.4).cos();
        let shape: Vec<Tri> = field(3.0, 6, bump).into_iter().filter(faces_up).collect();
        let placed = [([10.0, 1.0, -4.0], 1.0), ([-7.5, 0.0, 6.0], 2.5), ([12.0, -2.0, 1.0], 0.5), ([0.0, 0.3, 0.0], 1.25)];
        // One block placed alone (part 0) and the copies (parts 1..).
        let alone = slab(0.0, -20.0, 5.0, 0.2);
        let (mut t, mut p) = (alone.clone(), vec![0u32; alone.len()]);
        for (k, (at, s)) in placed.iter().enumerate() {
            for tri in &shape {
                t.push(tri.map(|v| [v[0] * s + at[0], v[1] * s + at[1], v[2] * s + at[2]]));
                p.push(k as u32 + 1);
            }
        }
        let copied = Ground::new(t, p);
        let copies: Vec<Placed> = placed.iter().enumerate().map(|(k, (at, s))| Placed { shape: 0, at: *at, scale: *s, part: k as u32 + 1 }).collect();
        let shared = Ground::with_copies(alone.clone(), vec![0; alone.len()], vec![shape], &copies);
        assert_eq!(shared.len(), copied.len());
        let odd = |i: u32| i % 2 == 1;
        for k in 0..2500 {
            let (x, z) = (-20.0 + (k % 50) as f32 * 0.8, -26.0 + (k / 50) as f32 * 0.8);
            for (a, b) in [(copied.top(x, z, ALL), shared.top(x, z, ALL)), (copied.top(x, z, odd), shared.top(x, z, odd)), (copied.under(x, z, FOOT_M, ALL), shared.under(x, z, FOOT_M, ALL))] {
                assert!(a.is_some() == b.is_some() && a.zip(b).is_none_or(|(a, b)| (a - b).abs() < 1e-4), "({x}, {z}): {a:?} copied, {b:?} shared");
            }
        }
        assert!(shared.any(|i| i == 4) && !shared.any(|i| i == 9));
    }

    #[test]
    fn on_flat_ground_the_eye_is_its_height_over_the_ground() {
        let g = ground_of(&[slab(0.0, 0.0, 10.0, 0.0)]);
        let (at, y) = stand_on(&g, ALL, [0.0; 3], rh(10.0), 0.0, 0.5);
        assert!((y - 0.0).abs() < 1e-4, "{y}");
        assert!((at[1] - 0.5 * rh(10.0)).abs() < 1e-4, "{at:?}");
        // No asset at all: the floor.
        let (_, y) = stand_on(&Ground::default(), ALL, [0.0; 3], 0.05, 0.0, 1.0);
        assert_eq!(y, 0.0);
    }

    #[test]
    fn at_the_edge_of_a_raised_slab_the_player_stands_on_it_not_beside_it() {
        // Flat terrain: a 40 m slab whose top is 0.6 m up. Its bounds radius
        // is the half diagonal (28 m), so stand 1 at yaw 0 is 8 m outside.
        let g = ground_of(&[slab(0.0, 0.0, 20.0, 0.6)]);
        for yaw in [0.0, 37.0, 90.0, 180.0, 270.0] {
            let (at, y) = stand_on(&g, ALL, [0.0, 0.3, 0.0], rh(20.0), yaw, 1.0);
            assert!((y - 0.6).abs() < 1e-4, "yaw {yaw}: ground {y}");
            assert!(at[0].abs() <= 20.0 && at[1].abs() <= 20.0, "yaw {yaw}: {at:?} off the slab");
            // At its edge: within a metre of it.
            assert!(at[0].abs().max(at[1].abs()) > 19.0, "yaw {yaw}: {at:?} not at the edge");
        }
        // Over 1: out on the floor beside it.
        let (at, y) = stand_on(&g, ALL, [0.0, 0.3, 0.0], rh(20.0), 0.0, 1.5);
        assert_eq!(y, 0.0);
        assert!(at[1] > 20.0);
    }

    #[test]
    fn on_a_slope_the_eye_follows_the_slope() {
        // Scree: rising 0.68 m a metre towards -x, its toe at x = 30.
        let slope = |x: f32, _z: f32| (30.0 - x) * 0.68;
        let g = ground_of(&[field(30.0, 60, slope)]);
        for (yaw, stand) in [(0.0, 1.0), (90.0, 1.0), (270.0, 0.5), (0.0, 0.0)] {
            let (at, y) = stand_on(&g, ALL, [0.0, 20.0, 0.0], rh(30.0), yaw, stand);
            let want = slope(at[0], at[1]);
            // The footprint's highest point: at most FOOT_M up the slope.
            assert!(y >= want - 1e-3 && y <= want + FOOT_M * 0.68 + 1e-3, "yaw {yaw} stand {stand}: {y} on a slope {want} there");
        }
    }

    #[test]
    fn over_a_dune_the_eye_is_over_the_crest_and_never_under_a_surface() {
        // Shorelines: a 12 m block, a dune 1.2 m high along its +z side, the
        // beach between, the block's top well over 1.7 m at its back.
        let dune = |_x: f32, z: f32| 0.8 + 1.2 * (-(z - 4.5).powi(2) / 2.0).exp() + 0.15 * z;
        let g = ground_of(&[field(6.0, 48, dune)]);
        let (at, y) = stand_on(&g, ALL, [0.0, 1.0, 0.0], rh(6.0), 0.0, 1.0);
        assert!(at[1] <= 6.0 && at[1] > 5.0, "{at:?}");
        let here = dune(at[0], at[1]);
        assert!(y >= here - 1e-3, "ground {y} under the dune's {here}");
        // The eye is over every surface within the footprint.
        let eye = y + 1.7;
        for k in 0..8 {
            let a = k as f32 * 0.785;
            let s = dune(at[0] + FOOT_M * a.cos(), at[1] + FOOT_M * a.sin());
            assert!(eye > s + 1.6, "{eye} vs {s}");
        }
    }

    #[test]
    fn at_a_caves_mouth_the_player_stands_on_its_floor_not_on_the_roof_beside_the_head() {
        // terrain-caves (first-view-empty, 2026-11-15): the passage's floor
        // 0.6 m up, running from its mouth at z = 0 to z = -10; the roof's
        // outer lip, 4.9 m up, just to the right of the line the player walks
        // in on. Stand 1 at yaw 0 walks in to the mouth; the lip lies within
        // the footprint, and the old rule stood the player on it (eye 6.6 m,
        // over the cave: the first view showed nothing of it).
        let floor = slab(0.0, -5.0, 5.0, 0.6);
        let lip = vec![[[0.2, 4.9, -2.0], [2.0, 4.9, 0.0], [2.0, 4.9, -2.0]], [[0.2, 4.9, -2.0], [0.2, 4.9, 0.0], [2.0, 4.9, 0.0]]];
        let g = ground_of(&[floor.clone(), lip]);
        let (at, y) = stand_on(&g, ALL, [0.0, 2.5, -5.0], 7.0, 0.0, 1.0);
        assert!(at[1] <= 0.0 && at[1] > -0.6, "at the mouth: {at:?}");
        assert!((y - 0.6).abs() < 1e-4, "on the floor, not the roof: ground {y}");
        // A stone under one foot (0.4 m over the floor) still counts.
        let stone = slab(0.25, -0.1, 0.1, 1.0);
        let g = ground_of(&[floor, stone]);
        let (_, y) = stand_on(&g, ALL, [0.0, 2.5, -5.0], 7.0, 0.0, 1.0);
        assert!((y - 1.0).abs() < 1e-4, "the stone under a foot: {y}");
    }

    #[test]
    fn a_hole_in_the_middle_keeps_the_floor_and_a_sky_item_is_never_ground() {
        // A cloud's lobes (placement 1) over the player: not ground.
        let g = ground_of(&[slab(0.0, 0.0, 30.0, 0.0), slab(0.0, 0.0, 4.0, 9.0)]);
        let ground_only = |p: u32| p == 0;
        let (_, y) = stand_on(&g, ground_only, [0.0, 4.0, 0.0], rh(30.0), 0.0, 0.0);
        assert_eq!(y, 0.0);
        // Counting it (the old rule) puts the player on top of the cloud.
        let (_, y) = stand_on(&g, ALL, [0.0, 4.0, 0.0], rh(30.0), 0.0, 0.0);
        assert!((y - 9.0).abs() < 1e-4);
        // Only sky items: no ground but the floor.
        let g = ground_of(&[slab(0.0, 0.0, 4.0, 9.0)]);
        let (at, y) = stand_on(&g, |p| p != 0, [0.0, 8.0, 0.0], rh(4.0), 0.0, 0.0);
        assert_eq!((at, y), ([0.0, 0.0], 0.0));
    }

    #[test]
    fn a_volume_in_the_air_is_drawn_ahead_at_its_altitude_and_wholly_in_view() {
        // The library's cumulus: 8 m wide, its base 6 m up, about 11 m tall.
        let (lo, hi) = ([-4.0, 5.6, -1.6], [4.0, 11.2, 1.6]);
        let eye = [0.0, 1.7, 0.0];
        for (yaw, pitch, fov_y, aspect) in [(0.0, 17.3, 46.7, 1.778), (90.0, 17.3, 46.7, 1.778), (0.0, 0.0, 46.7, 1.778), (200.0, 30.0, 40.0, 1.5)] {
            let o = air_offset(lo, hi, eye, yaw, pitch, fov_y, aspect);
            assert_eq!(o[1], 0.0, "its altitude is kept");
            let (a, b) = ([lo[0] + o[0], lo[1], lo[2] + o[2]], [hi[0] + o[0], hi[1], hi[2] + o[2]]);
            // Never round or over the eye.
            assert!(!(eye[0] >= a[0] && eye[0] <= b[0] && eye[2] >= a[2] && eye[2] <= b[2]), "yaw {yaw}: over the eye");
            // Ahead of the player.
            let y = yaw.to_radians();
            let ahead = -y.sin() * ((a[0] + b[0]) * 0.5) - y.cos() * ((a[2] + b[2]) * 0.5);
            assert!(ahead > 4.0, "yaw {yaw}: {ahead}");
            if pitch > 10.0 {
                assert!(box_in_view(a, b, eye, yaw, pitch, fov_y, aspect), "yaw {yaw} pitch {pitch}");
            }
        }
        // The nearest such distance: a little nearer and it no longer fits.
        let o = air_offset(lo, hi, eye, 0.0, 17.3, 46.7, 1.778);
        let near = [o[0], 0.0, o[2] * 0.97];
        assert!(!box_in_view([lo[0] + near[0], lo[1], lo[2] + near[2]], [hi[0] + near[0], hi[1], hi[2] + near[2]], eye, 0.0, 17.3, 46.7, 1.778));
    }

    #[test]
    fn the_grid_finds_what_a_plain_search_finds() {
        let bumps = |x: f32, z: f32| (x * 0.7).sin() * 2.0 + (z * 0.3).cos();
        let tris = field(25.0, 40, bumps);
        let g = ground_of(std::slice::from_ref(&tris));
        for k in 0..400 {
            let (x, z) = ((k as f32 * 7.31) % 60.0 - 30.0, (k as f32 * 3.17) % 60.0 - 30.0);
            let plain = tris.iter().filter(|t| faces_up(t)).filter_map(|t| tri_at(t, x, z)).fold(None, |m: Option<f32>, y| Some(m.map_or(y, |v| v.max(y))));
            assert_eq!(g.top(x, z, ALL), plain, "{x} {z}");
        }
    }

    #[test]
    fn the_eye_line_says_when_the_eye_is_inside_a_volume() {
        let l = eye_line([0.0, 8.0, 0.0], [0.0, 8.0, -1.0], [0.0, 1.7, 0.0, 17.3, 75.0], Some(6.3), None, false, &[([-4.0, 5.6, -1.6], [4.0, 11.2, 1.6])]);
        assert!(l.starts_with("evani-field-eye {") && l.contains("\"inside\":true") && l.contains("\"ground\":null"), "{l}");
        let l = eye_line([0.0, 1.7, 0.0], [0.0, 2.0, -1.0], [0.0, 1.7, 0.0, 17.3, 75.0], None, None, false, &[([-4.0, 5.6, -12.0], [4.0, 11.2, -9.0])]);
        assert!(l.contains("\"inside\":false"), "{l}");
        // A fog bank lying on the ground: stood in, not inside a cloud.
        let l = eye_line([0.0, 1.7, 0.0], [0.0, 1.7, -1.0], [0.0, 1.7, 0.0, 0.0, 60.0], None, None, false, &[([-300.0, 0.0, -300.0], [300.0, 30.0, 300.0])]);
        assert!(l.contains("\"inside\":false"), "{l}");
    }
}
