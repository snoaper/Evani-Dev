//! Individual shoots, bells and field flowers. The stand depends on the
//! absolute cell address and the same soil channels as the visible ground.
use super::{Grid, Mesh, P, survey::hub};
use std::f32::consts::TAU;

struct Random(u64);
impl Random {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut h = self.0;
        h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((h ^ (h >> 31)) >> 40) as f32 / 16777216.
    }
}

fn add(m: &mut Mesh, p: P, n: P) {
    m.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
}

/// A folded leaf tapers out from a narrow foot, with a second gradient
/// passing across the two shoulders of the blade.
fn blade(m: &mut Mesh, [x, y, z]: P, angle: f32, height: f32, reach: f32, w: f32) {
    let (s, c) = angle.sin_cos();
    let point = |u: f32, h: f32, v: f32| {
        [
            x + reach * u * c - w * v * s,
            y + height * h,
            z + reach * u * s + w * v * c,
        ]
    };
    let slope = (height / height.hypot(reach)).min(0.95);
    let lift = (1. - slope * slope).sqrt();
    let n = [-c * slope, lift, -s * slope];
    let screen = |v: f32| [(n[0] - s * v) * 0.8, n[1] * 0.8, (n[2] + c * v) * 0.8];
    let i = m.vertices.len() as u32;
    add(m, point(0., 0., 0.), n);
    add(m, point(0.427, 0.738, -1.), screen(-0.75));
    add(m, point(0.427, 0.738, 1.), screen(0.75));
    add(m, point(0.579, 0.866, 0.0), n);
    add(m, point(1., 1., 0.), n);
    m.indices.extend([
        i,
        i + 2,
        i + 3,
        i,
        i + 3,
        i + 1,
        i + 1,
        i + 3,
        i + 4,
        i + 3,
        i + 2,
        i + 4,
    ]);
}

fn cubes(m: &mut Mesh, p: P, span: P) {
    // All coordinates, including centres of odd runs, are measured in
    // Fine cubes. The lower surface is buried in the terrain.
    let lo: P = std::array::from_fn(|i| (p[i] * 16. - span[i] * 0.5).round() / 16.);
    for axis in 0..3 {
        let u = (axis + 1) % 3;
        let v = (axis + 2) % 3;
        for side in [-1., 1.] {
            if axis == 1 && side < 0. {
                continue;
            }
            let mut n = [0.; 3];
            n[axis] = side;
            let index = m.vertices.len() as u32;
            for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let mut q = lo;
                q[axis] += (side + 1.) * span[axis] / 32.;
                q[u] += (a * side + 1.) * span[u] / 32.;
                q[v] += (b + 1.) * span[v] / 32.;
                add(m, q, n);
            }
            m.indices
                .extend([index, index + 1, index + 2, index, index + 2, index + 3]);
        }
    }
}

