//! Seeded river basins. The same indexed triangles, lots and pathways
//! drive appearance and walking. Units are metres relative to the plateau.
//! Survey coordinates are X east, D north. The world's Z axis is -D.
use std::f32::consts::PI;
pub type Ground<'a> = &'a dyn Fn(f32, f32) -> f32;
pub const WATER: f32 = -15.96;
pub const BRIDGE: f32 = 151.;
pub fn smooth(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    smooth((x - a) / (b - a))
}
pub fn hill(x: f32, d: f32) -> f32 {
    (-x * x - d * d).exp()
}

/// Smooth, repeatable value noise. Each band has its own origin and wavelength.
pub fn noise(x: f32, d: f32) -> f32 {
    fn sample(x: i32, d: i32) -> f32 {
        let v = (x as u32).wrapping_mul(0x9e3779b9) ^ (d as u32).wrapping_mul(0xa511e9b3);
        let v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
        let v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
        ((v ^ (v >> 16)) >> 8) as f32 * (2. / 16777216.) - 1.
    }
    let i = x.floor() as i32;
    let j = d.floor() as i32;
    let u = smooth(x - i as f32);
    let v = smooth(d - j as f32);
    mix(
        mix(sample(i, j), sample(i + 1, j), u),
        mix(sample(i, j + 1), sample(i + 1, j + 1), u),
        v,
    )
}

pub fn knot(knots: &[(f32, f32)], x: f32) -> f32 {
    let right = knots.partition_point(|&(t, _)| t <= x);
    if right == 0 {
        return knots[0].1;
    }
    if right >= knots.len() {
        return knots[right - 1].1;
    }
    let (a, b) = (knots[right - 1], knots[right]);
    let (p, q) = (
        knots[right.saturating_sub(2)],
        knots[(right + 1).min(knots.len() - 1)],
    );
    let t = (x - a.0) / (b.0 - a.0);
    let tangent_a = (b.1 - p.1) / (b.0 - p.0);
    let tangent_b = (q.1 - a.1) / (q.0 - a.0);
    mix(a.1, b.1, smooth(t)) + (b.0 - a.0) * t * (1. - t) * mix(tangent_a, -tangent_b, t)
}

pub fn trail(d: f32) -> (f32, f32) {
    let x = knot(
        &[
            (-16., -3.5),
            (-2., 0.35),
            (1.2, -0.25),
            (3.1, -0.09),
            (4.1, 0.12),
            (5.5, -0.24),
            (6.1, -0.14),
            (7.7, 0.53),
            (9.5, 0.18),
            (13., -0.8),
            (19., 1.4),
            (26., -3.5),
            (35., -5.),
            (50., -7.5),
            (68., -14.),
            (83., -11.),
            (105., -20.),
            (134., -9.),
            (152., -1.),
        ],
        d,
    );
    let half = (0.735 - ease(3.2, 6.9, d) * 0.345 + ease(18., 42., d) * 0.52)
        * (1. + 0.096 * (d * 2.52).sin());
    (x, half)
}
pub fn river(d: f32) -> (f32, f32) {
    let cx = knot(
        &[
            (54., 33.),
            (67., 30.),
            (77., 28.),
            (93., 22.),
            (106., 19.),
            (120., 13.4),
            (133., 8.5),
            (144., 7.65),
            (153., 8.2),
            (166., 18.4),
            (184., 25.8),
            (195., 22.4),
            (212., 10.6),
            (222., 8.5),
            (239., 16.9),
            (259., 25.8),
            (292., 21.),
            (306., 17.),
        ],
        d,
    );
    let half = knot(
        &[
            (53., 0.4),
            (67., 3.1),
            (89., 3.95),
            (106., 3.2),
            (123., 4.7),
            (138., 3.25),
            (152., 3.7),
            (176., 5.2),
            (199., 5.1),
            (224., 4.5),
            (255., 4.6),
            (287., 2.3),
        ],
        d,
    );
    (cx, half)
}
pub fn river_bank(x: f32, d: f32) -> f32 {
    let (cx, half) = river(d);
    (x - cx).abs() - half + (noise(x * 0.48, d * 0.47) * 0.36 + noise(x * 1.72, d * 2.7) * 0.15)
}

