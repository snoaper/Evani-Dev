//! Continuous seeded terrain and parcel survey for a streamed world.
//!
//! All queries consume absolute horizontal coordinates in metres. Convert
//! to an origin-relative render space only after sampling. Every channel
//! derives from the seed and integer lattice coordinates, including the
//! negative half-plane. No generation history, camera or tile cache is used.
//!
//! Tiles own *centres*, not complete footprints. Query adjacent tiles as
//! well when checking collisions near a boundary.
mod network;
mod parcels;

use network::{Axis, Network};
pub use parcels::{Kind, Site};

/// Side length of a tile. The tile at (i,j) owns the half-open rectangle
/// [i*TILE,(i+1)*TILE) by [j*TILE,(j+1)*TILE).
pub const TILE: f64 = 64.;
pub const ROAD_WIDTH: f64 = 7.;
pub const TRAIL_WIDTH: f64 = 2.46;

/// World-space elevation, signed surface distances and continuous
/// environmental channels. Distances are in metres, negative inside.
/// Asphalt takes precedence over dirt, then paving, at a blended boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub height: f32,
    pub road: f32,
    pub path: f32,
    /// Village footway or apron. Positive values saturate beyond 24 m.
    pub pavement: f32,
    /// Fraction of settlement influence, from open country to village core.
    pub village: f32,
    /// Local canopy suitability after roads, uplands and clearings.
    pub woods: f32,
    /// Watershed humidity. Low values favour dry grass and pale stubble.
    pub moisture: f32,
    /// Warm pasture to cooler tilled soil. Continuous across all tiles.
    pub field: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Expanse {
    key: u64,
    datum: f64,
    amplitude: f64,
    humidity: f64,
    cover: f64,
    verge_trees: f64,
}

/// All integer coordinates take part in the mix, including the upper bits
/// of negative indices. Each use has a distinct channel.
#[inline]
fn hash(mut h: u64) -> u64 {
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}
#[inline]
fn cell(key: u64, i: i64, j: i64) -> u64 {
    hash(
        key ^ (i as u64)
            .wrapping_mul(0x9e37_79b9_7f4a_7c15)
            .rotate_left(27)
            ^ (j as u64).wrapping_mul(0xd6e8_feb8_6659_fd93),
    )
}
#[inline]
fn fraction(key: u64) -> f64 {
    (key >> 11) as f64 * (1. / 9007199254740992.)
}
#[inline]
fn random(key: u64, channel: u64) -> f64 {
    fraction(hash(key ^ channel.wrapping_mul(0x6eed_0e9d_a4d9_4a4f)))
}
#[inline]
fn smooth(t: f64) -> f64 {
    let s = t.clamp(0., 1.);
    s * s * (3. - 2. * s)
}
#[inline]
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
#[inline]
fn ramp(a: f64, b: f64, x: f64) -> f64 {
    smooth((x - a) / (b - a))
}
#[inline]
fn norm(x: f64, z: f64) -> f64 {
    (x * x + z * z).sqrt()
}

/// Value noise in a rotated basis, so land contours follow no tile grid.
#[inline]
fn noise(key: u64, x: f64, z: f64) -> f64 {
    let i = x.floor() as i64;
    let j = z.floor() as i64;
    let a = smooth(x - i as f64);
    let b = smooth(z - j as f64);
    let u = i.wrapping_add(1);
    let v = j.wrapping_add(1);
    let sample = |i, j| fraction(cell(key, i, j));
    let lower = mix(sample(i, j), sample(u, j), a);
    let upper = mix(sample(i, v), sample(u, v), a);
    2. * mix(lower, upper, b) - 1.
}

impl Expanse {
    /// Seed controls the curve network, relief, climate, parcels and growth.
    pub fn new(seed: u32) -> Self {
        let key = hash(u64::from(seed) ^ 0xa15b_7c0e_d954_8f77);
        let mut world = Self {
            key,
            datum: 0.,
            verge_trees: 0.,
            amplitude: 0.76 + 0.65 * random(key, 3),
            humidity: 0.27 * (random(key, 4) - 0.5),
            cover: 0.26 * (random(key, 5) - 0.5),
        };
        world.datum = world.basin(0., 0.);
        world
    }

    /// Z of the main highway. Its 64 m starting straight is level at Y=0.
    pub fn road_center(&self, x: f64) -> f64 {
        self.east_west(0, x)
    }

    /// Additional probability of a tree in suitable verge cells. Does
    /// not alter roads, building addresses or door exclusion zones.
    pub fn with_verge_trees(mut self, probability: f64) -> Self {
        self.verge_trees = probability.clamp(0., 1.);
        self
    }

    /// Z of an east/west carriageway at X. Rows run from south to north
    /// in order of increasing Z. The primary road is row zero.
    pub fn east_west(&self, row: i64, x: f64) -> f64 {
        self.curve(Axis::East, row).at(x).value
    }

    /// X of a north/south carriageway at Z. Column 0 is east of the origin,
    /// column -1 west of it. Every such road crosses every east/west road.
    pub fn north_south(&self, column: i64, z: f64) -> f64 {
        self.curve(Axis::North, column).at(z).value
    }

