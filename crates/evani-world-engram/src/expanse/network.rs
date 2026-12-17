//! Smooth, non-periodic carriageways and settlement lanes. Each family
//! stays inside a disjoint band. Their slope product is below one, giving
//! a unique crossing for every pair of perpendicular carriageways.
use super::*;

pub(super) const ROW: f64 = 320.;
pub(super) const COL: f64 = 384.;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Axis {
    East,
    North,
    Trail,
}

impl Axis {
    fn spacing(self) -> f64 {
        if self == Self::East { ROW } else { COL }
    }
    fn phase(self) -> f64 {
        if self == Self::North { 0.5 * COL } else { 0. }
    }
    fn reach(self) -> f64 {
        if self == Self::Trail { 95. } else { 53. }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Curve {
    key: u64,
    axis: Axis,
    primary: bool,
    base: f64,
}

#[derive(Clone, Copy)]
pub(super) struct Point {
    pub value: f64,
    pub slope: f64,
}

#[derive(Clone, Copy)]
struct Hit {
    along: f64,
    distance: f64,
}

impl Curve {
    #[inline]
    fn wave(self, key: u64, t: f64, wavelength: f64, amplitude: f64) -> Point {
        let q = t / wavelength;
        let i = q.floor() as i64;
        let f = q - i as f64;
        let control = |index: i64| {
            if self.primary && index == 0 {
                return 0.;
            }
            let raw = fraction(cell(key, index, 89)) * 2. - 1.;
            if self.primary && index == 1 {
                // Both wavelengths turn the same way out of the apron.
                let side = if self.key & 1 == 0 { 1. } else { -1. };
                side * amplitude * (0.62 + 0.38 * raw.abs())
            } else {
                raw * amplitude
            }
        };
        let a = control(i);
        let b = control(i.wrapping_add(1));
        Point {
            value: mix(a, b, smooth(f)),
            slope: (b - a) * 6. * f * (1. - f) / wavelength,
        }
    }

    pub(super) fn at(mut self, t: f64) -> Point {
        let (u, sign) = if self.primary {
            if t.abs() <= 32. {
                return Point {
                    value: 0.,
                    slope: 0.,
                };
            }
            if t < 0. {
                self.key = hash(self.key ^ 0x73c1);
            }
            (t.abs() - 32., t.signum())
        } else {
            (t, 1.)
        };
        let (a, b) = if self.axis == Axis::Trail {
            (
                self.wave(self.key ^ 0x3167, u + 31., 182., 16.8),
                self.wave(self.key ^ 0x92ab, u + 17., 86., 5.6),
            )
        } else {
            (
                self.wave(self.key ^ 0x6731, u, 318., 28.),
                self.wave(
                    self.key ^ 0x26e9,
                    u + if self.primary { 0. } else { 51. },
                    157.,
                    7.5,
                ),
            )
        };
        Point {
            value: self.base + a.value + b.value,
            slope: sign * (a.slope + b.slope),
        }
    }

    /// The perpendicular offset is refined against the curve. Work with
    /// small local deltas to preserve width even very far from the origin.
    fn project(self, u: f64, q: f64) -> Hit {
        let p = self.at(u);
        let mut dt = (q - p.value) * p.slope / (1. + p.slope * p.slope);
        let next = self.at(u + dt);
        dt += ((q - next.value) * next.slope - dt) / (1. + next.slope * next.slope);
        let height = self.at(u + dt).value;
        Hit {
            distance: norm(dt, height - q),
            along: p.value,
        }
    }
}

impl Expanse {
    pub(super) fn curve(&self, axis: Axis, index: i64) -> Curve {
        let key = cell(self.key ^ 0x9785, index, axis as i64);
        let primary = axis == Axis::East && index == 0;
        let shift = if primary {
            0.
        } else if axis == Axis::Trail && index == 0 {
            71.
        } else {
            (2. * random(key, 7) - 1.) * if axis == Axis::Trail { 32. } else { 16. }
        };
        let base = index as f64 * axis.spacing() + axis.phase() + shift;
        Curve {
            key,
            axis,
            base,
            primary,
        }
    }

    fn nearest(&self, axis: Axis, u: f64, q: f64) -> Hit {
        let spacing = axis.spacing();
        let k = ((q - axis.phase()) / spacing).round() as i64;
        let offset = q - (k as f64 * spacing + axis.phase());
        let mut hit = self.curve(axis, k).project(u, q);
        // No other band can be closer than the nearest point of its
        // envelope. Most samples only need one curve per family.
        if spacing - offset.abs() - axis.reach() < hit.distance {
            let other = k.wrapping_add(if offset > 0. { 1 } else { -1 });
            let alternative = self.curve(axis, other).project(u, q);
            if alternative.distance < hit.distance {
                hit = alternative;
            }
        }
        hit
    }

    #[cfg(test)]
    pub(super) fn nearest_for_test(&self, x: f64, z: f64, east: bool) -> f64 {
        if east {
            self.nearest(Axis::East, x, z).distance
        } else {
            self.nearest(Axis::North, z, x).distance
        }
    }
    fn shift(&self, column: i64) -> f64 {
        if column == 0 {
            96.
        } else if cell(self.key, column, 0x561) & 1 == 0 {
            87.
        } else {
            -87.
        }
    }

    pub(super) fn district(&self, column: i64, row: i64) -> Option<District> {
        let key = cell(self.key ^ 0x896a_568f, column, row);
        let first = column == 0 && row == 0;
        if !first && random(key, 9) < 0.31 {
            return None;
        }
        let size = if first { 0.88 } else { random(key, 15) };
        let z = row as f64 * ROW
            + self.shift(column)
            + (2. * random(key, 8) - 1.) * if first { 4. } else { 13. };
        let lane = self.curve(Axis::Trail, column);
        let at = lane.at(z);
        let angle = at.slope.atan() + 0.21 * (random(key, 3) - 0.5);
        let (s, c) = angle.sin_cos();
        let radius = 30.5 + 21. * size;
        let stretch = |channel| (radius - 6.) * (0.56 + 0.44 * random(key, channel));
        Some(District {
            key,
            column,
            centre: [at.value, z],
            axis: [c, -s],
            radius,
            arms: [stretch(4), stretch(5)],
            court: 3.26 + size * 2.15,
            size,
        })
    }

    /// Candidate neighbourhood for a tile or a single query. Extra columns
    /// and rows are only visited if they can beat the current path distance.
    pub(super) fn districts(&self, x: f64, z: f64, reach: f64, mut visit: impl FnMut(District)) {
        let col = (x / COL).round() as i64;
        let dx = x - col as f64 * COL;
        let next = col.wrapping_add(if dx > 0. { 1 } else { -1 });
        for i in [col, next] {
            if (x - i as f64 * COL).abs() > 95. + reach {
                continue;
            }
            let delta = z - self.shift(i);
            let row = (delta / ROW).round() as i64;
            let dz = delta - row as f64 * ROW;
            let neighbour = row.wrapping_add(if dz > 0. { 1 } else { -1 });
            for j in [row, neighbour] {
                if (delta - j as f64 * ROW).abs() <= 13. + reach
                    && let Some(district) = self.district(i, j)
                {
                    visit(district);
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct District {
    pub key: u64,
    pub column: i64,
    pub centre: [f64; 2],
    pub axis: [f64; 2],
    pub radius: f64,
    pub arms: [f64; 2],
    pub court: f64,
    pub size: f64,
}

impl District {
    fn cross_path(self, x: f64, z: f64) -> f64 {
        let u = x - self.centre[0];
        let v = z - self.centre[1];
        let [a, b] = self.axis;
        let p = (a * u + b * v).clamp(-self.arms[0], self.arms[1]);
        norm(u - p * a, v - p * b) - TRAIL_WIDTH * 0.55
    }
}

/// Filleted corners leave room to turn. A simple minimum is used once
/// either carriageway is outside the corner's radius.
fn junction(a: f64, b: f64, radius: f64) -> f64 {
    if a >= radius || b >= radius {
        a.min(b)
    } else {
        radius - norm(radius - a, radius - b)
    }
}

pub(super) struct Network {
    pub road: f64,
    pub path: f64,
    pub pavement: f64,
    pub centre: [f64; 2],
    pub village: f64,
    pub grade_x: f64,
    pub grade_z: f64,
}

impl Network {
    pub(super) fn at(world: &Expanse, x: f64, z: f64) -> Self {
        let ew = world.nearest(Axis::East, x, z);
        let ns = world.nearest(Axis::North, z, x);
        let trail = world.nearest(Axis::Trail, z, x);
        let a = ew.distance - ROAD_WIDTH * 0.5;
        let b = ns.distance - ROAD_WIDTH * 0.5;
        let road = junction(a, b, 3.8);
        let mut path = trail.distance - TRAIL_WIDTH * 0.5;
        let mut village = 0.0;
        let mut centre = [0.; 2];
        let mut outer = 24.0f64;
        world.districts(x, z, (path + 49.).max(92.), |district| {
            let radial = norm(x - district.centre[0], z - district.centre[1]);
            let boundary = radial - district.radius;
            if boundary < 38. {
                // The village is a single low terrace. All of its occupied
                // footprints fit entirely inside the constant-height core.
                village = 1. - ramp(0., 38., boundary);
                centre = district.centre;
            }
            outer = outer.min(boundary + 0.65);
            path = junction(path, district.cross_path(x, z), 1.).min(radial - district.court);
        });
        path = path.max(-road);
        let street = road.min(path);
        let pavement = outer.max(-street).max(street - 1.61).min(24.);
        let grade_x = mix(x, ns.along, 1. - ramp(0., 12., b));
        let grade_z = mix(z, ew.along, 1. - ramp(0., 12., a));
        Self {
            road,
            path,
            pavement,
            centre,
            village,
            grade_x,
            grade_z,
        }
    }
}
