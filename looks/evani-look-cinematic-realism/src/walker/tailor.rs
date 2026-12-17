//! Sections run bottom to top. Front is +X and the actor's right is +Z.
//! The varying centre line is as important as the taper for the silhouette.
use super::*;

pub(super) type Section = [f32; 4]; // height, fore-aft offset, depth radius, width radius
pub(super) type Dye = (Mat, u32);

pub(super) const LINEN: Dye = (Mat::Cloth, 0xb6a994);
pub(super) const HEM: Dye = (Mat::Cloth, 0x887763);
pub(super) const EDGE: Dye = (Mat::Cloth, 0xd6c6ab);
pub(super) const WOOL: Dye = (Mat::Cloth, 0x514b40);
pub(super) const SEAM: Dye = (Mat::Cloth, 0x38352e);
pub(super) const LEATHER: Dye = (Mat::Cloth, 0x593824);
pub(super) const SADDLE: Dye = (Mat::Cloth, 0x70452e);
pub(super) const WELT: Dye = (Mat::Cloth, 0x362419);
pub(super) const WEAR: Dye = (Mat::Cloth, 0x996c49);
pub(super) const BRASS: Dye = (Mat::Metal, 0xc29456);
pub(super) const SKIN: Dye = (Mat::Skin, 0xb98060);
pub(super) const BLUSH: Dye = (Mat::Skin, 0xa6664a);

/// A continuous surface with shared meridians. Recompute normals from the
/// final shape, including undercut folds, profile changes and facial planes.
pub(super) fn form(
    b: &mut Batch,
    dye: Dye,
    rings: &[Section],
    n: usize,
    warp: impl Fn(P, f32) -> P,
) {
    let mut pts = Vec::with_capacity(n * rings.len());
    for &[y, x, depth, width] in rings {
        for j in 0..n {
            let a = TAU * j as f32 / n as f32;
            let (s, c) = a.sin_cos();
            pts.push(warp([x + depth * c, y, width * s], a));
        }
    }
    let mesh = b.mesh(dye.0, dye.1);
    let base = mesh.vertices.len() as u32;
    let last = rings.len() - 1;
    for i in 0..=last {
        for j in 0..n {
            let p = pts[n * i + j];
            let across = sub(pts[n * i + (j + 1) % n], pts[n * i + (j + n - 1) % n]);
            let up = sub(
                pts[n * (i + 1).min(last) + j],
                pts[n * i.saturating_sub(1) + j],
            );
            let [u, v, w] = unit(cross(up, across));
            mesh.vertices.push([p[0], p[1], p[2], u, v, w]);
            if i < last {
                let left = base + (n * i + j) as u32;
                let right = base + (n * i + (j + 1) % n) as u32;
                let step = n as u32;
                mesh.indices
                    .extend([left, left + step, right, right, left + step, right + step]);
            }
        }
    }
    // Duplicate the cut edge so a leather sole or hem has a crisp lip.
    for (row, top) in [(0, false), (last, true)] {
        let start = mesh.vertices.len() as u32;
        let ring = &pts[n * row..n * (row + 1)];
        let centre = mul(ring.iter().copied().fold([0.; 3], add), 1. / n as f32);
        let normal = if top { 1. } else { -1. };
        for &[x, y, z] in std::iter::once(&centre).chain(ring) {
            mesh.vertices.push([x, y, z, 0., normal, 0.]);
        }
        // A narrow curved panel can be concave in plan. Close that
        // profile across the grain, pairing opposite points at equal Z.
        // A centre fan would backtrack through the inside of the fold.
        if n.is_multiple_of(4)
            && (0..n).any(|j| cross(sub(ring[j], centre), sub(ring[(j + 1) % n], centre))[1] >= 0.)
        {
            let quarter = n / 4;
            let index = |i: usize| start + 1 + (i % n) as u32;
            for k in 0..n / 2 {
                let a = index(n - quarter + k);
                let b = index(n - quarter + k + 1);
                let c = index(3 * quarter - k - 1);
                let d = index(3 * quarter - k);
                if b != c {
                    mesh.indices.extend(if top { [a, c, b] } else { [a, b, c] });
                }
                if d != a {
                    mesh.indices.extend(if top { [a, d, c] } else { [a, c, d] });
                }
            }
            continue;
        }
        for j in 0..n {
            let a = start + 1 + j as u32;
            let c = start + 1 + ((j + 1) % n) as u32;
            mesh.indices
                .extend(if top { [start, c, a] } else { [start, a, c] });
        }
    }
}

pub(super) fn fit(b: &mut Batch, dye: Dye, rings: &[Section]) {
    form(b, dye, rings, 28, |p, _| p);
}

