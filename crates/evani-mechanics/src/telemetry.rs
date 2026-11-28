//! What a run did, in numbers: how far the player moved, how high it got,
//! whether it stood on a free box, and how many boxes were pushed and knocked
//! over. The automatic run (the starter's own script, `<prefix>.autoplay`)
//! ends with these frozen, as one JSON line the load check, the headless
//! viewport run and the code review read (docs/MECHANICS.md).
//!
//! The same script gives the same numbers every time: [`Telemetry::checksum`]
//! is over the exact bits of where everything ended.

use core::fmt::Write;

use evani_physics::bodies::V3;

use crate::zone::Zone;

/// Steps in a row on a free box before it counts as standing on it.
pub const LANDED_STEPS: u32 = 6;

/// Where the player (or vehicle) is, as a mechanic reports it each step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Player {
    pub pos: V3,
    /// The free box it stands on.
    pub on_box: Option<usize>,
}

/// The run's numbers. World resource.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Telemetry {
    /// The starter's id.
    pub mechanic: &'static str,
    /// The script is (or was) playing: these are an automatic run's numbers.
    pub autoplay: bool,
    /// The script ended: the numbers are final.
    pub done: bool,
    /// Fixed steps counted.
    pub ticks: u32,
    /// Distance the player travelled (m).
    pub moved_m: f32,
    /// The highest the player got (m).
    pub max_height_m: f32,
    /// Free boxes in the zone, and how many were knocked over (tipped past
    /// 45 degrees) and pushed more than half a metre.
    pub boxes: u32,
    pub boxes_knocked: u32,
    pub boxes_moved: u32,
    /// The player stood on a free box.
    pub landed_on_box: bool,
    /// Where the player is.
    pub pos: V3,
    /// Over the exact bits of the player's and every box's place at the end.
    pub checksum: u32,
    /// The mechanic's own numbers (a level, a top speed).
    pub extra: Vec<(&'static str, f32)>,
    last: Option<V3>,
    on_box: u32,
}

impl Telemetry {
    /// A fresh count for `mechanic`.
    pub fn start(mechanic: &'static str, autoplay: bool) -> Self {
        Self { mechanic, autoplay, ..Self::default() }
    }

    /// Count one fixed step (nothing after the script ended: its numbers stay).
    pub fn observe(&mut self, zone: &Zone, p: &Player) {
        if self.done {
            return;
        }
        self.ticks += 1;
        if let Some(l) = self.last {
            let d = [p.pos[0] - l[0], p.pos[1] - l[1], p.pos[2] - l[2]];
            self.moved_m += (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        }
        self.last = Some(p.pos);
        self.pos = p.pos;
        self.max_height_m = self.max_height_m.max(p.pos[1]);
        self.on_box = if p.on_box.is_some() { self.on_box + 1 } else { 0 };
        self.landed_on_box |= self.on_box >= LANDED_STEPS;
        self.boxes = zone.free_boxes();
        self.boxes_knocked = zone.knocked();
        self.boxes_moved = zone.moved();
    }

    /// The player was put somewhere else (back to the start of a track): the
    /// way from where it was to where it is now is not counted as distance.
    pub fn forget_last(&mut self) {
        self.last = None;
    }

    /// The script ended: take the mechanic's own numbers and the checksum,
    /// and hold everything.
    pub fn finish(&mut self, zone: &Zone, extra: Vec<(&'static str, f32)>) {
        self.extra = extra;
        self.checksum = checksum(zone, self.pos);
        self.done = true;
    }

    /// The numbers as one JSON object.
    pub fn json(&self) -> String {
        let mut s = String::with_capacity(256);
        let _ = write!(
            s,
            "{{\"mechanic\":\"{}\",\"autoplay\":{},\"done\":{},\"ticks\":{},\"moved_m\":{},\"max_height_m\":{},\"boxes\":{},\"boxes_knocked\":{},\"boxes_moved\":{},\"landed_on_box\":{},\"pos\":[{},{},{}],\"checksum\":\"{:08x}\",\"extra\":{{",
            self.mechanic,
            self.autoplay,
            self.done,
            self.ticks,
            num(self.moved_m),
            num(self.max_height_m),
            self.boxes,
            self.boxes_knocked,
            self.boxes_moved,
            self.landed_on_box,
            num(self.pos[0]),
            num(self.pos[1]),
            num(self.pos[2]),
            self.checksum,
        );
        for (i, (k, v)) in self.extra.iter().enumerate() {
            let _ = write!(s, "{}\"{k}\":{}", if i == 0 { "" } else { "," }, num(*v));
        }
        s.push_str("}}");
        s
    }
}

/// A number JSON can hold (0 for one that isn't finite).
fn num(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

/// FNV-1a over the bits of the player's place and every box's place and turn.
pub fn checksum(zone: &Zone, player: V3) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    let mut eat = |v: f32| {
        for b in v.to_bits().to_le_bytes() {
            h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
        }
    };
    player.into_iter().for_each(&mut eat);
    for b in &zone.bodies.bodies {
        b.pos.into_iter().chain(b.rot).for_each(&mut eat);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    #[test]
    fn it_counts_the_way_the_height_and_a_stand_on_a_box() {
        let zone = Zone::new(Scene::Shared);
        let mut t = Telemetry::start("explore", true);
        t.observe(&zone, &Player { pos: [0.0, 0.0, 0.0], on_box: None });
        t.observe(&zone, &Player { pos: [3.0, 0.0, 4.0], on_box: None });
        assert!((t.moved_m - 5.0).abs() < 1e-6);
        for k in 0..LANDED_STEPS {
            assert!(!t.landed_on_box, "not before {LANDED_STEPS} steps in a row (step {k})");
            t.observe(&zone, &Player { pos: [3.0, 1.5, 4.0], on_box: Some(7) });
        }
        assert!(t.landed_on_box && (t.max_height_m - 1.5).abs() < 1e-6);
        assert_eq!((t.boxes, t.boxes_knocked, t.boxes_moved), (14, 0, 0));
        t.finish(&zone, vec![("level", 2.0)]);
        let ticks = t.ticks;
        t.observe(&zone, &Player { pos: [9.0, 9.0, 9.0], on_box: None });
        assert_eq!(t.ticks, ticks, "the numbers hold after the script ended");
        let j = t.json();
        assert!(j.starts_with("{\"mechanic\":\"explore\",\"autoplay\":true,\"done\":true,") && j.ends_with("\"extra\":{\"level\":2}}"), "{j}");
        assert!(j.contains("\"moved_m\":6.5,") && j.contains("\"landed_on_box\":true"), "{j}");
    }

    #[test]
    fn the_checksum_follows_every_bit() {
        let mut zone = Zone::new(Scene::Shared);
        let a = checksum(&zone, [1.0, 2.0, 3.0]);
        assert_eq!(a, checksum(&zone, [1.0, 2.0, 3.0]));
        assert_ne!(a, checksum(&zone, [1.0, 2.0, 3.000_000_2]));
        zone.bodies.bodies[6].pos[0] += 1e-6;
        assert_ne!(a, checksum(&zone, [1.0, 2.0, 3.0]), "a box a hair off moves it");
    }
}
