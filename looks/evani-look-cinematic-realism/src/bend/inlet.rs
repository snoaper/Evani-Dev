//! The rock inlet between Cambria's upland mesh and the circuit shelf.
//! Work in world east / north metres until the last transform into BEND.
use super::{valley::Relief, *};
use evani_world_engram::uplands::Country;

const WEST: f32 = 36.;
const EAST: f32 = 55.67;
const SOUTH: f32 = 17.15;
const NORTH: f32 = 90.;
const SHELF: f32 = 4.942;
const WATER: f32 = 0.04;
const GROUND: u32 = 0x85805c;

/// Reject submerged ground after resolving the highest solid hit in world
/// coordinates. The reservoir has up to 37 mm of displacement about its datum.
pub fn submerged_inlet(x: f32, y: f32, z: f32) -> bool {
    (WEST..=EAST).contains(&x) && (SOUTH..=93.).contains(&-z) && y < WATER + 0.075
}

fn local(x: f32, y: f32, d: f32) -> P {
    [x - 60., y - 5., 14. - d]
}

/// Keep every original survey knot on the west and north boundaries.
/// Extra vertices interpolate along the same edge instead of resampling a
/// different height function. The first 41 cm on the south join lower the
/// connector's lip by 58 mm as in its own first pair of ground vertices.
fn knots(a: f32, b: f32, source: &[f32], extra: f32) -> Vec<f32> {
    let mut coarse = vec![a, b];
    coarse.extend(
        source
            .iter()
            .copied()
            .filter(|&v| v > a + 0.002 && v < b - 0.002),
    );
    if extra > a && extra < b {
        coarse.push(extra);
    }
    coarse.sort_by(f32::total_cmp);
    coarse.dedup_by(|a, b| (*a - *b).abs() < 0.0001);
    let mut result = vec![a];
    for pair in coarse.windows(2) {
        let size = pair[1] - pair[0];
        let count = (size / 0.115).ceil() as usize;
        for i in 1..count {
            result.push(pair[0] + size * i as f32 / count as f32);
        }
        result.push(pair[1]);
    }
    result
}

struct Inlet {
    xs: Vec<f32>,
    depth: Vec<f32>,
    previous: Vec<f32>,
    points: Vec<P>,
    normals: Vec<P>,
}

impl Inlet {
    fn new(country: &Country) -> Self {
        let xs = knots(WEST, EAST, &country.x, WEST + (EAST - WEST) / 48.);
        let depth = knots(SOUTH, NORTH, &country.depth, 38.);
        let n = xs.len() * depth.len();
        Self {
            xs,
            depth,
            previous: vec![f32::NEG_INFINITY; n],
            points: Vec::with_capacity(n),
            normals: Vec::with_capacity(n),
        }
    }

