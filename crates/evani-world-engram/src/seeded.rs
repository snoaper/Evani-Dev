//! A roll resolves into a normal editable Definition. Only the fine-grained
//! ground, path and planting samples are derived at load time. Neither the
//! active look, camera nor traversal order participates in those streams.
use super::{
    Definition, River,
    bridge::{Bridge, Family},
    building::{Form, House},
};
use evani_core::rng::Pcg32;
use evani_procedural::noise::value2;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Generator {
    IslesV1,
}

pub type Point = [f32; 2];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    /// World XZ, already transformed by the river.
    pub at: Point,
    pub size: f32,
    pub yaw: f32,
    pub seed: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IslesPlan {
    /// Local XZ. Warp both edges of each ribbon, not just its centre.
    pub trails: [Vec<Point>; 5],
    pub trees: Vec<Tree>,
}

impl Definition {
    fn rng(&self, name: &str) -> Pcg32 {
        Pcg32::new(self.seed.into(), self.stream(name).into())
    }

    /// Keep the art direction, name and enabled detail settings. All spatial
    /// decisions use independent streams shared by the five isles adapters.
    pub fn generated(&self, seed: u32) -> Result<Self, String> {
        self.validate(&self.style)?;
        let mut w = self.clone();
        w.generator = Some(Generator::IslesV1);
        w.seed = seed;
        let mut channel = w.rng("river");
        w.river = River {
            center: channel.range_f32(-8.45, -5.85),
            width: channel.range_f32(7.7, 10.9),
            drift: channel.range_f32(-0.19, 0.19),
        };
        // A shared inlet leaves room for the suspended islands and mine face.
        w.crossing_inlet = Some(channel.range_f32(8.35, 9.20));
        let mut span = w.rng("bridge");
        let arch = span.chance(0.5);
        w.bridge = Bridge {
            family: if arch { Family::Arch } else { Family::Truss },
            width: span.range_f32(2.16, 2.92),
            rise: span.range_f32(0.48, 0.88),
            bays: span.range_i32(5, 9) as u8,
        };
        w.relief = w.rng("relief").range_f32(0.83, 1.13);
        w.density = w.rng("density").range_f32(0.82, 1.22);
        w.buildings = settlement(w.rng("lots"));
        w.validate(&w.style)?;
        Ok(w)
    }

    /// Bounded ridges and shoulders on either side of the water. Masks fade
    /// into the fixed circuit verge, level building pad, bridge and ledges.
    /// Input coordinates and output elevation precede the river/relief map.
    pub fn landform(&self, x: f32, z: f32, base: f32) -> f32 {
        if self.generator.is_none() {
            return base;
        }
        let ramp = |v: f32| {
            let t = v.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        // Level the entire settlement pad, including the westernmost wall
        // and the back of the gatehouse, before grading the approach.
        let pad = ramp((x - 2.) / 1.5)
            * ramp((25. - x) / 2.)
            * ramp((z - 22.) / 1.6)
            * ramp((43. - z) / 1.25);
        let base = base * (1. - pad);
        let east = ramp((x + 1.8) / 3.8) * ramp((13. - x) / 4.5) * ramp((19. - z) / 5.);
        let west = ramp((-12.7 - x) / 5.) * ramp((z - 4.8) / 5.);
        let back = ramp((z - 42.) / 8.);
        let weight = east.max(west).max(back);
        if weight == 0. {
            return base;
        }
        let broad = value2(x / 8.7, z / 10.3, self.seed);
        let fine = value2(x / 4.2, z / 4.3, self.seed.wrapping_add(1));
        let offset = (broad - 0.38) * 3.75 + (fine - 0.5) * 0.74;
        (base + weight * offset).max(0.)
    }

    /// The original recipes supply authored control points, preserving each
    /// approved composition. New seeds use the same five paths in every look.
    pub fn isles_plan(&self, authored: [&[Point]; 5]) -> IslesPlan {
        let Some(Generator::IslesV1) = self.generator else {
            return IslesPlan {
                trails: authored.map(<[Point]>::to_vec),
                trees: Vec::new(),
            };
        };
        let mut rng = self.rng("paths");
        let ford = rng.range_f32(-23.8, -18.2);
        let turn = rng.range_f32(2.2, 5.7);
        let fork = [turn, -9.1];
        let hill = [5.9, -16.3];
        let junction = [ford, rng.range_f32(10.3, 12.3)];
        let trails = [
            vec![
                hill,
                [rng.range_f32(3.2, 5.55), -12.8],
                fork,
                [rng.range_f32(1.3, 3.4), -5.8],
                [0.8, -2.35],
                [-0.74, -0.5],
                [-2., 0.],
            ],
            // The western mesa and falls occupy the old straight line. Walk
            // north along the bank, then turn out over the open shoulder.
            vec![
                [-12., 0.],
                [-12.87, 0.38],
                [-13., 3.32],
                [-13.7, 6.42],
                [-16.25, 8.05],
                junction,
                [ford + 1.1, 14.5],
                [-16.7, 16.3],
                [-14.45, 18.42],
                [-12.48, 19.],
            ],
            vec![
                hill,
                [11.7, rng.range_f32(-17.2, -15.68)],
                [17.95, rng.range_f32(-18.2, -16.62)],
                [22.08, -18.68],
            ],
            vec![
                [0.8, 20.],
                [rng.range_f32(2.8, 5.1), 21.64],
                [rng.range_f32(6.7, 9.), 23.2],
                [11.4, 25.43],
                [13.84, 27.07],
            ],
            vec![
                junction,
                [ford - 1.62, 15.83],
                [rng.range_f32(-26., -21.), 21.48],
                [rng.range_f32(-24., -18.), 26.4],
                [-17.2, 30.15],
                [rng.range_f32(-26.5, -20.2), 34.3],
                [-26.8, 38.5],
            ],
        ];
        let mut plan = IslesPlan {
            trails,
            trees: Vec::new(),
        };
        let mut rng = self.rng("groves");
        // Plant in groups with a clear path between the trunks. All centres
        // are on permanent ground outside the race, plaza and jump districts.
        for [left, near, right, far] in [
            [0.42, -20., 4.8, -10.6],
            [3.7, -5.5, 10.5, 3.7],
            [3.3, 5.2, 9.6, 16.4],
            [-24.9, 8.4, -15.5, 14.9],
            [-28.8, 16.5, -17.5, 25.7],
            [-29.5, 25.9, -14.8, 36.2],
        ] {
            let cx = rng.range_f32(left, right);
            let cz = rng.range_f32(near, far);
            let mut placed = 0;
            for _ in 0..80 {
                let x = cx + rng.range_f32(-4.4, 4.4);
                let z = cz + rng.range_f32(-4.2, 4.2);
                if !(left..right).contains(&x)
                    || !(near..far).contains(&z)
                    || plan.trail_distance(x, z) < 1.85
                {
                    continue;
                }
                let x = self.river.warp(x, z);
                // Keep the walk from the kart back to the eastern landing open.
                if x > 2. && (z + 1.7 + 0.6 * (x - 5.38)).abs() < 1.9
                    || plan
                        .trees
                        .iter()
                        .any(|t| (x - t.at[0]).hypot(z - t.at[1]) < 1.7)
                {
                    continue;
                }
                plan.trees.push(Tree {
                    at: [x, z],
                    size: rng.range_f32(0.75, 1.24),
                    yaw: rng.range_f32(0., std::f32::consts::TAU),
                    // Tree interpreters form a floating-point phase from this
                    // variant. Keep twig increments representable in f32.
                    seed: rng.next_u32() >> 20,
                });
                placed += 1;
                if placed >= (self.density * 7.).round() as usize {
                    break;
                }
            }
        }
        plan
    }
}

impl IslesPlan {
    pub fn trail_distance(&self, x: f32, z: f32) -> f32 {
        let mut nearest = f32::INFINITY;
        for edge in self.trails.iter().flat_map(|p| p.windows(2)) {
            let [a, b] = [edge[0], edge[1]];
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let t = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz).max(0.001))
                .clamp(0.0, 1.0);
            nearest = nearest.min((x - a[0] - dx * t).hypot(z - a[1] - dz * t));
        }
        nearest
    }
}

