//! Parcel ownership is by centre. Settlement plans are generated as wholes;
//! trees compete against the same one-cell halo from either side of a seam.
use super::*;
use network::District;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum Kind {
    Tree,
    House,
    Tower,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub x: f64,
    pub z: f64,
    /// Ground at the root or the level foundation. No below-grade offset.
    pub y: f32,
    /// Rotation in radians about +Y. A building's front is local +Z.
    pub yaw: f32,
    pub kind: Kind,
    /// Stable independent seed for the skin, species, roof, etc.
    pub variant: u32,
    /// Trees use height in metres. House and tower use a size multiplier.
    pub scale: f32,
    /// Full wall or trunk dimensions, in local X and Z respectively.
    pub width: f32,
    pub depth: f32,
    /// Conservative spacing disc, including eaves or planting clearance.
    /// Use [Site::contains] for precise solid collisions.
    pub radius: f32,
    /// Lane centre reached from a building's front door. No lane for trees.
    pub street: Option<[f64; 2]>,
}

impl Site {
    /// Position of the centre of the front facade.
    pub fn door(&self) -> Option<[f64; 2]> {
        self.street?;
        let (s, c) = f64::from(self.yaw).sin_cos();
        let half = 0.5 * f64::from(self.depth);
        Some([self.x + s * half, self.z + c * half])
    }

    /// Nearest physical point test against the oriented walls or round
    /// trunk, with optional radial clearance for the character.
    pub fn contains(&self, x: f64, z: f64, clearance: f32) -> bool {
        let dx = x - self.x;
        let dz = z - self.z;
        let pad = f64::from(clearance.max(0.));
        let half = f64::from(self.width) * 0.5;
        if self.kind == Kind::Tree {
            return norm(dx, dz) <= half + pad;
        }
        let (s, c) = f64::from(self.yaw).sin_cos();
        let a = ((c * dx - s * dz).abs() - half).max(0.);
        let b = ((s * dx + c * dz).abs() - 0.5 * f64::from(self.depth)).max(0.);
        norm(a, b) <= pad
    }

    fn excludes(&self, other: &Self) -> bool {
        let clearance = f64::from(self.radius + other.radius) + 0.24;
        let (dx, dz) = ((self.x - other.x).abs(), (self.z - other.z).abs());
        dx < clearance && dz < clearance && dx * dx + dz * dz < clearance * clearance
    }

    fn blocks_door(&self, other: &Self) -> bool {
        let Some([x, z]) = other.door() else {
            return false;
        };
        let Some([u, v]) = other.street else {
            return false;
        };
        let (a, b) = (u - x, v - z);
        let t = (((self.x - x) * a + (self.z - z) * b) / (a * a + b * b)).clamp(0., 1.);
        norm(self.x - (x + t * a), self.z - (z + t * b)) < f64::from(self.radius) + 1.05
    }
}

impl District {
    fn build(self, world: &Expanse, out: &mut Vec<Site>) {
        let [cx, cz] = self.centre;
        let lane = world.curve(Axis::Trail, self.column);
        let first = out.len();
        let mut landmark = self.size > 0.54;
        // First the plots facing the through lane, then the short lanes
        // across the market. Alternate which end takes the first frontage.
        let flip = if self.key & 1 == 0 { 1. } else { -1. };
        for street in 0..2 {
            for (end, sign) in [flip, -flip].into_iter().enumerate() {
                let frontage = if street == 0 {
                    self.radius - 5.
                } else {
                    self.arms[usize::from(sign > 0.)]
                };
                let district = cell(self.key, street, end as i64);
                let mut walk = 9.68 + 1.93 * random(district, 51);
                let mut pair = 0;
                while walk < frontage {
                    let course = walk * sign;
                    let (centre, normal) = if street == 0 {
                        let z = cz + course;
                        let p = lane.at(z);
                        let len = norm(1., p.slope);
                        ([p.value, z], [1. / len, -p.slope / len])
                    } else {
                        let [a, b] = self.axis;
                        ([cx + a * course, cz + b * course], [-b, a])
                    };
                    for (i, side) in [1., -1.].into_iter().enumerate() {
                        let key = cell(district, pair, i as i64);
                        let vacant = random(key, 1) < 0.14 + 0.28 * (1. - self.size);
                        if !landmark && vacant && out.len() >= first + 3 {
                            continue;
                        }
                        let scale = (0.79 + 0.402 * random(key, 2)) as f32;
                        let (kind, width, depth) = if landmark {
                            (Kind::Tower, 4. * scale, 4. * scale)
                        } else {
                            (Kind::House, 6.4 * scale, 5.8 * scale)
                        };
                        let radius = 0.5 * width.hypot(depth) + 0.35;
                        let setback = f64::from(radius) + 4.01 + random(key, 7) * 1.31;
                        let [a, b] = normal;
                        let x = centre[0] + a * setback * side;
                        let z = centre[1] + b * setback * side;
                        // The complete foundation, including eaves, belongs
                        // to the constant-height section of the terrace.
                        if norm(x - cx, z - cz) + f64::from(radius) > self.radius - 0.18 {
                            continue;
                        }
                        let ground = world.sample(x, z);
                        if ground.road.min(ground.path).min(ground.pavement) < radius + 0.33 {
                            continue;
                        }
                        let lot = Site {
                            x,
                            z,
                            y: ground.height,
                            yaw: (-a * side).atan2(-b * side) as f32,
                            variant: hash(key ^ 0x39be) as u32,
                            kind,
                            scale,
                            width,
                            depth,
                            radius,
                            street: Some(centre),
                        };
                        if out[first..].iter().any(|other| {
                            lot.excludes(other) || lot.blocks_door(other) || other.blocks_door(&lot)
                        }) {
                            continue;
                        }
                        out.push(lot);
                        landmark = false;
                    }
                    walk += 10.16 + random(district, 100 + pair as u64) * 2.29;
                    pair += 1;
                }
            }
        }
    }
}