    /// The swept verge is already the upper bank in parts of this inlet.
    /// Scan its emitted faces once. This works for different track seeds,
    /// for the free-driving exits and for a standalone inlet with no road.
    fn survey(&mut self, mesh: &Mesh) {
        let w = self.xs.len();
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|k| {
                let p = mesh.vertices[k as usize];
                [p[0] + 60., p[1] + 5., 14. - p[2]]
            });
            let low_x = a[0].min(b[0]).min(c[0]);
            let high_x = a[0].max(b[0]).max(c[0]);
            let low_d = a[2].min(b[2]).min(c[2]);
            let high_d = a[2].max(b[2]).max(c[2]);
            if high_x < WEST || low_x > EAST || high_d < SOUTH || low_d > NORTH {
                continue;
            }
            let dx = sub(b, a);
            let dd = sub(c, a);
            let det = dx[0] * dd[2] - dx[2] * dd[0];
            if det <= 1e-8 {
                continue;
            }
            let i0 = self.xs.partition_point(|&x| x < low_x - 0.00001);
            let i1 = self.xs.partition_point(|&x| x <= high_x + 0.00001);
            let j0 = self.depth.partition_point(|&d| d < low_d - 0.00001);
            let j1 = self.depth.partition_point(|&d| d <= high_d + 0.00001);
            for j in j0..j1 {
                let v = self.depth[j] - a[2];
                for i in i0..i1 {
                    let u = self.xs[i] - a[0];
                    let s = (u * dd[2] - v * dd[0]) / det;
                    let t = (dx[0] * v - dx[2] * u) / det;
                    if s >= -0.00001 && t >= -0.00001 && s + t <= 1.00001 {
                        let top = &mut self.previous[j * w + i];
                        *top = top.max(a[1] + s * dx[1] + t * dd[1]);
                    }
                }
            }
        }
    }

    fn survey_bank(&mut self, b: &mut Batch) {
        // Only the road's soil and exposed stone carry the swept bank.
        // Grass blades, debris and the high rock cut cannot hide terrain.
        for color in [
            0x51412e, 0x645439, 0x766348, 0x8a7554, 0x4c5531, 0x5c6235, 0x716f41, 0x827749,
            0x908151, LOAM,
        ] {
            self.survey(b.mesh(Mat::Meadow, color));
        }
        for color in [0x514f48, 0x666054, 0x766d5c, 0x89816f] {
            self.survey(b.mesh(Mat::Rock, color));
        }
    }

    // The circuit bank is cut from a different station spacing. Carry
    // both height bounds outward from its last surveyed row before
    // smoothing. A long jagged end to a face cannot create a vertical
    // seam in the new section, nor can relaxation move a shared vertex.
    fn tie_banks(&mut self) {
        let w = self.xs.len();
        let h = self.depth.len();
        let mut free = Vec::new();
        let mut low = vec![f32::NEG_INFINITY; self.points.len()];
        let mut high = vec![f32::INFINITY; self.points.len()];
        for j in 0..h {
            for i in 0..w {
                let k = i + j * w;
                if i == 0 || j == 0 || i + 1 == w || j + 1 == h || self.previous[k].is_finite() {
                    low[k] = self.points[k][1];
                    high[k] = low[k];
                } else {
                    free.push(k);
                }
            }
        }
        let relax = |k: usize, n: usize, low: &mut [f32], high: &mut [f32]| {
            let a = self.points[k];
            let b = self.points[n];
            // The final return meets the high road shelf at the same
            // station as the submerged northern channel. Keep that
            // short, deliberately steep buttress intact.
            let ledge = ease((a[0] + 6.61) / 0.42) * ease((-a[2] - 70.) / 4.7);
            let limit = (3.12 + 3.56 * ledge) * ((a[0] - b[0]).abs() + (a[2] - b[2]).abs());
            low[k] = low[k].max(low[n] - limit);
            high[k] = high[k].min(high[n] + limit);
        };
        for _ in 0..2 {
            for &k in &free {
                relax(k, k - 1, &mut low, &mut high);
                relax(k, k - w, &mut low, &mut high);
            }
            for &k in free.iter().rev() {
                relax(k, k + 1, &mut low, &mut high);
                relax(k, k + w, &mut low, &mut high);
            }
        }
        for &k in &free {
            self.points[k][1] = self.points[k][1].max(low[k]).min(high[k]);
        }
        for _ in 0..3 {
            for &k in &free {
                let p = self.points[k];
                let average = |a: P, b: P, axis: usize| {
                    let t = (p[axis] - a[axis]) / (b[axis] - a[axis]);
                    a[1] + (b[1] - a[1]) * t
                };
                let x = average(self.points[k - 1], self.points[k + 1], 0);
                let d = average(self.points[k - w], self.points[k + w], 2);
                self.points[k][1] = p[1] + (0.5 * (x + d) - p[1]) * 0.47;
            }
        }
    }

    fn terrain(&mut self, country: &Country, noise: Relief) {
        let w = self.xs.len();
        let h = self.depth.len();
        let north: Vec<_> = self
            .xs
            .iter()
            .map(|&x| country.height(x, NORTH) + 16.)
            .collect();
        for (j, &d) in self.depth.iter().enumerate() {
            let west = country.height(WEST, d) + 16.;
            let fault = noise.noise(0.083 * d, 0.417);
            let width = 5.28 + 1.62 * fault + 0.76 * noise.noise(d * 0.24, 2.1);
            let east_span = 4.26 + 1.38 * noise.noise(d * 0.147, 3.54);
            for (i, &x) in self.xs.iter().enumerate() {
                let left = x - WEST;
                let right = EAST - x;
                let front = d - SOUTH;
                let crown = SHELF + (west - SHELF) * (1. - (left * 48. / (EAST - WEST)).min(1.));
                let eddy = noise.noise(x * 0.27, d * 0.26);
                let broken = noise.noise(x * 0.89, d * 0.69);
                let grain = noise.noise(2.84 * x, 2.71 * d);
                let bed = -1.72 + 0.32 * eddy + 0.08 * broken;
                let channel = |run: f32, span: f32, lip: f32| {
                    let u = ((run - 0.48 - 0.33 * eddy) / (span - 0.36)).clamp(0., 1.);
                    let shift = 0.086 * broken + 0.029 * grain;
                    let t = (u + u * (1. - u) * shift).clamp(0., 1.);
                    // A shelf, a cut face and a flatter wave-cut foot.
                    let drop = 0.16 * ease(t / 0.41)
                        + 0.68 * ease((t - 0.208) / 0.49)
                        + 0.16 * ease((t - 0.51) / 0.49);
                    lip + (bed - lip) * drop
                };
                let head = 5.6 + 1.75 * noise.noise(x * 0.23, 1.39);
                let front_h = channel(front, head, crown);
                let left_h = channel(left, width, west);
                let right_h = channel(right, east_span, SHELF);
                let mut y = front_h.max(left_h).max(right_h);
                let erosion = 0.26 * eddy + 0.13 * broken + 0.041 * grain;
                let join = left.min(right).min(front);
                y += erosion * ease(join / 1.35);
                // Jointed rock shelves break above the wave-cut beach.
                // Broad ledges run across the slope, cut by narrow rifts.
                let band = 0.67 * y + 0.17 * d - 0.09 * x + 0.23 * eddy;
                let cut = band - band.floor();
                let joint = noise.noise(0.64 * x - 0.19 * y, 0.42 * d + 0.18 * y).abs();
                let fissure = (1. - joint * 6.2).max(0.);
                let toe = (1. - (cut - 0.21).abs() * 5.4).max(0.);
                let rock = ease((y - 0.13) / 0.82) * ease((4.68 - y) / 1.14) * ease(join / 1.49);
                y += rock * (0.082 - 0.136 * fissure - 0.127 * toe + 0.033 * grain);
                let throat = ease((d - 83.2) / 6.8) * ease(right / 1.88);
                let west_roll = (d - 83.2).clamp(0., 6.8);
                let shore_taper = ease(left / (1.32 * (1. - ease(west_roll / 6.8)) + 0.01));
                let far = north[i] + (west - north[0]) * (1. - shore_taper);
                y += (far - y) * throat;
                if j == 0 {
                    y = crown;
                }
                if i == 0 {
                    y = west;
                }
                if i + 1 == w {
                    y = SHELF;
                }
                let old = self.previous[j * w + i];
                if old.is_finite() {
                    let blend = ease(join / 0.29);
                    y += blend * ((old - 0.042) - y);
                }
                self.points.push(local(x, y, d));
            }
        }
        self.tie_banks();
        for j in 0..h {
            for i in 0..w {
                let ix = i + j * w;
                let east = sub(
                    self.points[ix + usize::from(i + 1 < w)],
                    self.points[ix - usize::from(i > 0)],
                );
                let north = sub(
                    self.points[ix + usize::from(j + 1 < h) * w],
                    self.points[ix - usize::from(j > 0) * w],
                );
                self.normals.push(unit(cross(east, north)));
            }
        }
    }

    // Leave one buried course of triangles at each change of ownership.
    // Outside it the existing, anchored verge is the sole exposed mesh.
    fn covered(&self, i: usize, j: usize) -> bool {
        let w = self.xs.len();
        if i == 0 || j == 0 || i + 2 >= w || j + 2 >= self.depth.len() {
            return false;
        }
        (j - 1..=j + 2)
            .all(|row| (i - 1..=i + 2).all(|col| self.previous[row * w + col].is_finite()))
    }

    fn emit(&self, b: &mut Batch) {
        let w = self.xs.len();
        let h = self.depth.len();
        let m = b.mesh(Mat::Meadow, GROUND);
        let mut ids = vec![u32::MAX; self.points.len()];
        for j in 0..h - 1 {
            for i in 0..w - 1 {
                if self.covered(i, j) {
                    continue;
                }
                let k = i + j * w;
                let [a, b, c, d] = [k, k + 1, k + w + 1, k + w].map(|idx| {
                    if ids[idx] == u32::MAX {
                        let [x, y, z] = self.points[idx];
                        let [u, v, w] = self.normals[idx];
                        ids[idx] = m.vertices.len() as u32;
                        m.vertices.push([x, y, z, u, v, w]);
                    }
                    ids[idx]
                });
                for tri in [[a, b, c], [a, c, d]] {
                    let [p, q, s] = tri.map(|ix| {
                        let v = m.vertices[ix as usize];
                        [v[0], v[1], v[2]]
                    });
                    let face = unit(cross(sub(q, p), sub(s, p)));
                    for ix in tri {
                        let [x, y, z, u, v, w] = m.vertices[ix as usize];
                        let normal = [u, v, w];
                        let cos = dot(normal, face);
                        if cos > 0.04 {
                            m.indices.push(ix);
                        } else {
                            let n = unit(add(normal, mul(face, 0.21 - cos)));
                            m.indices.push(m.vertices.len() as u32);
                            m.vertices.push([x, y, z, n[0], n[1], n[2]]);
                        }
                    }
                }
            }
        }
    }
}
// The high connector shelf ends three metres beyond the survey's last
// row. Continue its eastern toe down to the actual basin, then turn the
// exposed end into the far hillside so there is no visible underside.
fn return_bank(b: &mut Batch, country: &Country, patch: &Inlet) {
    let x0 = EAST - 1.88;
    let row = |i: usize, d: f32| {
        let x = patch.xs[i];
        let h = country.height(x, d) + 16.;
        let seam = patch.points[(patch.depth.len() - 1) * patch.xs.len() + i][1] + 5.;
        let y = seam + (h - country.height(x, NORTH) - 16.) * ease((EAST - x) / 1.88);
        local(x, y, d)
    };
    let start = patch.xs.partition_point(|&x| x < x0).saturating_sub(1);
    let mut previous: Vec<_> = (start..patch.xs.len()).map(|i| row(i, NORTH)).collect();
    for j in 1..=24 {
        let d = NORTH + 3. * j as f32 / 24.;
        let current: Vec<_> = (start..patch.xs.len()).map(|i| row(i, d)).collect();
        for k in 0..current.len() - 1 {
            b.quad(
                Mat::Rock,
                0x787468,
                previous[k],
                previous[k + 1],
                current[k + 1],
                current[k],
            );
        }
        previous = current;
    }
    let mut lip = previous;
    for i in 1..=36 {
        let x = EAST + 0.19 * i as f32;
        lip.push(local(x, SHELF, 93.));
    }
    for k in 0..lip.len() - 1 {
        let a = lip[k];
        let c = lip[k + 1];
        let low = |p: P| [p[0], -8.6, p[2] - 0.38];
        b.quad(Mat::Rock, 0x787468, a, c, low(c), low(a));
    }
}

