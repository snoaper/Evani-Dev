//! Spatial lighting recipes for local pools of bounced daylight. Each source
//! is submitted to the regular Evani light list, so attenuation and material
//! normals work at any viewpoint. No exposure or camera changes are needed.
use crate::atelier::{P, add};
use evani_render::{light::Light, world::RenderWorld};
#[derive(Clone, Copy, Debug)]
pub struct Bounce {
    pub origin: P,
    pub colour: P,
    pub reach: f32,
    pub power: f32,
}
impl Bounce {
    pub const fn new(origin: P, colour: P, reach: f32, power: f32) -> Self {
        Self {
            origin,
            colour,
            reach,
            power,
        }
    }
    pub fn draw(self, render: &mut RenderWorld, anchor: P, gain: f32) {
        if !self
            .origin
            .iter()
            .chain(self.colour.iter())
            .chain(anchor.iter())
            .all(|v| v.is_finite())
            || ![self.reach, self.power, gain]
                .iter()
                .all(|v| v.is_finite() && *v > 0.)
        {
            return;
        }
        render.draw_light(Light::new(
            add(anchor, self.origin),
            self.colour,
            self.reach,
            self.power * gain,
        ));
    }
}
/// Daylight falls on the lower reach from the break overhead, then bounces
/// back from wet rock and suspended droplets. The lamp has a much shorter reach.
pub const MILL_LIGHTS: [Bounce; 5] = [
    Bounce::new([-0.80, 5.67, 1.53], [1., 0.839, 0.61], 12.2, 29.0),
    Bounce::new([2.10, 4.27, -2.61], [1., 0.901, 0.736], 9.6, 15.2),
    Bounce::new([1.62, 8.52, -9.93], [0.812, 0.908, 1.0], 17.9, 44.0),
    Bounce::new([-4.33, 1.58, 1.32], [0.805, 0.908, 1.0], 6.3, 4.7),
    Bounce::new([3.76, 1.97, -1.56], [1., 0.405, 0.106], 2.65, 0.56),
];

/// Reflected daylight from an open courtyard and its upper stairwell.
/// The four emitters follow a square's anchor when a game places it.
pub const COURT_LIGHTS: [Bounce; 4] = [
    Bounce::new([2.62, 6.20, -3.15], [1., 0.882, 0.699], 11.40, 13.4),
    Bounce::new([-3.39, 4.52, -6.8], [1., 0.841, 0.68], 7.2, 1.3),
    Bounce::new([2.01, 6.73, -14.92], [0.92, 0.97, 1.], 11.6, 14.4),
    Bounce::new([-4.4, 1.25, -9.41], [1., 0.466, 0.165], 2.6, 0.47),
];
pub fn draw_bank(render: &mut RenderWorld, anchor: P, sources: &[Bounce], gain: f32) {
    for &source in sources {
        source.draw(render, anchor, gain);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_sources_follow_placement() {
        let mut r = RenderWorld::default();
        draw_bank(&mut r, [0., 0., 66.], &MILL_LIGHTS, 1.);
        assert_eq!(r.lights.len(), 5);
        assert_eq!(r.lights[0].position, [-0.8, 5.67, 67.53]);
        assert!(
            r.lights
                .iter()
                .all(|p| p.position[2] - p.range > 32. && p.position[0] + p.range < 25.)
        );
        draw_bank(&mut r, [0.; 3], &MILL_LIGHTS, 0.);
        assert_eq!(r.lights.len(), 5);
    }
}
