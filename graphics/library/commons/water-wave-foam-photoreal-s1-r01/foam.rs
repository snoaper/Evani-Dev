//! Wave foam (`water-wave-foam`, Evani.commons column 143, photoreal): the
//! foam a broken wave leaves on the sea, lying on plain, dark, nearly flat
//! water. Along the front of the plot a patch of fresh white foam, thick and
//! full of round bubble holes of every size; behind it the foam thins into
//! lace (a net of bubbly strands, wide in places, broken in others), and
//! further back only long, broken streaks are left, fewer and fainter until
//! they fade out at `reach`.
//!
//! The foam is real geometry: a sheet cut out of a field by marching squares
//! (its outline, the bubble holes and the strands are the mesh's own edges),
//! raised a little over the water and rounded at its edges, so it catches the
//! light like a thick, soft layer. The grid is fine where the bubbles are
//! small (3.5 cm at the front) and coarser behind, where the foam is
//! strands and streaks; each band's grid is twice its front neighbour's,
//! and the shared row is matched so no crack opens between them. The foam is
//! drawn in three shades by its thickness: white where it is thick, greyer
//! towards its thin edges and in the thin strands, where the dark water
//! shows through it.
//!
//! The water is a sheet with a low swell and two short wave trains across it
//! (a few centimetres), only the foam's staging. The front of the plot is +z
//! (the plot's `size` square is centred on the origin); a player standing
//! just in front of it, looking back over it, sees the fresh foam at their
//! feet and the streaks fading into the distance.
//!
//! Written fresh for Evani.Dev (marching squares and cell noise are standard
//! techniques); nothing copied.

use evani_procedural::{Output, ParamSpec as P, Part, Values, geo, noise};

/// Fresh foam (linear): a bright, slightly cool white.
pub const FOAM: [f32; 3] = [0.86, 0.88, 0.89];
/// The plain dark water under it (linear, a dark grey-teal).
pub const WATER: [f32; 3] = [0.011, 0.019, 0.019];
/// The plot's width by default (m).
pub const SIZE: f32 = 60.0;
/// How far back from the front the foam reaches by default (m).
pub const REACH: f32 = 50.0;

pub const PARAMS: [P; 6] = [
    P::num("size", SIZE, 8.0, 200.0).unit("m").describe("Width of the square of water (m)"),
    P::num("reach", REACH, 6.0, 190.0).unit("m").describe("How far back from the front the foam reaches before it fades out (m)"),
    P::num("fresh", 1.0, 0.0, 2.0).describe("Depth of the fresh, thick foam patch along the front (1: about 3.6 m; 0: none)"),
    P::num("lace", 1.0, 0.0, 2.0).describe("Width of the foam's lace and streaks (0: none)"),
    P::color("color", FOAM).describe("Foam colour"),
    P::color("water", WATER).describe("Water colour"),
];

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn fbm(x: f32, z: f32, seed: u32, octaves: u32) -> f32 {
    noise::fbm2(x, z, seed, octaves, 2.0, 0.5)
}

/// Cell noise in metres, cells `kx` by `kz` (m): the distance from (x, z) to
/// the nearest cell edge, measured on the ground whatever the cells'
/// stretch, the distance to the nearest cell's point, and that cell's hash
/// in [0, 1).
fn cells(x: f32, z: f32, kx: f32, kz: f32, seed: u32) -> (f32, f32, f32) {
    let (sx, sz) = (x / kx, z / kz);
    let (xi, zi) = (sx.floor() as i32, sz.floor() as i32);
    // (squared distance, point x, point z, cell hash) of the nearest two.
    let mut near = [(f32::MAX, 0.0f32, 0.0f32, 0.0f32); 2];
    for j in -1..=1 {
        for i in -1..=1 {
            let (cx, cz) = (xi + i, zi + j);
            let px = cx as f32 + 0.15 + 0.7 * noise::hash2(cx, cz, seed);
            let pz = cz as f32 + 0.15 + 0.7 * noise::hash2(cx, cz, seed ^ 0x5bd1_e995);
            let d2 = (px - sx) * (px - sx) + (pz - sz) * (pz - sz);
            let c = (d2, px, pz, noise::hash2(cx, cz, seed ^ 0x27d4_eb2f));
            if d2 < near[0].0 {
                near[1] = near[0];
                near[0] = c;
            } else if d2 < near[1].0 {
                near[1] = c;
            }
        }
    }
    let (a, b) = (near[0], near[1]);
    let (mut nx, mut nz) = (b.1 - a.1, b.2 - a.2);
    let l = (nx * nx + nz * nz).sqrt().max(1e-6);
    nx /= l;
    nz /= l;
    let (mx, mz) = ((a.1 + b.1) * 0.5, (a.2 + b.2) * 0.5);
    // The bisector's distance in cell space, then on the ground: a line
    // whose cell-space normal is n has the ground normal (nx/kx, nz/kz).
    let ds = ((sx - mx) * nx + (sz - mz) * nz).abs();
    let g = ((nx / kx) * (nx / kx) + (nz / kz) * (nz / kz)).sqrt().max(1e-6);
    let centre = (((sx - a.1) * kx).powi(2) + ((sz - a.2) * kz).powi(2)).sqrt();
    (ds / g, centre, a.3)
}