/// A mat of sedge grows along the waterline. The blade roots are sunk
/// through the same local triangle as the seed heads, including on slopes.
fn sedge(b: &mut Batch, r: &mut Rng, ground: P, n: P, h: f32) {
    let reed = r.pick(&[0x66703b, 0x606230, 0x85804c, 0x797438]);
    for i in 0..14 {
        let bearing = direction(2.4 * i as f32 + r.range(-0.49, 0.49));
        let root = add(sub(ground, mul(n, 0.019)), mul(bearing, r.range(0., 0.055)));
        let arm = mul(bearing, h * r.range(0.13, 0.55));
        let middle = rise(add(root, mul(arm, 0.36)), h * r.range(0.43, 0.61));
        let tip = rise(add(root, arm), h * r.range(0.65, 1.19));
        let side = mul(cross(bearing, UP), r.range(0.006, 0.011));
        b.quad(
            Mat::Leaf,
            reed,
            sub(root, side),
            add(root, side),
            add(middle, side),
            sub(middle, side),
        );
        b.tri(Mat::Leaf, reed, sub(middle, side), add(middle, side), tip);
        if i == 0 && r.unit() < 0.45 {
            trees::limb(
                b,
                Mat::Leaf,
                0x8e733c,
                &[(lerp(middle, tip, 0.75), 0.012), (tip, 0.006)],
                5,
            );
        }
    }
}