pub fn ground(height: Ground<'_>, x: f32, d: f32) -> f32 {
    if d <= 12. {
        let detail = ease(13., 6., x.abs()) * ease(0.1, 2., d);
        return height(x, -d)
            + detail * (0.017 * noise(17. * x, 14. * d) + 0.008 * noise(6. * x, 7. * d));
    }
    let abs = x.abs();
    let near = knot(
        &[
            (10., -1.),
            (12., -1.6),
            (15., -2.85),
            (21., -5.8),
            (28., -7.75),
            (35., -8.15),
            (43., -10.95),
            (59., -12.5),
            (71., -14.55),
            (99., -14.8),
        ],
        d,
    );
    let ripples = noise(x * 0.26, d * 0.26) * 0.27
        + noise(x * 0.67 + 1., d * 0.59) * 0.16
        + noise(x * 1.5, d * 1.7) * 0.085;
    let west = 3.35 * hill((x + 17.) / 11., (d - 31.) / 23.)
        + 2.65 * hill((x + 26.) / 21., (d - 60.) / 12.);
    let east =
        1.65 * hill((x - 10.) / 6., (d - 20.) / 7.) + 3.05 * hill((x - 23.) / 8., (d - 42.) / 13.);
    let relief = noise(x * 0.064 + 2., d * 0.059) * 1.3 + noise(x * 0.098, d * 0.16) * 0.41;
    let fore = near + west + east + relief + ripples;
    let (cx, _) = river(d);
    let bank = river_bank(x, d);
    let flank = ease(2., 67., (x - cx).abs());
    let fields = -14.85
        + flank * 8.6
        + 3.25 * hill((x + 11.) / 36., (d - 88.) / 19.)
        + 4.25 * hill((x + 51.) / 36., (d - 137.) / 24.)
        + 7.7 * hill((x + 111.) / 63., (d - 166.) / 32.)
        + 8.5 * hill((x + 68.) / 54., (d - 230.) / 30.)
        + 5.85 * hill((x - 47.) / 25., (d - 125.) / 18.)
        + 4.25 * hill((x - 56.) / 21., (d - 208.) / 32.)
        + 7.85 * hill((x - 133.) / 54., (d - 180.) / 63.)
        + ease(1., 24., bank)
            * (3.1 * noise(x * 0.032, d * 0.029) + 1.27 * noise(x * 0.088, d * 0.084))
        + relief * 0.39
        + ripples * 1.25;
    let town = 3.75 - 0.018 * (x - 87.).powi(2) - 0.021 * (d - 167.).powi(2)
        + 0.55 * noise(x * 0.21, d * 0.17)
        + ripples;
    let town_flank = -14. + 13.6 * hill((x - 82.) / 38., (d - 162.) / 38.) + 1.5 * relief;
    let plain = fields.max(town).max(town_flank);
    let mut y = mix(fore, plain, ease(51., 89., d));
    if (55.0..307.0).contains(&d) {
        let alluvium = WATER + 0.34 + 0.071 * bank.max(0.) + 0.25 * noise(x * 0.22, d * 0.34);
        let edge = mix(WATER - 1.2, alluvium, ease(-1., 0.58, bank));
        let floodplain = mix(edge, y.max(alluvium), ease(0.8, 9.5, bank));
        y = mix(y, floodplain, ease(55., 65., d) * ease(307., 275., d));
        // The narrow necks of these oxbows are recent silt deposits. Keep
        // their low banks continuous, even where individual hillside folds cross.
        let silt = ease(123., 155., d) * ease(280., 251., d) * ease(-9., 1., x) * ease(38., 30., x);
        let bench = WATER + 0.14 + 0.048 * bank.max(0.) + 0.095 * noise(x * 0.37, d * 0.23);
        y = mix(y, y.min(bench), silt);
        if (d - BRIDGE).abs() < 4. {
            // Raised approaches and the abutments only, leaving the channel open.
            let abut = ease(4., 1., (d - BRIDGE).abs())
                * ease(3.75, 4.95, (x - 8.).abs())
                * ease(14., 6., (x - 8.).abs());
            y = mix(y, WATER + 1.54, abut);
        }
    }
    // Successive folds, with a low saddle behind the headwaters.
    let v = d + 16. * (x * 0.018).sin() + noise(0.046 * x, 17.4) * 7.;
    let folds = -9.
        + 13.8 * hill(0., (v - 274.) / 30.)
        + 19.5 * hill(0., (v - 351.) / 37.)
        + 24.7 * hill(0., (v - 434.) / 40.)
        + 6.4 * noise(0.013 * x, d * 0.015)
        + 2.85 * noise(0.038 * x, d * 0.054)
        + 1.4 * noise(0.092 * x, d * 0.105)
        + 0.64 * noise(0.21 * x, d * 0.23)
        + 0.019 * abs;
    y = mix(
        y,
        folds,
        ease(211., 272., d) * ease(0., 31., bank).max(ease(267., 305., d)),
    );
    // Keep the drivable eastern seam and the western coast connected.
    if d < 90. {
        let margin = ease(26., 36., x) * ease(90., 82., d);
        y = mix(y, -11., margin);
    }
    // The hills beyond the eastern lake rise from below the waterline.
    // Lower the foot of the slope so no open edge faces the lakeside road.
    if d >= 90. && x > 36. {
        let bank = ease(36., 43., x) * ease(111., 90., d);
        y = mix(y, -22.4 + relief, bank);
    }
    // The eastern lake occupies the lowland past the old stone ridge.
    // The town itself and its approach stay on the original high ground.
    if d >= 90. && x > 36. {
        let cove = ease(36., 43., x) * ease(64., 55., x) * ease(163., 122., d);
        y = mix(y, WATER - 1.6 + 0.52 * relief, cove);
    }
    if d < 38. {
        let coast = ease(13., 31., -x) * ease(38., 17., d);
        y = mix(y, height(x, -d), coast);
    }
    if d < 18. {
        y = mix(height(x, -d), y, ease(12., 18., d));
    }
    y
}

