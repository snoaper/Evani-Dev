//! Clip in world space before applying the height change. Intersections
//! always use the low endpoint first, making a shared edge independent of
//! triangle order. Only polygons meeting the rim use the subdivided fan.
use super::*;

const NEW: u32 = u32::MAX;
const EDGE: u8 = 16;
const BELT: u8 = 32;

#[derive(Clone, Copy, Default)]
struct Corner {
    p: P,
    n: P,
    source: u32,
}

impl Corner {
    fn original(mesh: &Mesh, pose: Pose, id: u32) -> Self {
        let [x, y, z, a, b, c] = mesh.vertices[id as usize];
        Self {
            p: pose.point([x, y, z]),
            n: pose.normal([a, b, c]),
            source: id,
        }
    }
    fn intersect(self, other: Self, axis: usize, level: f32) -> Self {
        let (a, b) = if self.p[axis] < other.p[axis] {
            (self, other)
        } else {
            (other, self)
        };
        if a.p[axis] == level {
            return a;
        }
        if b.p[axis] == level {
            return b;
        }
        let f = (f64::from(level) - f64::from(a.p[axis]))
            / (f64::from(b.p[axis]) - f64::from(a.p[axis]));
        let evaluate = |a: f32, b: f32| (f64::from(a) + (f64::from(b) - f64::from(a)) * f) as f32;
        let mut p = std::array::from_fn(|i| evaluate(a.p[i], b.p[i]));
        p[axis] = level;
        Self {
            p,
            n: unit(std::array::from_fn(|i| evaluate(a.n[i], b.n[i]))),
            source: NEW,
        }
    }
}

/// A triangle intersected by an axis-aligned rectangle has at most seven
/// corners. The extra space handles coincident cuts without heap traffic.
#[derive(Clone, Copy)]
struct Polygon {
    vertices: [Corner; 10],
    len: usize,
}
impl Polygon {
    fn empty() -> Self {
        Self {
            vertices: [Corner::default(); 10],
            len: 0,
        }
    }
    fn push(&mut self, v: Corner) {
        if self.len == 0 || self.vertices[self.len - 1].p != v.p {
            self.vertices[self.len] = v;
            self.len += 1;
        }
    }
    fn points(&self) -> &[Corner] {
        &self.vertices[..self.len]
    }
    fn clip(&self, axis: usize, level: f32, positive: bool) -> Self {
        let mut out = Self::empty();
        if self.len < 3 {
            return out;
        }
        let mut a = self.vertices[self.len - 1];
        for &b in self.points() {
            let from = if positive {
                a.p[axis] >= level
            } else {
                a.p[axis] <= level
            };
            let to = if positive {
                b.p[axis] >= level
            } else {
                b.p[axis] <= level
            };
            if from != to {
                out.push(a.intersect(b, axis, level));
            }
            if to {
                out.push(b);
            }
            a = b;
        }
        if out.len > 1 && out.vertices[0].p == out.vertices[out.len - 1].p {
            out.len -= 1;
        }
        out
    }
    fn centre(&self) -> Corner {
        let mut p = [0.; 3];
        let mut n = [0.; 3];
        for v in self.points() {
            p = add(p, v.p);
            n = add(n, v.n);
        }
        Corner {
            p: mul(p, 1. / self.len as f32),
            n: unit(n),
            source: NEW,
        }
    }
}

struct Builder<'a> {
    result: Mesh,
    map: Vec<u32>,
    field: Field<'a>,
    role: Role,
    bases: &'a [Footing],
    valid: bool,
}