fn settlement(mut rng: Pcg32) -> Vec<House> {
    // Pack the main row on the level terrace. Keep an alley east of the inn
    // and reserve the back of the eastern parcel for the gatehouse. Widths
    // and centres fall on the same fine-cell grid as the voxel joinery.
    let lot = |id: &str, x: i32, z: i32, half: i32, form| House {
        id: id.into(),
        form,
        at: [x as f32 / 16., z as f32 / 16.],
        width: half as f32 / 8.,
    };
    let inn = lot(
        "inn",
        rng.range_i32(178, 188),
        rng.range_i32(554, 566),
        rng.range_i32(36, 41),
        if rng.chance(0.5) {
            Form::Shop
        } else {
            Form::Cottage
        },
    );
    let bakery = lot(
        "bakery",
        rng.range_i32(278, 292),
        rng.range_i32(541, 547),
        rng.range_i32(28, 32),
        if rng.chance(0.5) {
            Form::Shop
        } else {
            Form::Cottage
        },
    );
    let potter = lot(
        "potter",
        rng.range_i32(87, 95),
        rng.range_i32(527, 547),
        rng.range_i32(22, 27),
        if rng.chance(0.5) {
            Form::Cottage
        } else {
            Form::Tower
        },
    );
    let gate = lot(
        "gate",
        rng.range_i32(297, 322),
        rng.range_i32(625, 633),
        rng.range_i32(25, 31),
        Form::Tower,
    );
    let mut buildings = vec![inn, bakery, potter, gate];
    // On larger markets a side street runs between an additional shop and
    // the bakery. Its entrance faces the free southern side of the terrace.
    if rng.chance(0.5) {
        buildings.push(lot(
            "clothier",
            rng.range_i32(331, 338),
            rng.range_i32(438, 459),
            rng.range_i32(23, 28),
            Form::Shop,
        ));
    }
    buildings
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_recipes_round_trip_without_changing_authored_defaults() {
        let json = include_str!("../../../apps/bright-toon-isles/world.json");
        let base = Definition::parse(json, "WK01").unwrap();
        let mut original = serde_json::to_value(&base).unwrap();
        assert!(original.get("generator").is_none());
        original["generator"] = "unknown".into();
        assert!(Definition::parse(&original.to_string(), "WK01").is_err());
        for seed in [0, 7, 42, u32::MAX] {
            let world = base.generated(seed).unwrap();
            let saved = serde_json::to_string(&world).unwrap();
            let restored = Definition::parse(&saved, "WK01").unwrap();
            assert_eq!(world, restored);
            assert_eq!(world.isles_plan([&[]; 5]), restored.isles_plan([&[]; 5]));
        }
    }
}