fn steps(knots: &[(f32, f32)]) -> Vec<f32> {
    let mut axis = vec![knots[0].0];
    for pair in knots.windows(2) {
        let (a, (b, step)) = (pair[0].0, pair[1]);
        let n = ((b - a) / step).ceil() as i32;
        for i in 1..=n {
            axis.push(mix(a, b, i as f32 / n as f32));
        }
    }
    axis
}

/// A building foundation and its oriented footprint. Positions are local to
/// the uplands origin, matching the generated vertices. North is negative Z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub id: u32,
    pub centre: [f32; 3],
    pub size: [f32; 3],
    pub yaw: f32,
}
impl Site {
    pub fn contains(&self, x: f32, d: f32, pad: f32) -> bool {
        let (s, c) = self.yaw.sin_cos();
        let dx = x - self.centre[0];
        let dz = -d - self.centre[2];
        (c * dx - s * dz).abs() < self.size[0] * 0.5 + pad
            && (s * dx + c * dz).abs() < self.size[2] * 0.5 + pad
    }
}
/// A shared tessellation and its emitted plan. A world generates this once.
/// The input controller interpolates the *same* triangles that rendering uses.
pub struct Country {
    pub seed: u32,
    pub x: Vec<f32>,
    pub depth: Vec<f32>,
    pub heights: Vec<f32>,
    pub houses: Vec<Site>,
    pub route: Vec<[f32; 2]>,
    pub groves: Vec<[f32; 3]>,
}
pub const BELL: [f32; 2] = [86.4, 167.5];
pub const DECK: f32 = WATER + 1.96;