/// Round bubble holes of one size: the distance (m) outside the nearest
/// hole (negative inside it). A `share` of the cells (of `cell` m) hold a
/// hole, its radius from `rmin` to `rmax` of the cell.
fn holes(x: f32, z: f32, cell: f32, share: f32, rmin: f32, rmax: f32, seed: u32) -> f32 {
    let (_, c, h) = cells(x, z, cell, cell, seed);
    if h >= share {
        return 1.0;
    }
    c - cell * (rmin + (rmax - rmin) * (h / share))
}

/// The foam's field: positive (about metres in from its edge) where there is
/// foam, negative over open water.
struct Field {
    half: f32,
    reach: f32,
    fresh: f32,
    lace: f32,
    seed: u32,
}

impl Field {
    fn new(v: &Values, seed: u32) -> Self {
        let half = v.f("size").max(1.0) * 0.5;
        Self { half, reach: v.f("reach").min(half * 2.0).max(2.0), fresh: v.f("fresh").max(0.0), lace: v.f("lace").max(0.0), seed }
    }

    /// How far back from the front (m).
    fn back(&self, z: f32) -> f32 {
        self.half - z
    }

    /// The half width (m) the foam spreads to at `d` back: it fans out from
    /// the fresh patch as it drifts back.
    fn spread(&self, d: f32) -> f32 {
        (2.6 + 0.62 * d.max(0.0)) * 1.14
    }

    fn at(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let d = self.back(z);
        // The pattern wanders: a slow warp (swirls of a few metres) and a
        // quicker one.
        let wx = x + 1.5 * fbm(x * 0.21, z * 0.21, s ^ 0x11, 3) + 0.35 * fbm(x * 0.8, z * 0.8, s ^ 0x12, 2);
        let wz = z + 1.5 * fbm(x * 0.21 + 31.7, z * 0.21, s ^ 0x13, 3) + 0.35 * fbm(x * 0.8 + 9.1, z * 0.8, s ^ 0x14, 2);

        // Bubble holes: big dark gaps, open bubbles, small bubbles.
        let big = holes(wx, wz, 0.95, 0.4, 0.14, 0.38, s ^ 0x31);
        let mid = holes(wx, wz, 0.32, 0.82, 0.22, 0.48, s ^ 0x32);
        let small = holes(x, z, 0.15, 0.72, 0.25, 0.45, s ^ 0x33);

        // The fresh patch along the front: thick foam from about half a
        // metre back to `end`, its far edge ragged, broken by the holes.
        let mut f = -1.0f32;
        if self.fresh > 0.0 {
            let end = 3.6 * self.fresh + 1.4 * fbm(x * 0.21, 4.7, s ^ 0x21, 2);
            let start = d - 0.45 - 0.25 * fbm(x * 0.8, 1.3, s ^ 0x22, 2);
            let body = start.min(end - d) * 0.6 + 0.35 * fbm(wx * 0.45, wz * 0.45, s ^ 0x23, 3);
            f = body.min(big).min(mid).min(small);
        }

        if self.lace > 0.0 {
            // The lace: a net of bubbly strands, stretched along the wave
            // crests (x), wider in places, broken more and more further back.
            let (e1, _, _) = cells(wx, wz, 2.0, 1.15, s ^ 0x41);
            let wide = fbm(x * 0.22, z * 0.4, s ^ 0x42, 2);
            let w1 = (0.045 + 0.0065 * d) * (0.6 + 2.2 * (wide + 0.05).max(0.0)) * (1.0 - smoothstep(14.0, 28.0, d)) * self.lace;
            let brk1 = (0.38 - 0.02 * d.max(0.0)) - fbm(x * 0.28, z * 0.5, s ^ 0x43, 2);
            let lace = (0.5 * w1 - e1).min(brk1 * 0.6).min(small).min(mid + 0.03);
            // Behind it, long broken streaks, fewer and thinner until they
            // fade out at the reach.
            let (e2, _, _) = cells(wx, wz, 7.5, 2.8, s ^ 0x51);
            let fade = smoothstep(7.0, 15.0, d) * (1.0 - smoothstep(self.reach - 14.0, self.reach, d));
            let w2 = (0.05 + 0.005 * d) * fade * (0.5 + 1.4 * (fbm(x * 0.1, z * 0.25, s ^ 0x52, 2) + 0.15).max(0.0)) * self.lace;
            let brk2 = (0.05 - 0.006 * d) - fbm(x * 0.09, z * 0.22, s ^ 0x53, 2);
            let streak = (0.5 * w2 - e2).min(brk2 * 1.5);
            f = f.max(lace).max(streak);
        }

        // It thins out towards the sides of its fan and ends inside the plot.
        let side = (self.spread(d) * (1.0 + 0.12 * fbm(z * 0.08, 2.2, s ^ 0x61, 2)) - x.abs()) * 0.15;
        let plot = (self.half - x.abs() - 0.2).min(self.half + z - 0.2).min(d - 0.3);
        f.min(side).min(plot)
    }