    /// World XZ centre of a generated village court. District (0,0) always
    /// exists. Other junctions may have no settlement.
    pub fn village_centre(&self, column: i64, row: i64) -> Option<[f64; 2]> {
        self.district(column, row).map(|d| d.centre)
    }

    /// X of an unpaved village lane. Each runs across the primary network.
    pub fn trail_center(&self, column: i64, z: f64) -> f64 {
        self.curve(Axis::Trail, column).at(z).value
    }

    /// World XZ coordinates of one asphalt junction. The two directions
    /// have bounded gradients, so alternating projections converge rapidly.
    pub fn junction(&self, column: i64, row: i64) -> [f64; 2] {
        let east = self.curve(Axis::East, row);
        let north = self.curve(Axis::North, column);
        let mut x = north.at(row as f64 * network::ROW).value;
        for _ in 0..15 {
            x = north.at(east.at(x).value).value;
        }
        [x, east.at(x).value]
    }

    #[inline]
    fn basin(&self, x: f64, z: f64) -> f64 {
        let a = noise(
            self.key ^ 0x6301,
            (x * 0.83 + z * 0.56) / 635. + 0.327,
            (z * 0.83 - x * 0.56) / 654. + 0.691,
        );
        let b = noise(
            self.key ^ 0x00a5,
            (x * 0.44 - z * 0.9) / 326. + 0.151,
            (x * 0.9 + z * 0.44) / 369. + 0.677,
        );
        12.5 * a + 3.45 * b
    }

    /// Continuous road grade, anchored to a level starting shelf. A smooth
    /// taper at its ends avoids introducing an abrupt change in pitch.
    fn grade(&self, x: f64, z: f64) -> f64 {
        let d = norm(
            (x.abs() - 32.).max(0.),
            (z.abs() - ROAD_WIDTH * 0.5).max(0.),
        );
        (self.basin(x, z) - self.datum) * ramp(0., 92., d)
    }

    /// One pure sample. The road and footway distances also drive woodland
    /// clearances and building placement, so there is no second route model.
    pub fn sample(&self, x: f64, z: f64) -> Ground {
        let net = Network::at(self, x, z);
        let u = x * 0.739 + z * 0.674;
        let v = z * 0.739 - x * 0.674;
        let broad = noise(self.key ^ 0x6719, u / 231. + 0.476, v / 182. + 0.307);
        let wet = noise(
            self.key ^ 0xc59f,
            (u + 0.19 * v) / 149.,
            (v - 0.19 * u) / 117.,
        );
        let ridge = noise(
            self.key ^ 0xb1f9,
            (x + 0.52 * z) / 79. + 0.34,
            (z - 0.52 * x) / 58.,
        );
        let hollow = noise(
            self.key ^ 0x64ca,
            (v + 0.19 * u) / 28.,
            (u - 0.19 * v) / 37.,
        );
        let micro = noise(
            self.key ^ 0x20ee,
            (x - 0.17 * z) / 8.7,
            (z + 0.17 * x) / 9.3,
        );
        let turf = noise(
            self.key ^ 0x2240,
            (u + v * 0.32) / 2.37,
            (v - 0.32 * u) / 2.81,
        );
        let shoulders = ramp(0.43, 57., net.road);
        let lanes = ramp(0.25, 8., net.path);
        let relief = (15.4 * broad + 5.73 * ridge + 2.68 * wet) * shoulders
            + 1.38 * hollow * ramp(0.3, 18., net.road)
            + lanes * (0.39 * micro + 0.084 * turf) * ramp(0.26, 6., net.road);
        let grade = self.grade(net.grade_x, net.grade_z);
        // Cut the farm track gently through high ground. Leave some broad
        // undulation under foot while keeping the route climbable.
        let track_cut = mix(0.23, 1., ramp(0.45, 39., net.path));
        let hill = grade + self.amplitude * relief * track_cut;
        let height = if net.village > 0. {
            mix(hill, self.grade(net.centre[0], net.centre[1]), net.village)
        } else {
            hill
        };
        let moisture =
            (0.51 + self.humidity + 0.35 * wet - 0.20 * broad + 0.16 * hollow).clamp(0., 1.);
        let field =
            (0.49 + 0.28 * ridge + 0.22 * hollow + 0.17 * micro + 0.086 * turf).clamp(0., 1.);
        let stands = noise(
            self.key ^ 0x455b,
            (v - 0.12 * u) / 62.,
            (u + v * 0.132) / 48.,
        );
        let edge = net.road.min(net.path).min(net.pavement);
        let woods =
            (0.30 + self.cover + 0.36 * moisture + 0.47 * stands + 0.22 * hollow + 0.154 * micro)
                .clamp(0., 1.)
                * ramp(0.28, 5.6, edge)
                * (1. - 0.91 * net.village);
        Ground {
            height: height as f32,
            road: net.road as f32,
            path: net.path as f32,
            pavement: net.pavement as f32,
            village: net.village as f32,
            woods: woods as f32,
            moisture: moisture as f32,
            field: field as f32,
        }
    }
}

#[cfg(test)]
mod tests;