pub(super) fn scatter(g: &Grid) -> [Mesh; 3] {
    let mut m: [Mesh; 3] = std::array::from_fn(|_| Mesh::default());
    let mut r = Random(
        u64::from(g.growth)
            ^ (g.key[0] as u64).wrapping_mul(0xd6e8_feb8_6659_fd93)
            ^ (g.key[1] as u64).wrapping_mul(0x6eed_0e9d_a4d9_4a4f),
    );
    for i in 0..64 {
        for j in 0..64 {
            let p = g.node(i, j);
            if g.style == "WK01" && g.normal(i, j)[1] < 0.82 {
                continue;
            }
            let edge = p.road.min(p.path).min(p.pavement);
            // Clusters follow the surveyed field instead of distributing
            // isolated tufts uniformly over the entire countryside.
            let field = 0.16 + 0.23 * p.field + 0.12 * p.moisture + 0.16 * p.woods;
            let density = field + if edge < 2.33 { 0.26 } else { 0. };
            if edge < 0.617 || r.next() > density {
                continue;
            }
            let x = i as f32 + 0.214 + r.next() * 0.552;
            let z = j as f32 + 0.214 + r.next() * 0.552;
            let (ax, az) = (g.local[0] + x as f64, g.local[1] + z as f64);
            if hub(ax, az) || g.road_distance(ax, az) < 0.36 {
                continue;
            }
            let h = g.surface(ax, az);
            let height = 0.13 + 0.171 * r.next();
            let bloom = r.next() < 0.126 + 0.24 * p.field;
            if g.blocks {
                // Place each stand wholly inside one level half-metre tile.
                // All shoots, calyx and lobes touch by a whole Fine face.
                let x = (x * 2.).floor() * 0.5 + 0.25;
                let z = (z * 2.).floor() * 0.5 + 0.25;
                let n = (height * 16.).round().max(3.);
                cubes(&mut m[0], [x, h + n / 32., z], [2., n, 2.]);
                for s in [-1., 1.] {
                    let rise = if s > 0. { 2. } else { 1. };
                    cubes(
                        &mut m[0],
                        [x + s * 0.125, h + rise / 32., z],
                        [2., rise, 2.],
                    );
                }
                if bloom {
                    let y = h + n / 16.;
                    cubes(&mut m[1], [x, y + 1. / 16., z], [2., 2., 2.]);
                    for v in [-0.125, 0.125] {
                        for [dx, dz] in [[v, 0.], [0., v]] {
                            cubes(&mut m[2], [x + dx, y + 0.03125, z + dz], [2., 1., 2.]);
                        }
                    }
                }
                continue;
            }
            let direction = TAU * r.next();
            let width = match g.style.as_str() {
                "WK22" => 0.013,
                "WK01" => 0.043,
                "WK14" => 0.031,
                _ => 0.023,
            };
            for k in 0..5 {
                blade(
                    &mut m[0],
                    [x, h - 0.044, z],
                    direction + k as f32 * 2.39,
                    height * (0.67 + 0.54 * r.next()),
                    0.07 + r.next() * 0.139,
                    width,
                );
            }
            // Spread short shoots onto the actual slope around the taller
            // crown. Offset roots stop each square metre reading as one dot.
            let tuft_count = if edge < 3.0 || p.field > 0.52 { 6 } else { 3 };
            for k in 0..tuft_count {
                let (s, c) = (direction + 2.4 * k as f32).sin_cos();
                let radius = 0.097 + 0.34 * r.next();
                let u = (x + c * radius).clamp(0.01, 63.99);
                let v = (z + s * radius).clamp(0.01, 63.99);
                let wx = g.local[0] + u as f64;
                let wz = g.local[1] + v as f64;
                if hub(wx, wz)
                    || g.road_distance(wx, wz) < 0.20
                    || p.path.min(p.pavement) < radius + 0.26
                {
                    continue;
                }
                let ground = g.surface(wx, wz);
                let reach = 0.050 + 0.080 * r.next();
                let lift = height * (0.31 + 0.53 * r.next());
                for j in 0..3 {
                    blade(
                        &mut m[0],
                        [u, ground - 0.017, v],
                        direction + 1.66 * j as f32 + 0.35 * k as f32,
                        lift,
                        reach,
                        width * 0.59,
                    );
                }
            }
            if !bloom {
                continue;
            }
            // A closed stem and a seed head keep the silhouette even when
            // viewed along the fold of a single blade at ground level.
            let (s, c) = direction.sin_cos();
            let rise = if g.ink { height * 1.83 } else { height + 0.072 };
            let tip = [x + 0.066 * c, h + rise, z + 0.066 * s];
            let base = [x, h - 0.04, z];
            spire(&mut m[0], base, tip, 0.011);
            if g.ink {
                for j in 0..4 {
                    let t = 0.46 + j as f32 * 0.153;
                    let p = std::array::from_fn(|i| base[i] + (tip[i] - base[i]) * t);
                    for sign in [-1., 1.] {
                        blade(
                            &mut m[1],
                            p,
                            direction + sign * 1.57,
                            0.099,
                            0.162 - 0.029 * j as f32,
                            0.019,
                        );
                    }
                }
                continue;
            }
            let (count, reach, petal_width, lift) = match g.style.as_str() {
                "WK01" => (5, 0.104, 0.061, 0.029),
                "WK04" => (7, 0.083, 0.028, 0.041),
                _ => (4, 0.077, 0.059, 0.065),
            };
            let colour = if r.next() < 0.584 { 1 } else { 2 };
            let reach = reach * if g.style == "WK01" { 1.43 } else { 1.18 };
            let petal_width = petal_width * 1.35;
            for k in 0..count {
                let turn = direction + TAU * k as f32 / count as f32;
                blade(
                    &mut m[colour],
                    tip,
                    turn,
                    lift + r.next() * 0.022,
                    reach,
                    petal_width,
                );
            }
            spire(
                &mut m[3 - colour],
                tip,
                [tip[0], tip[1] + lift + 0.016, tip[2]],
                0.032,
            );
        }
    }
    m
}

// A pointed, five-sided flower heart or stem tapered towards the tip.
// Normals are shared across the facets for soft highlights.
fn spire(m: &mut Mesh, base: P, tip: P, r: f32) {
    let start = m.vertices.len() as u32;
    let centre = std::array::from_fn::<_, 3, _>(|i| base[i] + (tip[i] - base[i]) * 0.66);
    for j in 0..5 {
        let (s, c) = (TAU * j as f32 / 5.).sin_cos();
        add(
            m,
            [base[0] + c * r * 0.59, base[1], base[2] + s * r * 0.59],
            [c, 0., s],
        );
        add(
            m,
            [centre[0] + c * r, centre[1], centre[2] + s * r],
            [c * 0.8, 0.6, s * 0.8],
        );
        let a = start + 2 * j;
        let b = start + (2 * j + 2) % 10;
        m.indices
            .extend([a, a + 1, b, b, a + 1, b + 1, a + 1, start + 10, b + 1]);
    }
    add(m, tip, [0., 1., 0.]);
}