    /// The foam's rounding (m): how far in from its edge it reaches its
    /// full thickness (finer at the front, where the bubbles are small).
    fn round(&self, d: f32) -> f32 {
        0.015 + 0.01 * d.max(0.0)
    }

    /// The full thickness (m): about 4 cm of fresh foam at the front, about
    /// a centimetre in the streaks.
    fn thick(&self, d: f32) -> f32 {
        0.012 + 0.028 * (-d.max(0.0) / 5.0).exp()
    }

    /// How high the foam's base floats over the water (m), against
    /// z-fighting far off.
    fn lift(&self, d: f32) -> f32 {
        0.006 + 0.0005 * d.max(0.0)
    }
}

/// The water's surface height (m): a low swell from the sea (crests along x)
/// and two shorter wave trains across it, a few centimetres in all, its
/// troughs over y = 0 (the asset's base: a host's ground plane there hid
/// the foam in the troughs in bands).
fn surface(x: f32, z: f32, seed: u32) -> f32 {
    let p = |k: u32| noise::hash2(k as i32, 7, seed) * std::f32::consts::TAU;
    0.1 + 0.05 * (0.55 * z + 0.08 * x + p(1)).sin() + 0.025 * (1.3 * z - 0.5 * x + p(2)).sin() + 0.015 * (1.1 * x + 1.6 * z + p(3)).sin()
}

/// The water sheet over the plot (rows closer together at the front), kept
/// as heights so the foam can sit on the sheet exactly as it is drawn.
struct Sea {
    half: f32,
    nx: usize,
    rows: Vec<f32>,
    h: Vec<f32>,
}

impl Sea {
    fn new(half: f32, density: f32, seed: u32) -> Self {
        let k = density.max(0.05).sqrt();
        let nx = ((96.0 * k).round() as usize).max(8);
        let mut rows = vec![0.0f32];
        let mut d = 0.0f32;
        while d < half * 2.0 {
            d = (d + (0.14 + 0.022 * d) / k).min(half * 2.0);
            rows.push(d);
        }
        let mut h = Vec::with_capacity(rows.len() * (nx + 1));
        for &d in &rows {
            for i in 0..=nx {
                h.push(surface(-half + 2.0 * half * i as f32 / nx as f32, half - d, seed));
            }
        }
        Self { half, nx, rows, h }
    }

    /// The sheet's height at (x, z), on its own triangles.
    fn height(&self, x: f32, z: f32) -> f32 {
        let dx = 2.0 * self.half / self.nx as f32;
        let fx = ((x + self.half) / dx).clamp(0.0, self.nx as f32 - 1e-3);
        let i = (fx.floor() as usize).min(self.nx - 1);
        let d = (self.half - z).clamp(0.0, self.half * 2.0);
        let j = self.rows.partition_point(|&r| r <= d).clamp(1, self.rows.len() - 1) - 1;
        let u = fx - i as f32;
        let v = ((d - self.rows[j]) / (self.rows[j + 1] - self.rows[j]).max(1e-6)).clamp(0.0, 1.0);
        let row = self.nx + 1;
        let at = |jj: usize, ii: usize| self.h[jj * row + ii];
        let (h00, h10, h01, h11) = (at(j, i), at(j, i + 1), at(j + 1, i), at(j + 1, i + 1));
        if u >= v { h00 + (h10 - h00) * u + (h11 - h10) * v } else { h00 + (h01 - h00) * v + (h11 - h01) * u }
    }

