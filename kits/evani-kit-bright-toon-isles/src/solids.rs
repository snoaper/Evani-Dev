//! Gameplay volumes are baked once from the same structural plan as the art.
//! Look-specific authored objects can register extra volumes at installation.
use super::world_floor;
use evani_world_engram::{Definition, seeded::IslesPlan, style::Contact};
use std::collections::BTreeMap;

type Point = [f32; 3];
type Cell = (i32, i32);
fn cell(x: f32, z: f32) -> Cell {
    ((x * 0.25).floor() as i32, (z * 0.25).floor() as i32)
}
fn cells(points: &[Point], margin: f32, mut f: impl FnMut(Cell)) {
    let [mut left, _, mut near] = points[0];
    let (mut right, mut far) = (left, near);
    for &[x, _, z] in points {
        left = left.min(x);
        right = right.max(x);
        near = near.min(z);
        far = far.max(z);
    }
    let (a, b) = cell(left - margin, near - margin);
    let (c, d) = cell(right + margin, far + margin);
    for i in a..=c {
        for j in b..=d {
            f((i, j));
        }
    }
}

#[derive(Default)]
pub struct ScenerySolids {
    boxes: Vec<([f32; 3], [f32; 3])>,
    trunks: Vec<([f32; 3], f32, f32)>,
    paving: Vec<([f32; 3], [f32; 2])>,
    road: BTreeMap<Cell, Vec<[Point; 3]>>,
    rails: BTreeMap<Cell, Vec<(Point, Point, f32)>>,
}

impl ScenerySolids {
    pub fn from_plan(w: &Definition, layout: &IslesPlan) -> Self {
        let mut solids = Self::default();
        for house in &w.buildings {
            let [x, z] = house.at;
            let [width, depth] = house.footprint();
            let height = 2.86 + 1.5 * f32::from(house.tiers() - 1);
            solids.add([x, height * 0.5, z], [width, height, depth]);
        }
        let span = w.crossing();
        for side in [-1., 1.] {
            // The rails and posts start at the first board, not the shore.
            // Short sections follow the changing height of the arch.
            let mut last = span.start;
            for [x, y, _] in span.deck().skip(1) {
                let top = y.max(span.height(last)) + span.post_height();
                solids.add(
                    [(last + x) * 0.5, top * 0.5, side * span.rail_offset()],
                    [x - last, top, 0.16],
                );
                last = x;
            }
        }
        for tree in &layout.trees {
            let [x, z] = tree.at;
            if let Some(y) = world_floor(w, x, z) {
                solids.round([x, y - 0.18, z], 0.18 * tree.size, 2.8 * tree.size);
            }
        }
        solids
    }

    pub fn install(&mut self, contacts: Vec<Contact>) {
        for contact in contacts {
            match contact {
                Contact::Block(p, size) => self.add(p, size),
                Contact::Trunk(p, r, h) => self.round(p, r, h),
                Contact::Rail(a, b, r) => self.rail(a, b, r),
            }
        }
    }
    pub fn rail(&mut self, a: Point, b: Point, r: f32) {
        cells(&[a, b], r + 0.20, |c| {
            self.rails.entry(c).or_default().push((a, b, r))
        });
    }
    /// Index the exact raised asphalt triangles, including the smoothed
    /// Bright Toon hairpins. Decoration and painted stripes are excluded.
    pub fn asphalt(&mut self, vertices: &[[f32; 6]], indices: &[u32]) {
        for &tri in indices.as_chunks::<3>().0 {
            let points = tri.map(|i| {
                let [x, y, z, ..] = vertices[i as usize];
                [x, y, z]
            });
            cells(&points, 0., |c| {
                self.road.entry(c).or_default().push(points)
            });
        }
    }
    pub fn add(&mut self, centre: [f32; 3], size: [f32; 3]) {
        self.boxes.push((centre, size.map(|v| v * 0.5)));
    }
    pub fn round(&mut self, base: [f32; 3], radius: f32, height: f32) {
        self.trunks.push((base, radius, height));
    }
    pub fn paving(&mut self, top: [f32; 3], size: [f32; 2]) {
        self.paving.push((top, size.map(|v| v * 0.5)));
    }
    pub(crate) fn asphalt_height(&self, x: f32, z: f32) -> Option<f32> {
        let mut top: Option<f32> = None;
        if let Some(triangles) = self.road.get(&cell(x, z)) {
            for &[a, b, c] in triangles {
                let area = |p: Point, q: Point| (p[0] - x) * (q[2] - z) - (p[2] - z) * (q[0] - x);
                let weights = [area(b, c), area(c, a), area(a, b)];
                let sum = weights.iter().sum::<f32>();
                if sum.abs() > 1e-7 && weights.iter().all(|w| w * sum >= 0.) {
                    let h = (weights[0] * a[1] + weights[1] * b[1] + weights[2] * c[1]) / sum;
                    top = Some(top.map_or(h, |old| old.max(h)));
                }
            }
        }
        top
    }
    pub(crate) fn paving_height(&self, x: f32, z: f32, y: f32) -> f32 {
        let y = self.asphalt_height(x, z).map_or(y, |h| h.max(y));
        self.paving
            .iter()
            .fold(y, |ground, ([cx, h, cz], [rx, rz])| {
                if (x - cx).abs() <= *rx && (z - cz).abs() <= *rz {
                    ground.max(*h)
                } else {
                    ground
                }
            })
    }
    pub fn blocks(&self, [x, y, z]: [f32; 3]) -> bool {
        if self.rails.get(&cell(x, z)).is_some_and(|segments| {
            segments.iter().any(|&([ax, ay, az], [bx, by, bz], r)| {
                let (dx, dz) = (bx - ax, bz - az);
                let t =
                    (((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz).max(1e-9)).clamp(0., 1.);
                let h = ay + (by - ay) * t;
                (x - ax - dx * t).powi(2) + (z - az - dz * t).powi(2) < (r + 0.20).powi(2)
                    && y + 0.064 < h + r
                    && y + 1.68 > h - r
            })
        }) {
            return true;
        }
        self.boxes.iter().any(|([cx, cy, cz], [rx, ry, rz])| {
            (x - cx).abs() < rx + 0.20
                && (z - cz).abs() < rz + 0.20
                && y + 1.68 > cy - ry
                && y + 0.064 < cy + ry
        }) || self.trunks.iter().any(|([cx, cy, cz], radius, height)| {
            (x - cx).powi(2) + (z - cz).powi(2) < (radius + 0.20).powi(2)
                && y + 1.68 > *cy
                && y + 0.064 < cy + height
        })
    }
}
