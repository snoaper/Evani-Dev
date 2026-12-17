//! Block meshes: the greedy rectangle mesher and a block's painted shell.
//!
//! [`greedy`] is the rectangle merge of the library's fine-block mesher
//! (evani-procedural-lib `fine_blocks/mesh.rs`, the Cinematic Pixel 5 cm
//! cubes), moved here so both use one copy: it merges a slice of face keys
//! into the largest rectangles of one key, row by row. [`quad`] writes one
//! rectangle with the winding its normal wants, in the engine's mesh layout
//! (position and normal, six floats a vertex; `u32` indices).
//!
//! [`shell`] paints a box of blocks: every outer face is cut into its
//! texels ([`crate::surface::sample`]), each texel's place on its ramp is
//! rounded to [`TONES_PER_STEP`] tones a step, and each face's texels are
//! merged into rectangles of one tone of one ramp (the block's own, its
//! accent, host, lip block or overlay) and one glow, one [`Painted`] each. No light is
//! painted in (docs/VOXEL_STYLE.md: the look adds it).

use crate::block::{Block, Ramp};
use crate::surface::{self, FULL};

/// One vertex: position then normal.
pub type Vertex = [f32; 6];

/// Tones a ramp step is cut into when a face becomes parts of one colour.
pub const TONES_PER_STEP: u32 = 16;

/// Rectangles in the engine's mesh layout.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Quads {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Quads {
    /// Triangles so far.
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }
}

/// Append the quad `p` (four corners in order round it) facing `n`: the
/// triangles are wound so their front faces along `n`.
pub fn quad(vertices: &mut Vec<Vertex>, indices: &mut Vec<u32>, p: [[f32; 3]; 4], n: [f32; 3]) {
    let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
    let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
    let c = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
    let out = c[0] * n[0] + c[1] * n[1] + c[2] * n[2] >= 0.0;
    let base = vertices.len() as u32;
    for q in p {
        vertices.push([q[0], q[1], q[2], n[0], n[1], n[2]]);
    }
    if out {
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    } else {
        indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
}

/// Merge `mask` (`nu` across, `nv` down, row-major; 0: no face) into the
/// largest rectangles of one key: for each, `emit(u, v, width, height,
/// key)`. The mask is cleared as it goes.
pub fn greedy(mask: &mut [usize], nu: usize, nv: usize, mut emit: impl FnMut(usize, usize, usize, usize, usize)) {
    for iv in 0..nv {
        let mut iu = 0;
        while iu < nu {
            let k = mask[iv * nu + iu];
            if k == 0 {
                iu += 1;
                continue;
            }
            let mut w = 1;
            while iu + w < nu && mask[iv * nu + iu + w] == k {
                w += 1;
            }
            let mut h = 1;
            'grow: while iv + h < nv {
                for x in 0..w {
                    if mask[(iv + h) * nu + iu + x] != k {
                        break 'grow;
                    }
                }
                h += 1;
            }
            for y in 0..h {
                for x in 0..w {
                    mask[(iv + y) * nu + iu + x] = 0;
                }
            }
            emit(iu, iv, w, h, k);
            iu += w;
        }
    }
}

/// The faces of one tone of one ramp of a block's shell.
#[derive(Debug, Clone, PartialEq)]
pub struct Painted {
    /// The ramp it is a tone of (the block's own, or another it draws with).
    pub ramp: Ramp,
    /// Its place on the ramp (0 shade .. 3 highlight).
    pub t: f32,
    /// The colour there (linear light).
    pub rgb: [f32; 3],
    /// Drawn unlit with the block's glow (a glowing texel, G1).
    pub glow: bool,
    pub quads: Quads,
}