    fn mesh(&self) -> geo::Mesh {
        let mut b = geo::MeshBuilder::new();
        let row = self.nx + 1;
        for (j, &d) in self.rows.iter().enumerate() {
            for i in 0..row {
                let x = -self.half + 2.0 * self.half * i as f32 / self.nx as f32;
                b.vertex([x, self.h[j * row + i], self.half - d], [0.0, 1.0, 0.0]);
            }
        }
        let row = row as u32;
        for j in 0..self.rows.len() as u32 - 1 {
            for i in 0..self.nx as u32 {
                let a = j * row + i;
                // z falls with j, so (a, a+1, a+row+1) is counter-clockwise
                // from above: the sheet faces up. The same split as
                // `height`.
                b.tri(a, a + 1, a + row + 1);
                b.tri(a, a + row + 1, a + row);
            }
        }
        let mut m = b.finish();
        geo::smooth_normals(&mut m);
        m
    }
}

/// One band of the foam's grid: from `d0` back, `rows` rows of `cell` m.
struct Band {
    d0: f32,
    rows: u32,
    cell: f32,
}

/// The bands: 3.5 cm cells at the front, each band's cells twice its front
/// neighbour's.
fn bands(half: f32, density: f32) -> Vec<Band> {
    let mut c = 0.035 / density.max(0.05).sqrt();
    let mut d0 = 0.0f32;
    let mut out = Vec::new();
    for t in [4.2f32, 10.5, 21.0, 35.0, f32::MAX] {
        let t = t.min(half * 2.0);
        if d0 >= half * 2.0 - 1e-3 {
            break;
        }
        let rows = ((t - d0) / c).round().max(1.0) as u32;
        out.push(Band { d0, rows, cell: c });
        d0 += rows as f32 * c;
        c *= 2.0;
    }
    out
}

/// The foam's three shades by thickness: 0 thin edges and strands, 1 between,
/// 2 thick.
fn shade(t: f32) -> usize {
    if t < 0.35 {
        0
    } else if t < 0.7 {
        1
    } else {
        2
    }
}

/// How old the foam is about here, in about [-0.5, 0.5]: older foam is
/// thinner and greyer, in patches of a metre or two.
fn age(x: f32, z: f32, seed: u32) -> f32 {
    fbm(x * 0.55, z * 0.55, seed ^ 0x91, 3) + 0.5 * fbm(x * 2.1, z * 2.1, seed ^ 0x92, 2)
}

