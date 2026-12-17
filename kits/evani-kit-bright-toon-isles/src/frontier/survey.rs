//! A tile owns its half-open horizontal interval. Its lattice extends one
//! sample into its neighbours so both regions agree at their join.
use super::*;
use crate::{Definition, terrain_height};
use evani_world_engram::expanse::{Ground, Kind};
use std::collections::BTreeMap;

pub(super) const N: usize = 64;
const PITCH: usize = N + 3;
pub(super) const CELLS: usize = 2 * N;

pub(super) fn ease(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn hub(x: f64, z: f64) -> bool {
    let [west, east, north, south] = super::BOUNDS.map(f64::from);
    (west..east).contains(&x) && (north..south).contains(&z)
}

/// Distance from the island's retained ground. Outside the corners this
/// produces a circular bend instead of a mitred right angle.
pub(super) fn margin(x: f64, z: f64) -> f32 {
    let u = ((x - 4.).abs() - 48.).max(0.);
    let v = ((z - 8.).abs() - 44.).max(0.);
    (u * u + v * v).sqrt() as f32
}

/// Keep the east road straight through the ring, then join the native
/// curve with matching position and tangent. Changing the road distance
/// here also keeps the terrain paint and the verge planting in agreement.
fn east_road(land: Expanse, x: f64, z: f64, native: f32) -> f32 {
    let t = ease(65., 82., x as f32);
    let centre = land.road_center(x) as f32 * t;
    let d = (z as f32 - centre).abs() - 3.5;
    // Rejoin the survey's true perpendicular distance along both sides
    // of the junction as well as at the far end. The hills use this same
    // offset, so a hard lateral cutoff would leave a crease in the bank.
    let reach = ease(82., 78., x as f32) * ease(18., 10., z.abs() as f32);
    native + (d - native) * reach
}

/// Tie the island's lanes to the regional roads. Everywhere on the ring
/// is reachable from either direction. A route arriving near the island
/// meets the ring before the original bridge, gardens and track.
pub(super) fn field(w: &Definition, land: Expanse, x: f64, z: f64) -> Ground {
    let mut g = land.sample(x, z);
    let distance = margin(x, z);
    if distance <= 33. {
        collar(w, land, x, z, distance, &mut g);
    }
    if distance > 16.5 {
        g.height += terrain::ridges::relief(w, x, z, distance, g);
    }
    g
}

fn collar(w: &Definition, land: Expanse, x: f64, z: f64, distance: f32, g: &mut Ground) {
    let xx = x as f32;
    let zz = z as f32;
    let t = ease(0., 23., distance);
    let edge = terrain_height(w, xx.clamp(-44., 52.), zz.clamp(-36., 52.));
    g.height += (edge - g.height) * (1. - t);
    let belt = (distance - 13.).abs() - 3.5;
    let road = if (52. ..82.).contains(&x) && z.abs() < 18. {
        // The last east apron vertex is one Tiny voxel above the grass.
        // Smooth terrain meets it exactly, blocks round down at the seam.
        g.height += ease(57., 52., xx) * ease(5., 4., zz.abs()) / 32.;
        east_road(land, x, z, g.road)
    } else {
        g.road.max(12. - distance)
    };
    g.road = road.min(belt);
    g.path = g.path.max(13. - distance);
    g.pavement = g.pavement.max(13. - distance);
    let spur = if xx >= 52. {
        (zz - 25.).abs()
    } else if xx <= -44. {
        (zz - 12.).abs()
    } else if zz <= -36. {
        (xx - 7.).abs()
    } else {
        (xx - 21.5).abs()
    };
    if distance < 14. {
        g.path = g.path.min(spur - 1.11);
    }
}

/// A model's final footprint and its visual anchor travel together. The
/// voxel look uses quarter turns and snaps each centre to its Fine grid.
#[derive(Clone, Copy)]
pub(super) struct Plot {
    pub site: Site,
    pub model: usize,
    pub height: f32,
}

pub(super) struct Grid {
    pub key: Key,
    pub local: [f64; 2],
    pub nodes: Vec<Ground>,
    pub plots: Vec<Plot>,
    pub blocks: bool,
    pub ink: bool,
    pub style: String,
    pub growth: u32,
}
impl Grid {
    pub fn blank(w: &Definition, key: Key, blocks: bool) -> Self {
        let local = key.map(|i| i as f64 * TILE);
        Self {
            key,
            local,
            nodes: Vec::with_capacity(PITCH * PITCH),
            plots: Vec::new(),
            blocks,
            ink: w.style == "WK22",
            style: w.style.clone(),
            growth: w.stream("wayside-blooms"),
        }
    }
    pub fn extend(&mut self, w: &Definition, land: Expanse, rows: usize) -> bool {
        debug_assert_eq!(self.style, w.style, "tile resumed with a different look");
        let first = self.nodes.len() / PITCH;
        let end = first.saturating_add(rows).min(PITCH);
        for j in first..end {
            let z = self.local[1] + j as f64 - 1.;
            for i in 0..PITCH {
                let x = self.local[0] + i as f64 - 1.;
                self.nodes.push(field(w, land, x, z));
            }
        }
        end == PITCH
    }
    pub fn node(&self, i: usize, j: usize) -> Ground {
        self.nodes[(j + 1) * PITCH + i + 1]
    }
    pub fn normal(&self, i: usize, j: usize) -> P {
        let k = (j + 1) * PITCH + i + 1;
        let h = |k: usize| self.nodes[k].height;
        let [x, z] = [h(k - 1) - h(k + 1), h(k - PITCH) - h(k + PITCH)];
        let length = (x * x + 4. + z * z).sqrt();
        [x / length, 2. / length, z / length]
    }
    /// Return the three lattice samples and their barycentric weights.
    /// The diagonal exactly matches the one emitted by terrain::smooth.
    fn triangle(&self, x: f32, z: f32) -> ([Ground; 3], P) {
        let x = x + 1.;
        let z = z + 1.;
        let i = (x.floor() as usize).min(PITCH - 2);
        let j = (z.floor() as usize).min(PITCH - 2);
        let a = i + j * PITCH;
        let u = x - i as f32;
        let v = z - j as f32;
        let n = &self.nodes;
        if u + v <= 1. {
            ([n[a], n[a + 1], n[a + PITCH]], [1. - u - v, u, v])
        } else {
            (
                [n[a + PITCH + 1], n[a + PITCH], n[a + 1]],
                [u + v - 1., 1. - u, 1. - v],
            )
        }
    }
    pub fn cell(&self, i: i32, j: i32) -> (f32, Ground) {
        let x = (i as f32 + 0.5) * 0.5;
        let z = (j as f32 + 0.5) * 0.5;
        let ([a, b, c], [u, v, t]) = self.triangle(x, z);
        let y = ((a.height * u + b.height * v + c.height * t) * 4.).round() * 0.25;
        let g = Ground {
            height: y,
            road: a.road * u + b.road * v + c.road * t,
            path: a.path * u + b.path * v + c.path * t,
            pavement: a.pavement * u + b.pavement * v + c.pavement * t,
            field: a.field * u + b.field * v + c.field * t,
            moisture: a.moisture * u + b.moisture * v + c.moisture * t,
            woods: a.woods * u + b.woods * v + c.woods * t,
            village: a.village * u + b.village * v + c.village * t,
        };
        (y, g)
    }
    pub fn surface(&self, x: f64, z: f64) -> f32 {
        let x = (x - self.local[0]) as f32;
        let z = (z - self.local[1]) as f32;
        if self.blocks {
            return self
                .cell((x * 2.).floor() as i32, (z * 2.).floor() as i32)
                .0;
        }
        let ([a, b, c], [u, v, t]) = self.triangle(x, z);
        a.height * u + b.height * v + c.height * t
    }

    /// Signed distance to asphalt at the actual rendered triangle or
    /// block. A value of zero includes the edge of the carriageway.
    pub fn road_distance(&self, x: f64, z: f64) -> f32 {
        let x = (x - self.local[0]) as f32;
        let z = (z - self.local[1]) as f32;
        if self.blocks {
            return self
                .cell((x * 2.).floor() as i32, (z * 2.).floor() as i32)
                .1
                .road;
        }
        let ([a, b, c], [u, v, t]) = self.triangle(x, z);
        a.road * u + b.road * v + c.road * t
    }

    // Each tile paints its own part of a doorstep walk. Also survey lots
    // owned across the tile boundary to avoid a break at the join.
    fn paving(&mut self, site: &Site) {
        let Some([a, b]) = site.door() else {
            return;
        };
        let Some([x, z]) = site.street else {
            return;
        };
        let [ox, oz] = self.local;
        let (dx, dz) = (x - a, z - b);
        let d2 = dx * dx + dz * dz;
        if d2 < 1.0e-8 {
            return;
        }
        let lo = |u: f64| (u.floor() as i32 - 2).max(0);
        let hi = |u: f64| (u.ceil() as i32 + 2).min(N as i32);
        for j in lo(b.min(z) - oz)..=hi(b.max(z) - oz) {
            for i in lo(a.min(x) - ox)..=hi(a.max(x) - ox) {
                let (u, v) = (ox + i as f64 - a, oz + j as f64 - b);
                let t = ((u * dx + v * dz) / d2).clamp(0., 1.);
                let distance = (u - t * dx).hypot(v - t * dz) as f32;
                let node = &mut self.nodes[(j as usize + 1) * PITCH + i as usize + 1];
                node.pavement = node.pavement.min(distance - 0.972);
            }
        }
    }

    pub fn populate(&mut self, lots: &BTreeMap<Key, Vec<Site>>, models: &Models) {
        let [x, z] = self.key;
        for i in x - 1..=x + 1 {
            for j in z - 1..=z + 1 {
                for mut site in lots[&[i, j]].iter().copied() {
                    if site.kind != Kind::Tree && margin(site.x, site.z) >= 23. + site.radius {
                        models.fit(models.choose(&site), &mut site);
                        self.paving(&site);
                    }
                }
            }
        }
        for mut site in lots[&self.key].iter().copied() {
            let d = margin(site.x, site.z);
            let house = site.kind != Kind::Tree;
            // Keep entire foundations beyond the graded collar and clear
            // the highway junctions. Small trees may grow in the verges.
            if house && d < 23. + site.radius {
                continue;
            }
            if !house && d < 33. + site.radius {
                if d < 3. + site.radius {
                    continue;
                }
                // The seed's planting plan knows the original highway.
                // Check the final, locally diverted highway as well.
                if site.x >= 52. && self.road_distance(site.x, site.z) < site.radius + 1. {
                    continue;
                }
                let exit = if site.x >= 52. {
                    (site.z as f32 - 25.).abs() - 1.11
                } else if site.x <= -44. {
                    (site.z as f32 - 12.).abs() - 1.11
                } else if site.z <= -36. {
                    (site.x as f32 - 7.).abs() - 1.11
                } else {
                    (site.x as f32 - 21.5).abs() - 1.11
                };
                if (d - 13.).abs() < site.radius + 4.41 || (d < 17. && exit < site.radius + 0.68) {
                    continue;
                }
            }
            let model = models.choose(&site);
            let height = models.fit(model, &mut site);
            site.y = self.surface(site.x, site.z);
            self.plots.push(Plot {
                site,
                model,
                height,
            });
        }
    }
}

pub(super) fn key(x: f64, z: f64) -> Key {
    [(x / TILE).floor() as i64, (z / TILE).floor() as i64]
}

pub(super) fn blocked(pages: &BTreeMap<Key, Page>, x: f64, y: f32, z: f64, pad: f32) -> bool {
    let [i, j] = key(x, z);
    // A footprint can straddle a tile boundary even though its centre
    // belongs to exactly one tile. Test neighbouring owners as well.
    let a = key(x - 8., z - 8.);
    let d = key(x + 8., z + 8.);
    if !pages.contains_key(&[i, j]) {
        return true;
    }
    for k in a[0]..=d[0] {
        for l in a[1]..=d[1] {
            if let Some(page) = pages.get(&[k, l])
                && page.grid.plots.iter().any(|plot| {
                    let s = &plot.site;
                    (s.x - x).abs() < 9.
                        && (s.z - z).abs() < 9.
                        && y < s.y + plot.height
                        && y + 1.62 > s.y - 0.19
                        && (s.contains(x, z, pad)
                            || super::models::garden_hit(s, page.grid.blocks, x, z, pad))
                })
            {
                return true;
            }
        }
    }
    false
}