impl Builder<'_> {
    fn write(&mut self, c: Corner) -> u32 {
        if c.source != NEW && self.map[c.source as usize] != NEW {
            return self.map[c.source as usize];
        }
        let [x, y, z] = c.p;
        let x = x.clamp(WEST, EAST);
        let z = z.clamp(NORTH, SOUTH);
        let mut n = c.n;
        let height = match self.role {
            Role::Ground if weight(x, z) > 0. || road(x, z) > 0. => {
                let h = grade(x, z, y, self.field);
                // Differentiate the blended surface, including the gradient
                // of the blend itself. Unaltered interior normals are exact.
                if n[1] > 0.0001 {
                    let step = 0.25;
                    let a = grade(x + step, z, y - step * n[0] / n[1], self.field);
                    let b = grade(x, z + step, y - step * n[2] / n[1], self.field);
                    n = unit([h - a, step, h - b]);
                }
                h
            }
            Role::Water if weight(x, z) > 0. => {
                // A river ends under its bank. It never climbs the new
                // terrain toward the outer mountains or spills onto a tile.
                y.min(grade(x, z, y, self.field) - 2.4 * weight(x, z))
            }
            Role::Prop
                if weight(x, z) > 0.
                    || self
                        .bases
                        .iter()
                        .any(|f| (f.centre[0] - x).abs() < f.radius) =>
            {
                let mut closest = f32::MAX;
                let mut shift = 0.;
                for f in self.bases {
                    let delta = (f.centre[0] - x).hypot(f.centre[2] - z);
                    if delta <= f.radius && delta < closest {
                        shift = f.shift;
                        closest = delta;
                    }
                }
                y + shift
            }
            _ => y,
        };
        let idx = self.result.vertices.len() as u32;
        self.valid &= height.is_finite() && n.iter().all(|q| q.is_finite());
        self.result.vertices.push([x, height, z, n[0], n[1], n[2]]);
        if c.source != NEW {
            self.map[c.source as usize] = idx;
        }
        idx
    }
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        let point = |i: u32| {
            let v = self.result.vertices[i as usize];
            [v[0], v[1], v[2]]
        };
        let n = cross(sub(point(b), point(a)), sub(point(c), point(a)));
        if dot(n, n) > 1.0e-20 {
            self.result.indices.extend([a, b, c]);
        }
    }

    /// The one intentional vertical offset is the soil just beneath the
    /// asphalt. Join its last few centimetres to the adjacent roadbed.
    fn lip(&mut self, a: u32, b: u32) {
        let p = self.result.vertices[a as usize];
        let q = self.result.vertices[b as usize];
        if p[0] != EAST || q[0] != EAST || (p[2].abs() > 11. && q[2].abs() > 11.) {
            return;
        }
        let top = |v: [f32; 6]| boundary(EAST, v[2], self.field, false);
        let (u, v) = (top(p), top(q));
        if (p[1] - u).abs() < 1.0e-6 && (q[1] - v).abs() < 1.0e-6 {
            return;
        }
        let start = self.result.vertices.len() as u32;
        for (height, z) in [(p[1], p[2]), (q[1], q[2]), (u, p[2]), (v, q[2])] {
            self.result.vertices.push([EAST, height, z, -1., 0., 0.]);
        }
        self.tri(start, start + 2, start + 1);
        self.tri(start + 1, start + 2, start + 3);
    }

    /// Split long polygon edges at every integer seam knot, preserving the
    /// winding. A fan from an interior point also works at rectangle corners,
    /// where choosing any boundary point as the fan root could skip knots.
    fn boundary_fan(&mut self, poly: &Polygon) {
        let hub = self.write(poly.centre());
        let mut a = poly.vertices[poly.len - 1];
        let mut last = self.write(a);
        let first = last;
        for (j, &b) in poly.points().iter().enumerate() {
            let east_west = a.p[0] == b.p[0] && (a.p[0] == WEST || a.p[0] == EAST);
            let north_south = a.p[2] == b.p[2] && (a.p[2] == NORTH || a.p[2] == SOUTH);
            if east_west || north_south {
                let axis = if east_west { 2 } else { 0 };
                let forward = b.p[axis] > a.p[axis];
                let mut grid = if forward {
                    a.p[axis].floor() + 1.
                } else {
                    a.p[axis].ceil() - 1.
                };
                while if forward {
                    grid < b.p[axis]
                } else {
                    grid > b.p[axis]
                } {
                    let id = self.write(a.intersect(b, axis, grid));
                    self.tri(hub, last, id);
                    if east_west {
                        self.lip(last, id);
                    }
                    last = id;
                    grid += if forward { 1. } else { -1. };
                }
            }
            let next = if j + 1 == poly.len {
                first
            } else {
                self.write(b)
            };
            self.tri(hub, last, next);
            if east_west {
                self.lip(last, next);
            }
            last = next;
            a = b;
        }
    }

    fn polygon(&mut self, poly: &Polygon) {
        if poly.len < 3 {
            return;
        }
        let mut box3 = Bounds::new();
        for v in poly.points() {
            box3.include(v.p);
        }
        if self.role == Role::Ground && box3.touches() {
            // Cut exactly at the unchanged core. Long, low resolution
            // triangles in the ridge cannot pull interior vertices with them.
            for (axis, value) in [
                (0, WEST + WIDTH),
                (0, EAST - WIDTH),
                (2, NORTH + WIDTH),
                (2, SOUTH - WIDTH),
            ] {
                if box3.low[axis] < value && box3.high[axis] > value {
                    self.polygon(&poly.clip(axis, value, false));
                    self.polygon(&poly.clip(axis, value, true));
                    return;
                }
            }
            if box3.lane() {
                for (axis, value) in [(0, 155.), (0, 159.), (2, -11.), (2, -6.), (2, 6.), (2, 11.)]
                {
                    if box3.low[axis] < value && box3.high[axis] > value {
                        self.polygon(&poly.clip(axis, value, false));
                        self.polygon(&poly.clip(axis, value, true));
                        return;
                    }
                }
            }
            if box3.extent() > 4. {
                let axis = if box3.high[0] - box3.low[0] > box3.high[2] - box3.low[2] {
                    0
                } else {
                    2
                };
                let cut = ((box3.high[axis] + box3.low[axis]) * 0.5).round();
                self.polygon(&poly.clip(axis, cut, false));
                self.polygon(&poly.clip(axis, cut, true));
                return;
            }
        }
        let at_rim = poly.points().iter().any(|v| edge(v.p[0], v.p[2]) == 0.);
        if at_rim && self.role == Role::Ground {
            self.boundary_fan(poly);
        } else {
            let first = self.write(poly.vertices[0]);
            let mut last = self.write(poly.vertices[1]);
            for &v in &poly.points()[2..] {
                let next = self.write(v);
                self.tri(first, last, next);
                last = next;
            }
        }
    }
}