const CELLS: i64 = 16;
const CELL: f64 = TILE / CELLS as f64;
const GRID: usize = CELLS as usize + 2;
const EMPTY: Option<(u64, Site)> = None;

impl Expanse {
    fn candidate(
        &self,
        ix: i64,
        iz: i64,
        i: i64,
        j: i64,
        buildings: &[Site],
    ) -> Option<(u64, Site)> {
        let tx = ix.wrapping_add(i.div_euclid(CELLS));
        let tz = iz.wrapping_add(j.div_euclid(CELLS));
        let a = i.rem_euclid(CELLS);
        let b = j.rem_euclid(CELLS);
        let key = cell(cell(self.key ^ 0x3f79, tx, tz), a, b);
        let x = tx as f64 * TILE + (a as f64 + 0.01 + 0.98 * random(key, 1)) * CELL;
        let z = tz as f64 * TILE + (b as f64 + 0.01 + 0.98 * random(key, 2)) * CELL;
        let ground = self.sample(x, z);
        let cover = f64::from(ground.woods);
        let orchard = 0.082 * f64::from(ground.village);
        let verge = if (3.0..20.).contains(&ground.road) || (2.1..9.).contains(&ground.path) {
            self.verge_trees * (0.46 + 0.54 * f64::from(ground.field))
        } else {
            0.
        };
        let density = 0.008 + 0.74 * cover * cover * cover + orchard + verge;
        if random(key, 3) >= density {
            return None;
        }
        let scale = (1.64 + random(key, 5) * 2.91 + 0.93 * cover) as f32;
        let radius = 0.21 + scale * 0.239;
        if ground.road.min(ground.path).min(ground.pavement) < radius + 0.51 {
            return None;
        }
        let trunk = 0.072 * scale;
        let tree = Site {
            x,
            z,
            y: ground.height,
            yaw: (std::f64::consts::TAU * random(key, 4)) as f32,
            variant: hash(key ^ 0xa873) as u32,
            kind: Kind::Tree,
            scale,
            width: trunk,
            depth: trunk,
            radius,
            street: None,
        };
        if buildings
            .iter()
            .any(|home| tree.excludes(home) || tree.blocks_door(home))
        {
            return None;
        }
        Some((hash(key ^ 0x13be), tree))
    }

    /// Return the deterministic placements owned by the requested tile,
    /// with the same result regardless of neighbours' request order.
    /// The halo participates in exclusion tests but is never returned.
    pub fn sites(&self, ix: i64, iz: i64) -> Vec<Site> {
        let (x, z) = (ix as f64 * TILE, iz as f64 * TILE);
        let mut buildings = Vec::new();
        // 45.26 m to a tile corner, one 4 m cell of halo per axis, and
        // 52 m of occupied terrace. Include the doorstep reserve as well.
        self.districts(x + 0.5 * TILE, z + 0.5 * TILE, 116., |d| {
            d.build(self, &mut buildings)
        });
        let owns = |p: &Site| x <= p.x && p.x < x + TILE && z <= p.z && p.z < z + TILE;
        let mut sites: Vec<_> = buildings.iter().copied().filter(owns).collect();
        let mut candidates = [EMPTY; GRID * GRID];
        for j in 0..GRID {
            for i in 0..GRID {
                candidates[j * GRID + i] =
                    self.candidate(ix, iz, i as i64 - 1, j as i64 - 1, &buildings);
            }
        }
        // Maximal conflict distance is below one cell. An adjacent pair
        // competes with the same keys on each tile. Resolve hash ties by
        // position, never by visitor order.
        for j in 1..GRID - 1 {
            'tree: for i in 1..GRID - 1 {
                let Some((score, tree)) = candidates[j * GRID + i] else {
                    continue;
                };
                for v in j - 1..=j + 1 {
                    for u in i - 1..=i + 1 {
                        if let Some((r, near)) = &candidates[v * GRID + u]
                            && (*r, near.x, near.z) < (score, tree.x, tree.z)
                            && tree.excludes(near)
                        {
                            continue 'tree;
                        }
                    }
                }
                if owns(&tree) {
                    sites.push(tree);
                }
            }
        }
        sites
    }
}