/// The foam of one band: marching squares on the field, raised over the
/// water, each triangle with its shade.
fn band_foam(f: &Field, sea: &Sea, band: &Band, last: bool) -> (geo::Mesh, Vec<usize>) {
    let c = band.cell;
    let d1 = band.d0 + band.rows as f32 * c;
    let xmax = (f.spread(d1) * 1.2 + 0.6).min(f.half);
    let m = (xmax / c).ceil() as i64;
    let nx = (2 * m + 1) as usize;
    let nz = band.rows as usize + 1;
    let pos = |i: usize, j: usize| -> (f32, f32) { ((i as i64 - m) as f32 * c, f.half - (band.d0 + j as f32 * c)) };
    // The field and the thickness ratio at every node.
    let mut phi = vec![0.0f32; nx * nz];
    let mut tt = vec![0.0f32; nx * nz];
    for j in 0..nz {
        for i in 0..nx {
            let (x, z) = pos(i, j);
            let v = f.at(x, z);
            phi[j * nx + i] = v;
            tt[j * nx + i] = (v / f.round(f.back(z))).clamp(0.0, 1.0);
        }
    }
    // The back row meets the next band's coarser grid: its in-between nodes
    // take their neighbours' mean, so the two outlines meet exactly.
    if !last {
        let j = nz - 1;
        for i in 1..nx - 1 {
            if (i as i64 - m) % 2 != 0 {
                phi[j * nx + i] = 0.5 * (phi[j * nx + i - 1] + phi[j * nx + i + 1]);
                tt[j * nx + i] = 0.5 * (tt[j * nx + i - 1] + tt[j * nx + i + 1]);
            }
        }
    }
    let mut b = geo::MeshBuilder::new();
    let mut tvals: Vec<f32> = Vec::new();
    let mut corner = vec![u32::MAX; nx * nz];
    let mut hedge = vec![u32::MAX; nx * nz];
    let mut vedge = vec![u32::MAX; nx * nz];
    let height = |x: f32, z: f32, t: f32| -> f32 {
        let d = f.back(z);
        sea.height(x, z) + f.lift(d) + f.thick(d) * t * t * (3.0 - 2.0 * t)
    };
    let node = |b: &mut geo::MeshBuilder, tv: &mut Vec<f32>, corner: &mut [u32], i: usize, j: usize| -> u32 {
        let k = j * nx + i;
        if corner[k] == u32::MAX {
            let (x, z) = pos(i, j);
            let t = tt[k];
            corner[k] = b.vertex([x, height(x, z, t), z], [0.0, 1.0, 0.0]);
            tv.push(t);
        }
        corner[k]
    };
    // A crossing on the edge from node a to node b (index k in its table).
    let cross = |b: &mut geo::MeshBuilder, tv: &mut Vec<f32>, table: &mut [u32], k: usize, a: (usize, usize), bb: (usize, usize)| -> u32 {
        if table[k] == u32::MAX {
            let (pa, pb) = (phi[a.1 * nx + a.0], phi[bb.1 * nx + bb.0]);
            let s = (pa / (pa - pb)).clamp(0.0, 1.0);
            let ((xa, za), (xb, zb)) = (pos(a.0, a.1), pos(bb.0, bb.1));
            let (x, z) = (xa + (xb - xa) * s, za + (zb - za) * s);
            table[k] = b.vertex([x, height(x, z, 0.0), z], [0.0, 1.0, 0.0]);
            tv.push(0.0);
        }
        table[k]
    };
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for j in 0..nz - 1 {
        for i in 0..nx - 1 {
            let cs = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let v = cs.map(|(a, bj)| phi[bj * nx + a]);
            let inside = v.map(|x| x > 0.0);
            if !inside.iter().any(|&x| x) {
                continue;
            }
            // Edge k runs from corner k to corner k+1.
            let mut edge = |b: &mut geo::MeshBuilder, tv: &mut Vec<f32>, k: usize| -> u32 {
                match k {
                    0 => cross(b, tv, &mut hedge, j * nx + i, cs[0], cs[1]),
                    1 => cross(b, tv, &mut vedge, j * nx + i + 1, cs[1], cs[2]),
                    2 => cross(b, tv, &mut hedge, (j + 1) * nx + i, cs[3], cs[2]),
                    _ => cross(b, tv, &mut vedge, j * nx + i, cs[0], cs[3]),
                }
            };
            let saddle = inside[0] == inside[2] && inside[1] == inside[3] && inside[0] != inside[1];
            if saddle && v.iter().sum::<f32>() <= 0.0 {
                // Two separate corners of foam.
                for (k, (&on, &(ci, cj))) in inside.iter().zip(&cs).enumerate() {
                    if on {
                        let p = edge(&mut b, &mut tvals, (k + 3) % 4);
                        let q = node(&mut b, &mut tvals, &mut corner, ci, cj);
                        let r = edge(&mut b, &mut tvals, k);
                        tris.push([p, q, r]);
                    }
                }
                continue;
            }
            let mut poly: Vec<u32> = Vec::with_capacity(6);
            for (k, (&on, &(ci, cj))) in inside.iter().zip(&cs).enumerate() {
                if on {
                    poly.push(node(&mut b, &mut tvals, &mut corner, ci, cj));
                }
                if on != inside[(k + 1) % 4] {
                    poly.push(edge(&mut b, &mut tvals, k));
                }
            }
            if let Some((&first, rest)) = poly.split_first() {
                for w in rest.windows(2) {
                    tris.push([first, w[0], w[1]]);
                }
            }
        }
    }
    let mut mesh = b.finish();
    let mut shades = Vec::with_capacity(tris.len());
    for t in tris {
        let p = t.map(|k| mesh.vertices[k as usize]);
        let (e, g) = ([p[1][0] - p[0][0], p[1][2] - p[0][2]], [p[2][0] - p[0][0], p[2][2] - p[0][2]]);
        // Upward: the cross product's y, (e.z g.x - e.x g.z), positive.
        let up = e[1] * g[0] - e[0] * g[1];
        if up.abs() < 1e-10 {
            continue;
        }
        let t = if up > 0.0 { t } else { [t[0], t[2], t[1]] };
        mesh.indices.extend_from_slice(&t);
        let m = (tvals[t[0] as usize] + tvals[t[1] as usize] + tvals[t[2] as usize]) / 3.0;
        let (cx, cz) = ((p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][2] + p[1][2] + p[2][2]) / 3.0);
        shades.push(shade(m - 0.35 * age(cx, cz, f.seed)));
    }
    geo::smooth_normals(&mut mesh);
    (mesh, shades)
}

