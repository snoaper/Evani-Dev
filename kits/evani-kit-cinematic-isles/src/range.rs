//! Country surrounding the four districts. Coordinates in the lattice are
//! independent of the current view and the order in which the player walks.
//! The origin follows a travelling player so the local solver and WebGPU
//! keep using small single precision numbers during very long drives.
use super::{Contact, Contacts, Layout, P, Player, Surface, ease};
use evani_world_engram::expanse::{Expanse, Ground, Kind, Site, TILE};
pub type Tile = [i64; 2];
pub const GATE: f64 = 192.;
pub const START: [f64; 4] = [-192., -256., 192., 192.];
pub const TILE_SIZE: i64 = TILE as i64;

pub fn district_distance(x: f64, z: f64) -> f32 {
    (x - START[0])
        .min(START[2] - x)
        .min(z - START[1])
        .min(START[3] - z) as f32
}
pub fn tile_of(x: f64, z: f64) -> Tile {
    [(x / TILE).floor() as i64, (z / TILE).floor() as i64]
}
pub fn home(t: Tile) -> bool {
    district_distance((t[0] as f64 + 0.5) * TILE, (t[1] as f64 + 0.5) * TILE) > 0.
}

/// Seeded global coordinates. Each sampler is pure and can be evaluated
/// separately for mesh normals, vegetation roots and a tyre contact.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub land: Expanse,
    pub formation: evani_world_engram::relief::Formation,
    pub seed: u32,
}
impl Region {
    pub fn new(seed: u32) -> Self {
        Self {
            land: Expanse::new(seed),
            formation: evani_world_engram::relief::Formation::new(seed),
            seed,
        }
    }
    pub fn sample(self, x: f64, z: f64) -> Ground {
        let mut g = self.land.sample(x - GATE, z);
        g.height += 5. + self.formation.highland(x, z, g.path.min(g.road), g.village);
        g.woods = (g.woods + 0.38 * (self.formation.woodland(x, z) - 0.5)).clamp(0., 1.);
        // A wide, level mouth where the road exits the eastern valley.
        if (159. ..=224.).contains(&x) && z.abs() < 6. {
            g.height = 5. + (g.height - 5.) * ease((z.abs() as f32 - 3.5) / 2.5);
        }
        g
    }
    pub fn height(self, x: f64, z: f64) -> f32 {
        // Exactly reproduce the diagonal in the one-metre terrain lattice.
        let (u, v) = (x.floor(), z.floor());
        let a = (x - u) as f32;
        let b = (z - v) as f32;
        let h = |i: f64, j: f64| self.sample(u + i, v + j).height;
        let lo = h(0., 0.);
        let hi = h(1., 1.);
        if b <= a {
            lo * (1. - a) + h(1., 0.) * (a - b) + hi * b
        } else {
            lo * (1. - b) + h(0., 1.) * (b - a) + hi * a
        }
    }
    pub fn street(self, x: f64) -> f64 {
        self.land.road_center(x - GATE)
    }
    pub fn sites(self, t: Tile) -> Vec<Site> {
        let mut sites = self.land.sites(t[0] - 3, t[1]);
        sites.retain_mut(|p| {
            p.x += GATE;
            if let Some(q) = &mut p.street {
                q[0] += GATE;
            }
            if district_distance(p.x, p.z) > -(p.radius + 1.6) {
                return false;
            }
            p.y = self.height(p.x, p.z);
            true
        });
        sites
    }
}
/// Fixed-size working set for contacts. No allocation on an ordinary tick.
pub struct Range {
    pub region: Region,
    pub offset: Tile,
    current: Option<Tile>,
    pub obstacles: Contacts,
}
impl Range {
    pub fn new(seed: u32) -> Self {
        Self {
            region: Region::new(seed),
            offset: [0; 2],
            current: None,
            obstacles: Contacts::default(),
        }
    }
    pub fn absolute(&self, x: f32, z: f32) -> [f64; 2] {
        [
            self.offset[0] as f64 + f64::from(x),
            self.offset[1] as f64 + f64::from(z),
        ]
    }
    pub fn local(&self, x: f64, z: f64) -> [f32; 2] {
        [
            (x - self.offset[0] as f64) as f32,
            (z - self.offset[1] as f64) as f32,
        ]
    }
    pub fn populate(&mut self, centre: Tile) {
        if self.current == Some(centre) {
            return;
        }
        self.obstacles = Contacts::default();
        for i in centre[0] - 1..=centre[0] + 1 {
            for j in centre[1] - 1..=centre[1] + 1 {
                if home([i, j]) {
                    continue;
                }
                for site in self.region.sites([i, j]) {
                    let [x, z] = self.local(site.x, site.z);
                    if site.kind == Kind::Tree {
                        self.obstacles.post(x, z, site.width * 0.5);
                    } else {
                        self.obstacles.building(
                            x,
                            z,
                            site.yaw,
                            [site.width * 0.5, site.depth * 0.5],
                        );
                    }
                }
            }
        }
        self.current = Some(centre);
    }
    pub fn surface(&self, x: f64, z: f64) -> Contact {
        let g = self.region.sample(x, z);
        let surface = if g.road <= 0. {
            Surface::Asphalt
        } else if g.pavement <= 0. {
            Surface::Stone
        } else if g.path <= 0. || g.road < 0.7 {
            Surface::Gravel
        } else {
            Surface::Grass
        };
        Contact {
            y: self.region.height(x, z),
            surface,
        }
    }
}

fn move_origin(p: &mut Player, range: &mut Range, offset: Tile) {
    if offset == range.offset {
        return;
    }
    let delta = [
        (range.offset[0] - offset[0]) as f32,
        (range.offset[1] - offset[1]) as f32,
    ];
    let shift = |at: &mut P| {
        at[0] += delta[0];
        at[2] += delta[1];
    };
    shift(&mut p.pos);
    shift(&mut p.checkpoint);
    shift(&mut p.car.pos);
    p.drive.translate(delta);
    p.origin = offset;
    range.offset = offset;
    range.current = None;
}

impl Layout {
    /// Register a terrain source and a finite contact window only when the
    /// consuming game has installed an exterior renderer too.
    pub fn enable_expanse(&mut self) {
        self.range = Some(Range::new(self.world.seed));
    }
    pub fn travel_window(&mut self, p: &mut Player, home_key: bool) {
        let Some(range) = &mut self.range else {
            return;
        };
        let [x, _, z] = p.location();
        let mut offset = range.offset;
        for (i, u) in [x, z].into_iter().enumerate() {
            if u.abs() > 768. {
                offset[i] += 1024 * (u / 1024.).round() as i64;
            }
        }
        if home_key {
            offset = [0; 2];
        }
        move_origin(p, range, offset);
        let [x, _, z] = p.location();
        let [x, z] = range.absolute(x, z);
        range.populate(tile_of(x, z));
    }
}