pub(super) fn surface(
    source: &Mesh,
    pose: Pose,
    role: Role,
    field: Field<'_>,
    bases: &[Footing],
) -> Result<Mesh, String> {
    // Submerge the last part of the stream before the outer boundary.
    let inset = if role == Role::Water { 5. } else { 0. };
    let planes = [
        (0, WEST + inset, true),
        (0, EAST - inset, false),
        (2, NORTH + inset, true),
        (2, SOUTH - inset, false),
    ];
    let mut flags = Vec::with_capacity(source.vertices.len());
    let mut keep = 0;
    for &[x, y, z, ..] in &source.vertices {
        let [x, _, z] = pose.point([x, y, z]);
        let mut mask = u8::from(x < WEST + inset)
            | (u8::from(x > EAST - inset) << 1)
            | (u8::from(z < NORTH + inset) << 2)
            | (u8::from(z > SOUTH - inset) << 3);
        if mask == 0 {
            keep += 1;
            if edge(x, z) <= inset {
                mask |= EDGE;
            }
            if weight(x, z) > 0. || road(x, z) > 0. {
                mask |= BELT;
            }
        }
        flags.push(mask);
    }
    let indices = source.indices.len().saturating_mul(keep) / source.vertices.len().max(1);
    // The clipping intersections and their fans need a little additional
    // storage. Avoid doubling an otherwise nearly full terrain buffer.
    let spare = (keep / 22 + 512).min(65_536);
    let mut b = Builder {
        result: Mesh {
            vertices: Vec::with_capacity(keep + spare),
            indices: Vec::with_capacity(indices + spare * 4),
        },
        map: vec![NEW; source.vertices.len()],
        field,
        role,
        bases,
        valid: true,
    };
    if !source.indices.len().is_multiple_of(3)
        || source.indices.iter().any(|&i| i as usize >= flags.len())
    {
        return Err("invalid static surface triangle".into());
    }
    for &tri in source.indices.as_chunks::<3>().0 {
        let [a, c, d] = tri.map(|k| flags[k as usize]);
        if a & c & d & 15 != 0 {
            continue;
        }
        let mask = a | c | d;
        let slow = mask & 31 != 0 || role == Role::Ground && mask & BELT != 0;
        if !slow {
            let ids = tri.map(|k| {
                let id = b.map[k as usize];
                if id == NEW {
                    b.write(Corner::original(source, pose, k))
                } else {
                    id
                }
            });
            b.result.indices.extend(ids);
            continue;
        }
        let mut poly = Polygon::empty();
        for k in tri {
            poly.push(Corner::original(source, pose, k));
        }
        for (i, &(axis, value, positive)) in planes.iter().enumerate() {
            if mask & (1 << i) != 0 {
                poly = poly.clip(axis, value, positive);
                if poly.len < 3 {
                    break;
                }
            }
        }
        b.polygon(&poly);
    }
    if !b.valid {
        return Err("non-finite height on the terrain boundary".into());
    }
    Ok(b.result)
}