/// The triangles of `m` whose shade is `which`, as a mesh of their own.
fn pick(m: &geo::Mesh, shades: &[usize], which: usize) -> geo::Mesh {
    let mut map = vec![u32::MAX; m.vertices.len()];
    let mut out = geo::Mesh::default();
    for (t, &s) in m.indices.as_chunks::<3>().0.iter().zip(shades) {
        if s != which {
            continue;
        }
        for &k in t {
            let k = k as usize;
            if map[k] == u32::MAX {
                map[k] = out.vertices.len() as u32;
                out.vertices.push(m.vertices[k]);
            }
            out.indices.push(map[k]);
        }
    }
    out
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// The asset: the water sheet and the foam on it in three shades.
pub fn make(v: &Values, seed: u32) -> Output {
    let f = Field::new(v, seed);
    let density = v.density();
    let (foam, water) = (v.color("color"), v.color("water"));
    let sea = Sea::new(f.half, density, seed);
    let mut shaded = [geo::Mesh::default(), geo::Mesh::default(), geo::Mesh::default()];
    let bands = bands(f.half, density);
    for (k, band) in bands.iter().enumerate() {
        let (m, shades) = band_foam(&f, &sea, band, k + 1 == bands.len());
        for (s, dst) in shaded.iter_mut().enumerate() {
            geo::merge(dst, &pick(&m, &shades, s));
        }
    }
    let mut parts = vec![Part::new(sea.mesh(), water).material("glass")];
    let colours = [mix(water, foam, 0.34), mix(water, foam, 0.64), foam];
    for (m, c) in shaded.into_iter().zip(colours) {
        if !m.indices.is_empty() {
            parts.push(Part::new(m, c).material("stone"));
        }
    }
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values {
        Values::defaults(&PARAMS)
    }

    fn tris(o: &Output) -> usize {
        o.meshes().iter().map(|m| m.indices.len() / 3).sum()
    }

    /// Within the 100,000-triangle budget at High, lighter at Low, the same
    /// every run, the water and the three shades of foam all there.
    #[test]
    fn foam_builds_light_and_repeatable() {
        let high = make(&values().with_density(1.0), 3);
        let low = make(&values().with_density(evani_procedural::detail::Density::for_tier("low")), 3);
        let (h, l) = (tris(&high), tris(&low));
        let Output::Parts(parts) = &high else { panic!("parts") };
        let each: Vec<usize> = parts.iter().map(|p| p.mesh.indices.len() / 3).collect();
        println!("wave foam: {h} triangles at High, {l} at Low; per part {each:?}");
        assert_eq!(parts.len(), 4, "the water and three shades of foam");
        assert!(high.is_valid());
        assert!(h < 100_000, "{h} triangles at High");
        assert!(l < h, "{l} at Low, {h} at High");
        assert_eq!(h, tris(&make(&values().with_density(1.0), 3)));
    }

    /// Most foam at the front (the fresh patch), less in the lace, little in
    /// the streaks; none past the reach.
    #[test]
    fn foam_thins_with_distance() {
        let v = values();
        let f = Field::new(&v, 3);
        let share = |d0: f32, d1: f32| {
            let mut n = 0;
            let mut on = 0;
            for j in 0..60 {
                for i in 0..200 {
                    let d = d0 + (d1 - d0) * (j as f32 + 0.5) / 60.0;
                    let x = (i as f32 / 199.0 - 0.5) * 2.0 * (0.5 * (2.6 + 0.62 * d)).min(f.half - 1.0);
                    n += 1;
                    if f.at(x, f.half - d) > 0.0 {
                        on += 1;
                    }
                }
            }
            on as f32 / n as f32
        };
        let (fresh, lace, far, gone) = (share(1.0, 3.0), share(6.0, 14.0), share(25.0, 45.0), share(50.5, 58.0));
        println!("foam share: fresh {fresh}, lace {lace}, far {far}, past the reach {gone}");
        assert!(fresh > 0.45, "fresh {fresh}");
        assert!(lace < fresh * 0.6 && lace > 0.03, "lace {lace}");
        assert!(far < lace && far > 0.003, "far {far}");
        assert!(gone == 0.0, "past the reach {gone}");
    }
}