fn fern(b: &mut Batch, r: &mut Rng, root: P, h: f32) {
    for j in 0..7 {
        let path = direction(j as f32 * 2.4 + r.range(-0.26, 0.26));
        let side = cross(path, UP);
        let width = h * r.range(0.51, 0.98);
        let lift = h * r.range(0.44, 0.96);
        let blade = |t: f32| {
            rise(
                add(root, mul(path, width * t)),
                lift * (1.9 * t - 1.39 * t * t) - 0.02,
            )
        };
        let green = r.pick(&[0x505c2a, 0x6a6d32, 0x7d803b]);
        let mut last = blade(0.);
        for k in 1..=10 {
            let t = k as f32 * 0.1;
            let p = blade(t);
            let rib = mul(side, h * 0.008);
            b.quad(
                Mat::Leaf,
                green,
                sub(last, rib),
                add(last, rib),
                add(p, rib),
                sub(p, rib),
            );
            for sign in [-1., 1.] {
                let v = unit(rise(
                    add(mul(side, sign), mul(path, 0.38 + t * 0.29)),
                    0.34 - t * 0.43,
                ));
                let size = width * (0.059 + 0.031 * (t * 3.1).sin() - 0.041 * t);
                trees::leaf(b, add(p, mul(v, size * 0.9)), v, UP, size, green);
            }
            last = p;
        }
    }
}

