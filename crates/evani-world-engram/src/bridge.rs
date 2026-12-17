//! A structural crossing shared by the style adapters and the walk solver.
use super::River;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Family {
    Arch,
    Truss,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bridge {
    pub family: Family,
    pub width: f32,
    pub rise: f32,
    pub bays: u8,
}

impl Bridge {
    pub fn validate(self) -> Result<(), String> {
        if !(1.6..=3.2).contains(&self.width)
            || !(0.25..=1.2).contains(&self.rise)
            || !(3..=12).contains(&self.bays)
        {
            return Err("bridge requires width 1.6–3.2 m, rise 0.25–1.2 m and 3–12 bays".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    pub start: f32,
    pub end: f32,
    pub spec: Bridge,
    pub banks: [f32; 2],
}

impl Crossing {
    pub fn new(river: River, spec: Bridge) -> Self {
        Self {
            start: river.warp(-9.93, 0.0),
            end: river.warp(-3.19, 0.0),
            banks: river.banks(0.0),
            spec,
        }
    }
    /// Extend the two landing slabs to cover both corners of a drifting
    /// channel. At the centre the bank is unchanged on a straight river.
    pub fn landings(self, river: River) -> [[f32; 2]; 2] {
        let [mut left, mut right] = self.banks;
        for side in [-0.5, 0.5] {
            let [a, b] = river.banks(side * self.spec.width);
            left = left.min(a);
            right = right.max(b);
        }
        [[self.start, left], [self.end, right]]
    }
    pub fn rail_offset(self) -> f32 {
        self.spec.width * 0.5 - 0.07
    }
    pub fn post_height(self) -> f32 {
        match self.spec.family {
            Family::Truss => 0.65 + self.spec.rise * 0.66,
            Family::Arch => 0.98,
        }
    }

    pub fn height(self, x: f32) -> f32 {
        let t = ((x - self.start) / (self.end - self.start)).clamp(0.0, 1.0);
        let y = match self.spec.family {
            Family::Arch => 4.0 * t * (1.0 - t) * self.spec.rise,
            Family::Truss => 0.0,
        };
        0.13 + y
    }
    pub fn deck(self) -> impl Iterator<Item = [f32; 3]> {
        let steps = u32::from(self.spec.bays) * 6;
        (0..=steps).map(move |i| {
            let x = self.start + (self.end - self.start) * i as f32 / steps as f32;
            [x, self.height(x), 0.0]
        })
    }
    /// Generate structural, material-neutral railing and diagonal members.
    pub fn members(self) -> Vec<Beam> {
        let mut members = Vec::new();
        let steps = usize::from(self.spec.bays);
        for side in [-1.0, 1.0] {
            let z = side * self.rail_offset();
            let at = |t: f32, h: f32| {
                let x = self.start + (self.end - self.start) * t;
                [x, self.height(x) + h, z]
            };
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let top = self.post_height();
                members.push(Beam {
                    from: at(t, -0.05),
                    to: at(t, top),
                    kind: Member::Post,
                });
                if i == steps {
                    continue;
                }
                let next = (i + 1) as f32 / steps as f32;
                if self.spec.family == Family::Truss {
                    let rise = if i % 2 == 0 { [0.0, top] } else { [top, 0.0] };
                    members.push(Beam {
                        from: at(t, rise[0]),
                        to: at(next, rise[1]),
                        kind: Member::Brace,
                    });
                    members.push(Beam {
                        from: at(t, top),
                        to: at(next, top),
                        kind: Member::Rail,
                    });
                    members.push(Beam {
                        from: at(t, 0.04),
                        to: at(next, 0.04),
                        kind: Member::Rail,
                    });
                } else {
                    for j in 0..6 {
                        for h in [0.01, 0.41, 0.775] {
                            let dt = 1.0 / (6.0 * steps as f32);
                            members.push(Beam {
                                from: at(t + j as f32 * dt, h),
                                to: at(t + (j + 1) as f32 * dt, h),
                                kind: Member::Rail,
                            });
                        }
                    }
                }
            }
        }
        members
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Member {
    Rail,
    Post,
    Brace,
}
#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub kind: Member,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switch_family_without_moving_landings() {
        let river = River {
            center: -7.,
            width: 10.,
            drift: 0.0,
        };
        let arch = Crossing::new(
            river,
            Bridge {
                family: Family::Arch,
                width: 2.4,
                rise: 0.8,
                bays: 4,
            },
        );
        let truss = Crossing::new(
            river,
            Bridge {
                family: Family::Truss,
                ..arch.spec
            },
        );
        assert_eq!(arch.deck().next(), truss.deck().next());
        assert_eq!(arch.deck().last(), truss.deck().last());
        assert!(arch.height(-6.) > truss.height(-6.));
        assert_eq!(
            truss
                .members()
                .iter()
                .filter(|b| b.kind == Member::Brace)
                .count(),
            8
        );
    }
}