/// Decimal distance along a route is independent from the camera. The two
/// segments share a level section across the arch. The seed bends approaches
/// between the fixed abutments and the authored destinations.
fn stream(seed: u32, channel: u32) -> f32 {
    let mut x = (seed ^ channel.wrapping_mul(0x9e3779b9)).wrapping_mul(0x85ebca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2ae35);
    ((x ^ (x >> 16)) >> 8) as f32 / 16777216.0
}
pub fn west(seed: u32, d: f32) -> f32 {
    let (main, _) = trail(d);
    let sweep = ease(18., 52., d) * ease(144., 95., d);
    let drift = 2.7 * noise(d * 0.024, 117. * stream(seed, 2)) * sweep;
    mix(main, 0.64, ease(133., 150., d)) + drift
}
pub fn east(seed: u32, x: f32) -> f32 {
    let bend =
        1.84 * noise(x * 0.067, 131. * stream(seed, 3)) * ease(15., 26., x) * ease(78., 52., x);
    knot(
        &[
            (13., BRIDGE),
            (20., BRIDGE),
            (30., 154.),
            (42., 159.),
            (57., 156.),
            (68., 161.),
            (77., 163.6),
            (90., 164.5),
            (104., 163.8),
        ],
        x,
    ) + bend
}
fn track_distance(seed: u32, x: f32, d: f32) -> f32 {
    let mut dist = f32::MAX;
    if d < 153. && (-27.0..5.).contains(&x) {
        dist = dist.min((x - west(seed, d)).abs().hypot((d - BRIDGE).max(0.)));
    }
    if (0.0..106.0).contains(&x) && (145.0..171.0).contains(&d) {
        dist = dist.min((d - east(seed, x)).abs().hypot((2. - x).max(0.)));
    }
    dist
}
fn profile(seed: u32, h: Ground<'_>, x: f32, d: f32) -> f32 {
    let mut y = ground(h, x, d);
    let arable = ease(16., 40., d) * ease(260., 200., d) * ease(3., 16., river_bank(x, d));
    if arable > 0. {
        let q = stream(seed, 11);
        y += arable
            * (1.34 * noise(x * 0.055 + 86. * q, d * 0.049 + 23. * q)
                + 0.29 * noise(x * 0.15 + 56. * q, d * 0.17));
    }
    if (66.0..108.).contains(&x) && (148.0..188.).contains(&d) {
        let shelf =
            ease(66., 78., x) * ease(108., 96., x) * ease(148., 162., d) * ease(188., 173., d);
        y = mix(
            y,
            3.55 - 0.017 * (d - 167.).powi(2) - 0.011 * (x - 87.).powi(2) + 0.038 * noise(x, d),
            shelf,
        );
    }
    if (13.0..156.0).contains(&d) && (-33.0..3.4).contains(&x) {
        let spread = (x - west(seed, d)).abs();
        let influence = ease(13., 24., d) * ease(156., 152., d) * ease(3.9, 0.93, spread);
        if influence > 0. {
            let path = knot(
                &[
                    (13., -2.),
                    (24., -6.2),
                    (40., -10.3),
                    (62., -12.65),
                    (82., -10.1),
                    (105., -12.2),
                    (125., -11.9),
                    (140., -14.68),
                    (148., DECK),
                    (153., DECK),
                ],
                d,
            );
            y = mix(y, path + 0.026 * noise(x * 2., d * 2.), influence);
        }
    }
    if (143.0..173.0).contains(&d) && (12.50..107.).contains(&x) {
        let spread = (d - east(seed, x)).abs();
        let influence = ease(6., 1.16, spread) * ease(107., 102., x);
        if influence > 0. {
            let path = knot(
                &[
                    (12.6, DECK),
                    (14., DECK),
                    (16.4, -14.88),
                    (18.6, -14.92),
                    (29., -11.75),
                    (43., -8.3),
                    (57., -4.1),
                    (71., 0.12),
                    (78., 2.05),
                    (85., 3.42),
                    (92., 3.1),
                    (105., -0.25),
                ],
                x,
            );
            y = mix(y, path + 0.024 * noise(x * 2., d * 2.), influence);
        }
    }
    y
}
impl Country {
    pub fn new(seed: u32, origin: Ground<'_>) -> Self {
        // Fine spacing covers the inhabited basin, not a cone around a camera.
        let x = steps(&[
            (-400., 0.),
            (-126., 2.45),
            (-48., 0.49),
            (-17., 0.34),
            (-6., 0.19),
            (7., 0.061),
            (17., 0.2),
            (36., 0.31),
            (111., 0.38),
            (145., 0.62),
            (400., 2.8),
        ]);
        let depth = steps(&[
            (-16., 0.),
            (-3., 0.38),
            (1., 0.18),
            (8., 0.056),
            (12., 0.11),
            (38., 0.29),
            (90., 0.39),
            (147., 0.36),
            (155., 0.19),
            (181., 0.32),
            (234., 0.41),
            (300., 1.08),
            (480., 2.2),
        ]);
        let mut heights = Vec::with_capacity(x.len() * depth.len());
        for &d in &depth {
            for &u in &x {
                heights.push(profile(seed, origin, u, d))
            }
        }
        let mut plan = Self {
            seed,
            x,
            depth,
            heights,
            houses: vec![],
            route: vec![],
            groves: vec![],
        };
        for d in [
            0., 3.1, 5.5, 7.7, 9.5, 13., 19., 26., 35., 43., 50., 58., 68., 75., 83., 94., 105.,
            115., 125., 134., 142., 148., 151.,
        ] {
            plan.route.push([west(seed, d), -d]);
        }
        for u in [
            2.4, 4., 8., 12., 14.5, 20., 25., 30., 36., 42., 50., 57., 63., 68., 73., 77., 81.,
            86.4,
        ] {
            plan.route.push([u, -east(seed, u)]);
        }
        plan.plan_houses();
        plan.grade_foundations();
        plan
    }
    pub fn height(&self, x: f32, d: f32) -> f32 {
        let index = |v: &[f32], a: f32| {
            let i = v
                .partition_point(|p| *p <= a)
                .saturating_sub(1)
                .min(v.len() - 2);
            (i, ((a - v[i]) / (v[i + 1] - v[i])).clamp(0., 1.))
        };
        let (i, u) = index(&self.x, x);
        let (j, v) = index(&self.depth, d);
        let w = self.x.len();
        let k = j * w + i;
        let (a, b, c, h) = (
            self.heights[k],
            self.heights[k + 1],
            self.heights[k + w + 1],
            self.heights[k + w],
        );
        if (i + j) % 2 == 0 {
            if v <= u {
                a + (b - a) * u + (c - b) * v
            } else {
                a + (c - h) * u + (h - a) * v
            }
        } else if u + v <= 1. {
            a + (b - a) * u + (h - a) * v
        } else {
            c + (h - c) * (1. - u) + (b - c) * (1. - v)
        }
    }
    pub fn terrace(&self, x: f32, d: f32) -> bool {
        (68.0..107.).contains(&x) && (150.0..184.).contains(&d)
    }
    pub fn road_distance(&self, x: f32, d: f32) -> f32 {
        track_distance(self.seed, x, d)
    }
    pub fn water(&self, x: f32, d: f32) -> bool {
        (59.0..290.).contains(&d) && river_bank(x, d) < 1.17 && self.height(x, d) < WATER + 0.015
    }
    pub fn road_y(&self, x: f32, d: f32) -> Option<f32> {
        if (1.90..=14.1).contains(&x) && (d - BRIDGE).abs() <= 0.74 {
            return Some(DECK);
        }
        (!self.water(x, d)).then(|| self.height(x, d))
    }
    /// Solids are derived from the same sites and bridge sides as the meshes.
    pub fn blocked(&self, x: f32, d: f32) -> bool {
        let lateral = (d - BRIDGE).abs();
        if (1.85..14.15).contains(&x) && (0.55..1.02).contains(&lateral) {
            return true;
        }
        if (1.86..14.14).contains(&x) && lateral <= 0.55 {
            return false;
        }
        if self.water(x, d) {
            return true;
        }
        if (x - BELL[0]).abs() < 1.25 && (d - BELL[1]).abs() < 1.26 {
            return true;
        }
        self.houses.iter().any(|site| site.contains(x, d, 0.22))
            || self
                .groves
                .iter()
                .any(|&[u, v, r]| (u - x).abs() < r && (u - x).hypot(v - d) < r)
    }
    /// Returns true only for a valid new tree site. Record its physical trunk.
    pub fn register_tree(&self, out: &mut Vec<[f32; 3]>, x: f32, d: f32, radius: f32) -> bool {
        let r = 0.16 + radius.max(0.06);
        if self.road_distance(x, d) < 1.28 + r
            || (d - BRIDGE).abs() < 1.65 && (0.0..17.0).contains(&x)
            || self.houses.iter().any(|h| h.contains(x, d, r + 0.44))
            || self.water(x, d)
            || (x - BELL[0]).hypot(d - BELL[1]) < 2.8
        {
            return false;
        }
        out.push([x, d, r]);
        true
    }
    fn grade_foundations(&mut self) {
        let bell = Site {
            id: 0,
            centre: [BELL[0], self.height(BELL[0], BELL[1]), -BELL[1]],
            size: [2.14, 8.5, 2.14],
            yaw: 0.,
        };
        // Flatten the foundation and apron at the same yaw as the emitted
        // cottage. Make a short cut/fill transition back into the hillside.
        for home in self.houses.iter().chain(std::iter::once(&bell)) {
            let [x, y, z] = home.centre;
            let (sin, cos) = home.yaw.sin_cos();
            let radius = 0.5 * home.size[0].hypot(home.size[2]) + 1.96;
            let i0 = self.x.partition_point(|&u| u < x - radius);
            let i1 = self.x.partition_point(|&u| u <= x + radius);
            let j0 = self.depth.partition_point(|&v| v < -z - radius);
            let j1 = self.depth.partition_point(|&v| v <= -z + radius);
            for j in j0..j1 {
                for i in i0..i1 {
                    let dx = self.x[i] - x;
                    let dz = -self.depth[j] - z;
                    let rx = (cos * dx - sin * dz).abs() - 0.5 * home.size[0];
                    let rz = (sin * dx + cos * dz).abs() - 0.5 * home.size[2];
                    let gap = rx.max(0.).hypot(rz.max(0.));
                    let u = j * self.x.len() + i;
                    self.heights[u] = mix(self.heights[u], y - 0.017, ease(1.43, 0.44, gap));
                }
            }
        }
    }
    fn plan_houses(&mut self) {
        let seed = self.seed;
        let seed_mix = |id: u32| seed ^ id.wrapping_mul(0x9fc61ca7);
        let mut place = |id: u32, x: f32, d: f32, big: bool| {
            let pick = |salt| stream(self.seed.wrapping_add(id * 137), salt);
            let w = 3.35 + pick(4) * 1.86;
            let l = 3.00 + pick(11) * 1.36;
            let height = if big {
                3.48 + pick(6) * 1.96
            } else {
                2.72 + pick(6) * 0.88
            };
            let y = self.height(x, d);
            let rad = 0.5 * w.hypot(l);
            if y < WATER + 0.78
                || self.road_distance(x, d) < rad + 1.5
                || (x - BELL[0]).hypot(d - BELL[1]) < rad + 1.85
            {
                return;
            }
            let edge = [(x - rad, d), (x + rad, d), (x, d - rad), (x, d + rad)];
            if edge
                .iter()
                .any(|&(u, v)| (self.height(u, v) - y).abs() > 1.32)
            {
                return;
            }
            if self.houses.iter().any(|p| {
                (p.centre[0] - x).hypot(-p.centre[2] - d)
                    < rad + 0.5 * p.size[0].hypot(p.size[2]) + 0.71
            }) {
                return;
            }
            let yaw = (pick(5) - 0.5) * 0.56 + if d < east(self.seed, x) { PI } else { 0. };
            self.houses.push(Site {
                id,
                centre: [x, y, -d],
                size: [w, height, l],
                yaw,
            });
        };
        for j in 0..5 {
            for i in 0..7 {
                let id = 1 + j * 7 + i;
                let x = 68.5
                    + i as f32 * 5.86
                    + 1.46 * (stream(seed_mix(id), seed_mix(id) ^ 0x72) - 0.5);
                let d = 153.7 + j as f32 * 5.75 + (stream(seed_mix(id), id + 11) - 0.5) * 1.23;
                place(id, x, d, true);
            }
        }
        for (i, &(x, d)) in [
            (-54., 128.),
            (-29., 166.),
            (-49., 172.),
            (38., 161.),
            (52., 188.),
            (-58., 190.),
            (29.5, 117.),
            (33.5, 139.),
            (-81., 155.),
            (-78., 149.),
            (-10., 207.),
        ]
        .iter()
        .enumerate()
        {
            for j in 0..6 {
                let id = 200 + i as u32 * 7 + j;
                place(
                    id,
                    x + 15. * (stream(seed_mix(id), 1) - 0.5),
                    d + 13. * (stream(seed_mix(id), 3) - 0.5),
                    false,
                );
            }
        }
    }
}