fn dress(b: &mut Batch, patch: &Inlet, seed: u32) {
    let mut r = Rng(seed.rotate_left(9));
    let forms = Relief(seed.rotate_left(13));
    let mut stands = Rng(seed.rotate_left(17));
    let mut roots: Vec<P> = vec![];
    let w = patch.xs.len();
    let mut stones: Vec<P> = vec![];
    for (j, &d) in patch.depth.iter().enumerate().skip(2) {
        for (i, &x) in patch.xs.iter().enumerate().skip(2) {
            let k = j * w + i;
            let p = patch.points[k];
            let y = p[1] + 5.;
            if y < -0.07 || x > EAST - 0.31 || d > NORTH - 0.27 || patch.previous[k].is_finite() {
                continue;
            }
            let n = patch.normals[k];
            let wet = forms.noise(x * 0.81, d * 0.94);
            let group = forms.noise(x * 0.23, d * 0.32);
            let growth = (0.45 + 0.36 * wet + 0.17 * group).clamp(0.12, 0.93);
            if y < 0.44 && r.unit() < 0.114 * growth {
                let h = r.range(0.23, 0.66);
                sedge(b, &mut r, p, n, h);
            } else if y > 0.38 && n[1] > 0.49 && r.unit() < growth * 0.126 {
                let h = r.range(0.095, 0.31);
                trees::tuft(b, &mut r, p, n, h);
            }
            if y > 0.29 && r.unit() < 0.049 && n[1] < 0.81 {
                let size = r.range(0.036, 0.15);
                geology::scree(b, &mut r, p, size);
            }
            if x > WEST + 0.66
                && x < EAST - 1.26
                && d > SOUTH + 0.67
                && n[1] < 0.72
                && r.unit() < 0.013
                && stones.iter().all(|&q| dot(sub(q, p), sub(q, p)) > 0.57)
            {
                let size = r.range(0.24, 0.72);
                let heading = unit([n[0], 0., n[2]]);
                let at = sub(p, mul(n, size * 0.19));
                geology::fracture(b, &mut r, at, heading, [size * 0.69, size, size * 1.25]);
                stones.push(p);
            }
            if y > 1.3 && n[1] > 0.48 && r.unit() < 0.011 * growth && x < EAST - 1.6 {
                let h = r.range(0.34, 0.71);
                fern(b, &mut r, p, h);
            }
            if y > 1.9 && x < EAST - 2.6 && n[1] > 0.64 && group > -0.03 && r.unit() < 0.009 {
                let h = r.range(0.3, 1.06);
                trees::brush(b, &mut r, p, h);
            }
            // The western bluff carries clustered trees. Leave intermittent
            // gaps and the eastern towpath clear for access to the water.
            if y > 3.32
                && x > WEST + 0.62
                && x < 51.
                && n[1] > 0.80
                && d > 18.48
                && stands.unit() < 0.007
                && roots.iter().all(|&q| dot(sub(q, p), sub(q, p)) > 21.)
            {
                let kind = if group > 0.32 {
                    trees::Species::Pine
                } else if group < -0.4 {
                    trees::Species::Larch
                } else {
                    trees::Species::Orchard
                };
                let h = stands.range(2.52, 5.53);
                trees::plant(b, &mut stands, p, h, kind);
                roots.push(p);
            }
        }
    }
}

