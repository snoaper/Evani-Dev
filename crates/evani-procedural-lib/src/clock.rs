//! The drifting effects' clock: one held moment for the library's effects
//! that drift with time (the distance fog's wisps, the sky dome's clouds).
//!
//! In a game they drift with the clock, as before. A render service holds
//! them still ([`hold`]), so its picture of an asset is a pure function of
//! the params it set, never of how long the page happened to run before the
//! shot (2026-11-14: the Evani.commons render app shot the same view of the
//! sky dome twice and 3.3% of the pixels differed, by up to 53 of 255, as its
//! clouds drifted on; the distance fog's wisps did the same on 41% of them,
//! by up to 4). With nothing held, nothing changes.

use evani_core::ecs::World;

/// The held moment (s), as a world resource; `None` or no resource: the
/// effects drift with the clock.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnimClock {
    pub held_s: Option<f64>,
}

/// The held moment in `world`, if any.
pub fn held(world: &World) -> Option<f64> {
    world.try_res::<AnimClock>().and_then(|c| c.held_s)
}

/// Hold the drifting effects at `held_s` seconds (`None`: let them drift with
/// the clock again). Only a change is written.
pub fn hold(world: &mut World, held_s: Option<f64>) {
    let held_s = held_s.filter(|t| t.is_finite()).map(|t| t.max(0.0));
    if world.try_res::<AnimClock>().is_none() {
        world.insert_resource(AnimClock::default());
    }
    if let Some(mut c) = world.try_res_mut::<AnimClock>()
        && c.held_s != held_s
    {
        c.held_s = held_s;
    }
    // The sky dome's clouds (an engine module this crate hosts).
    #[cfg(feature = "host-sky")]
    if let Some(mut pw) = world.try_res_mut::<evani_material_proc::ProcWorld>()
        && pw.drift_held != held_s
    {
        pw.drift_held = held_s;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holding_and_freeing_the_clock() {
        let mut w = World::new();
        assert_eq!(held(&w), None, "nothing held without the resource");
        hold(&mut w, Some(24.0));
        assert_eq!(held(&w), Some(24.0));
        hold(&mut w, Some(-3.0));
        assert_eq!(held(&w), Some(0.0), "never before the start");
        hold(&mut w, Some(f64::NAN));
        assert_eq!(held(&w), None, "a broken value holds nothing");
        hold(&mut w, None);
        assert_eq!(held(&w), None);
    }
}