/// The painted outer faces of a box of `cubes` blocks (along x, y and z) of
/// `block`, built to `seed`: standing on y = 0 with its base centred on
/// the origin, its bottom left out (it stands on the ground). Each face is
/// one texel grid (S1), so neighbouring blocks in the box show their seams.
pub fn shell(block: &Block, cubes: [u32; 3], seed: u32) -> Vec<Painted> {
    let g = block.size.texels_per_m() as f32;
    let per = block.size.texels_per_cube() as usize;
    let edge = block.size.edge_m();
    let n = cubes.map(|c| c.max(1) as usize * per);
    let size = cubes.map(|c| c.max(1) as f32 * edge);
    let at = [-size[0] * 0.5, 0.0, -size[2] * 0.5];
    let bins = (3 * TONES_PER_STEP + 1) as usize;
    // One key a tone of a ramp and a glow; the block's own ramp first.
    let mut keys: Vec<(Ramp, usize, bool)> = Vec::new();
    let mut out: Vec<Quads> = Vec::new();
    for axis in 0..3 {
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        for sign in [1.0f32, -1.0] {
            if axis == 1 && sign < 0.0 {
                continue;
            }
            let mut tn = [0.0; 3];
            tn[axis] = sign;
            let plane = if sign > 0.0 { size[axis] } else { 0.0 };
            let mut mask = vec![0usize; n[u] * n[v]];
            for iv in 0..n[v] {
                for iu in 0..n[u] {
                    let mut p = [0.0; 3];
                    p[axis] = plane;
                    p[u] = (iu as f32 + 0.5) / g;
                    p[v] = (iv as f32 + 0.5) / g;
                    let s = surface::sample(block, p, tn, axis, FULL, seed);
                    let bin = ((s.t.clamp(0.0, 3.0) * TONES_PER_STEP as f32).round() as usize).min(bins - 1);
                    let key = (s.ramp, bin, s.glow > 0.0);
                    let k = keys.iter().position(|x| *x == key).unwrap_or_else(|| {
                        keys.push(key);
                        out.push(Quads::default());
                        keys.len() - 1
                    });
                    mask[iv * n[u] + iu] = k + 1;
                }
            }
            greedy(&mut mask, n[u], n[v], |iu, iv, w, h, k| {
                let corner = |a: usize, b: usize| {
                    let mut p = [0.0; 3];
                    p[axis] = plane + at[axis];
                    p[u] = a as f32 / g + at[u];
                    p[v] = b as f32 / g + at[v];
                    p
                };
                let q = &mut out[k - 1];
                quad(&mut q.vertices, &mut q.indices, [corner(iu, iv), corner(iu + w, iv), corner(iu + w, iv + h), corner(iu, iv + h)], tn);
            });
        }
    }
    let mut painted: Vec<Painted> = keys
        .into_iter()
        .zip(out)
        .filter(|(_, q)| !q.indices.is_empty())
        .map(|((ramp, bin, glow), quads)| {
            let t = bin as f32 / TONES_PER_STEP as f32;
            Painted { ramp, t, rgb: crate::block::ramp_at(&ramp, t), glow, quads }
        })
        .collect();
    // The block's own ramp first, then the others in the order the faces
    // meet them; dark to light within each, unlit before glowing.
    let order: Vec<Ramp> = std::iter::once(block.ramp).chain(painted.iter().map(|p| p.ramp)).fold(Vec::new(), |mut v, r| {
        if !v.contains(&r) {
            v.push(r);
        }
        v
    });
    painted.sort_by(|a, b| {
        let ra = order.iter().position(|r| *r == a.ramp);
        let rb = order.iter().position(|r| *r == b.ramp);
        ra.cmp(&rb).then(a.t.total_cmp(&b.t)).then(a.glow.cmp(&b.glow))
    });
    painted
}