/// Bias the cut diagonally round the limb. Two frequencies model gathered
/// cloth between successive folds instead of a surface of revolution.
pub(super) fn gather(b: &mut Batch, dye: Dye, rings: &[Section], phase: f32, amount: f32) {
    form(b, dye, rings, 32, |[x, y, z], a| {
        let drape = (a * 5. + phase + y * 19.).sin() + 0.55 * (a * 8. - y * 27. + phase).sin();
        let k = 1. + amount * drape;
        let slant = amount * (0.17 * (a + phase + y * 13.).cos() + 0.07 * (2. * a - y * 15.).sin());
        [x * k, y + slant, z * k]
    });
}

/// Subdivide the pattern at a few millimetres per ring before adding
/// local folds. A coarse pattern alone averages their normals away.
pub(super) fn subdivide(pattern: &[Section]) -> Vec<Section> {
    let mut rows = Vec::new();
    for pair in pattern.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let n = ((b[0] - a[0]) / 0.0035).ceil() as usize;
        for i in 0..n {
            let t = i as f32 / n as f32;
            rows.push(std::array::from_fn(|j| a[j] + (b[j] - a[j]) * t));
        }
    }
    rows.push(pattern[pattern.len() - 1]);
    rows
}

/// Each tuck has a raised rolled lip and a hollow on its compressed side.
/// The bias changes round the limb. Fold depth fades on the taut side.
pub(super) fn tuck(y: f32, a: f32, folds: &[[f32; 5]]) -> f32 {
    folds
        .iter()
        .map(|&[h, width, depth, bias, phase]| {
            let angle = a + phase;
            let v = (y - h + bias * angle.cos() + 0.004 * (3. * a + phase).sin()) / width;
            let crest = (-v * v).exp();
            let valley = (-1.5 * (v + 1.35).powi(2)).exp();
            depth * (crest - 0.54 * valley) * (0.61 + 0.39 * (angle + 0.38).sin())
        })
        .sum()
}

/// Follow the displaced surface with the seam so it does not bridge the
/// hollows. The centre line and joint origins remain those of the pattern.
pub(super) fn rumple(
    b: &mut Batch,
    dye: Dye,
    pattern: &[Section],
    side: f32,
    folds: &[[f32; 5]],
) -> Vec<P> {
    let rows = subdivide(pattern);
    let warp = |[x, y, z]: P, a: f32| {
        let (s, c) = a.sin_cos();
        let bias = a * side;
        let d = tuck(y, bias, folds)
            + 0.0023 * (5. * bias + y * 19.).sin()
            + 0.0014 * (9. * bias - y * 33.).sin();
        [x + c * d, y, z + s * d]
    };
    form(b, dye, &rows, 64, warp);
    rows.iter()
        .map(|&[y, x, d, w]| {
            let a = side * (1.89 + 0.083 * (14. * y).sin());
            warp([x + (d + 0.001) * a.cos(), y, (w + 0.001) * a.sin()], a)
        })
        .collect()
}

/// Short contrasting stitches inside a rolled seam.
pub(super) fn stitching(b: &mut Batch, path: &[P], dye: Dye) {
    for pair in path.windows(2).step_by(2) {
        b.rod(
            dye.0,
            dye.1,
            pair[0],
            lerp(pair[0], pair[1], 0.90),
            0.00125,
            6,
        );
    }
}

pub(super) fn oval(b: &mut Batch, (m, col): Dye, p: P, radii: P) {
    b.ellipsoid(m, col, p, mul(radii, 2.), 16);
}

pub(super) fn piping(b: &mut Batch, (m, col): Dye, line: &[P], r: f32) {
    let path: Vec<_> = line.iter().map(|&p| (p, r)).collect();
    b.tube(m, col, &path, 8);
}

/// Leather strap through paired edges. Rounded edges and the slightly
/// raised centre catch light separately, including on the return side.
pub(super) fn strap(b: &mut Batch, dye: Dye, edges: &[(P, P)], trim: Dye) {
    let centre = |i: usize| {
        let (a, c) = edges[i];
        let (p, q) = edges[i.saturating_sub(1)];
        let (r, s) = edges[(i + 1).min(edges.len() - 1)];
        let along = sub(add(r, s), add(p, q));
        let n = unit(cross(sub(c, a), along));
        add(lerp(a, c, 0.5), mul(n, 0.0025))
    };
    for (i, pair) in edges.windows(2).enumerate() {
        let [(a, d), (c, e)] = [pair[0], pair[1]];
        let mid = centre(i);
        let end = centre(i + 1);
        for [u, v, w, x] in [[a, c, end, mid], [mid, end, e, d]] {
            b.quad(dye.0, dye.1, u, v, w, x);
            b.quad(dye.0, dye.1, u, x, w, v);
        }
    }
    for side in [false, true] {
        let line: Vec<_> = edges
            .iter()
            .map(|&(a, c)| if side { c } else { a })
            .collect();
        piping(b, trim, &line, 0.0022);
    }
}