/// Emit into BEND's batch after the road. The existing reservoir remains
/// the sole water surface. The bathymetry is also available for contacts.
pub fn inlet(b: &mut Batch, country: &Country, seed: u32) {
    let mut patch = Inlet::new(country);
    patch.survey_bank(b);
    patch.terrain(country, Relief(seed.rotate_left(7)));
    patch.emit(b);
    return_bank(b, country, &patch);
    dress(b, &patch, seed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_is_covered_and_keeps_the_four_survey_edges() {
        let country = Country::new(514263, &|_, _| -11.);
        let mut b = Batch::new();
        // An existing piece of the outside bank, with a known front edge.
        let (x0, x1, d0, d1) = (44., 53., 18., 22.);
        let old = |x, d| local(x, 4.76 - 0.8 * (d - d0), d);
        b.quad(
            Mat::Meadow,
            0x716f41,
            old(x0, d0),
            old(x1, d0),
            old(x1, d1),
            old(x0, d1),
        );
        let mut patch = Inlet::new(&country);
        patch.survey_bank(&mut b);
        patch.terrain(&country, Relief(country.seed));
        let w = patch.xs.len();
        let h = patch.depth.len();
        let mut covered = 0;
        let mut wet = 0;
        for (j, &d) in patch.depth.iter().enumerate() {
            let west = patch.points[j * w][1] + 5.;
            let east = patch.points[(j + 1) * w - 1][1] + 5.;
            assert!((west - country.height(WEST, d) - 16.).abs() < 1e-4);
            assert!((east - SHELF).abs() < 1e-4);
            for (i, &x) in patch.xs.iter().enumerate() {
                let k = i + j * w;
                let top = patch.points[k][1] + 5.;
                if j == 0 {
                    let level =
                        SHELF + (5. - SHELF) * (1. - ((x - WEST) * 48. / (EAST - WEST)).min(1.));
                    assert!((top - level).abs() < 1e-4);
                }
                if j + 1 == h && x < EAST - 1.88 {
                    assert!((top - country.height(x, NORTH) - 16.).abs() < 1e-4);
                }
                if top < WATER {
                    wet += 1;
                    assert!(submerged_inlet(x, top, -d));
                }
                if j + 1 < h && i + 1 < w && patch.covered(i, j) {
                    assert!(
                        x >= x0 && patch.xs[i + 1] <= x1 && d >= d0 && patch.depth[j + 1] <= d1
                    );
                    covered += 1;
                }
            }
        }
        assert!(covered > 0 && wet > 0);
        patch.emit(&mut b);
        let mesh = b.mesh(Mat::Meadow, GROUND);
        assert_eq!(mesh.indices.len() / 6 + covered, (w - 1) * (h - 1));
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, c, d] = tri.map(|k| {
                let v = mesh.vertices[k as usize];
                assert!(v.iter().all(|v| v.is_finite()));
                [v[0], v[1], v[2]]
            });
            assert!(cross(sub(c, a), sub(d, a))[1] > 0.);
        }
    }

    #[test]
    fn water_clearance_is_limited_to_the_surveyed_inlet() {
        assert!(submerged_inlet(44., WATER + 0.037, -36.));
        assert!(!submerged_inlet(44., WATER + 0.12, -36.));
        assert!(!submerged_inlet(20., WATER, -36.));
        assert!(!submerged_inlet(50., WATER, -10.));
    }
}