/// Whether a shell is whole cubes of `size`, unscaled (docs/VOXEL_STYLE.md
/// "Only the four sizes, never scaled"): its box spans a whole number of
/// cube edges along each axis and every corner sits on its size's texel
/// grid, measured from the box's own corner. `None`: it is; else what is off.
pub fn grid_problem(parts: &[Painted], size: crate::Size) -> Option<String> {
    let all = || parts.iter().flat_map(|p| p.quads.vertices.iter());
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for v in all() {
        for k in 0..3 {
            lo[k] = lo[k].min(v[k]);
            hi[k] = hi[k].max(v[k]);
        }
    }
    if lo[0] > hi[0] {
        return Some("the shell has no faces".into());
    }
    let whole = |x: f32| (x - x.round()).abs() < 1e-3;
    let axis = ["x", "y", "z"];
    for k in 0..3 {
        let cubes = (hi[k] - lo[k]) / size.edge_m();
        if !whole(cubes) || cubes.round() < 1.0 {
            return Some(format!("along {} it spans {} m, {cubes:.3} cubes of {} m: not whole cubes of its size", axis[k], hi[k] - lo[k], size.edge_m()));
        }
    }
    let g = size.texels_per_m() as f32;
    all().find_map(|v| (0..3).find(|&k| !whole((v[k] - lo[k]) * g)).map(|k| format!("a corner at {} = {} m is off the {} m grid", axis[k], v[k], 1.0 / g)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::Look;
    use crate::size::Size;

    const STONE: Block = Block {
        key: "voxel-block-stone",
        id: "block-stone",
        name: "Stone",
        seed: 2,
        ramp: [0x6f5f73, 0x877486, 0x9c8794, 0xb59fa7],
        size: Size::Large,
        looks: [Look::MOTTLE; 3],
        glow: 0.0,
        light: 0,
        dark: false,
        host: None,
        lip: None,
    };

    fn bounds(ps: &[Painted]) -> ([f32; 3], [f32; 3]) {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in ps.iter().flat_map(|p| p.quads.vertices.iter()) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        (lo, hi)
    }

    #[test]
    fn greedy_merges_rectangles_of_one_key_and_clears_the_mask() {
        // 1 1 2
        // 1 1 2
        // 0 3 3
        let mut m = vec![1, 1, 2, 1, 1, 2, 0, 3, 3];
        let mut got = vec![];
        greedy(&mut m, 3, 3, |u, v, w, h, k| got.push((u, v, w, h, k)));
        assert_eq!(got, [(0, 0, 2, 2, 1), (2, 0, 1, 2, 2), (1, 2, 2, 1, 3)]);
        assert!(m.iter().all(|&k| k == 0));
    }

    #[test]
    fn a_quad_faces_its_normal() {
        let (mut v, mut i) = (vec![], vec![]);
        quad(&mut v, &mut i, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]], [0.0, 1.0, 0.0]);
        let p = |k: usize| v[i[k] as usize];
        let (a, b, c) = (p(0), p(1), p(2));
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        assert!(e1[2] * e2[0] - e1[0] * e2[2] > 0.0, "the first triangle's normal points up");
    }

    #[test]
    fn a_large_block_is_one_metre_standing_on_the_ground_with_no_bottom() {
        let ps = shell(&STONE, [1, 1, 1], STONE.seed);
        let (lo, hi) = bounds(&ps);
        assert_eq!((lo, hi), ([-0.5, 0.0, -0.5], [0.5, 1.0, 0.5]));
        assert!(ps.iter().flat_map(|p| p.quads.vertices.iter()).all(|v| v[4] > -0.5), "no face looks down");
        // Five faces of 256 texels, merged: fewer quads than texels.
        let quads: usize = ps.iter().map(|p| p.quads.indices.len() / 6).sum();
        assert!(quads > 100 && quads < 5 * 256, "{quads} quads");
        // The rectangles cover the five faces exactly.
        let area: f32 = ps
            .iter()
            .flat_map(|p| p.quads.vertices.chunks(4))
            .map(|q| {
                let e1 = [q[1][0] - q[0][0], q[1][1] - q[0][1], q[1][2] - q[0][2]];
                let e2 = [q[3][0] - q[0][0], q[3][1] - q[0][1], q[3][2] - q[0][2]];
                let c = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
                (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()
            })
            .sum();
        assert!((area - 5.0).abs() < 1e-3, "area {area}");
        assert!(ps.windows(2).all(|w| w[0].t < w[1].t), "one part per tone, in order");
        assert!(ps.iter().all(|p| !p.glow));
    }

    #[test]
    fn every_size_fills_its_box_on_its_own_grid() {
        for (size, n) in [(Size::Medium, 4), (Size::Fine, 16), (Size::Tiny, 32)] {
            let b = Block { size, ..STONE };
            let ps = shell(&b, [n, n, n], 9);
            let (lo, hi) = bounds(&ps);
            assert!((hi[1] - 1.0).abs() < 1e-5 && (hi[0] - lo[0] - 1.0).abs() < 1e-5, "{size:?}: {lo:?} {hi:?}");
            let tris: usize = ps.iter().map(|p| p.quads.triangles()).sum();
            assert!(tris < 20_000, "{size:?}: {tris}");
        }
    }

    #[test]
    fn the_shell_is_built_to_its_seed() {
        assert_eq!(shell(&STONE, [1, 1, 1], 2), shell(&STONE, [1, 1, 1], 2));
        assert_ne!(shell(&STONE, [1, 1, 1], 2), shell(&STONE, [1, 1, 1], 5));
    }

    #[test]
    fn a_shell_is_whole_cubes_of_its_size_and_a_scaled_one_is_not() {
        for size in Size::ALL {
            let b = Block { size, ..STONE };
            for cubes in [[1, 1, 1], [3, 2, 1]] {
                assert_eq!(grid_problem(&shell(&b, cubes, 7), size), None, "{size:?} {cubes:?}");
            }
        }
        // Scaled by 1.2, or drawn at another size's edge: refused.
        let mut scaled = shell(&STONE, [1, 1, 1], 7);
        for p in &mut scaled {
            for v in &mut p.quads.vertices {
                for c in v.iter_mut() {
                    *c *= 1.2;
                }
            }
        }
        assert!(grid_problem(&scaled, Size::Large).is_some_and(|w| w.contains("not whole cubes")));
        assert!(grid_problem(&shell(&STONE, [1, 1, 1], 7), Size::Tiny).is_none(), "a 1 m box is 32 Tiny cubes");
        assert!(grid_problem(&shell(&Block { size: Size::Tiny, ..STONE }, [3, 1, 1], 7), Size::Large).is_some());
        assert!(grid_problem(&[], Size::Large).is_some());
    }
}
