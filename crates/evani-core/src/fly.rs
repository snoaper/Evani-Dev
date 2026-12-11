//! The free-fly spectator camera (feature `fly`; docs/SCENES.md "Free-fly").
//!
//! One camera for every scene the engine shows: no character, no gravity and
//! no collision. WASD flies along the view, the mouse turns it (held, or
//! through the pointer lock after a click), Space (or E) goes up, Ctrl (or C,
//! Q) down, Shift is faster; the arrow keys turn too. Esc gives the mouse
//! back at once (the pointer lock's own rule, `pointer_lock.rs`) and P or a
//! second Esc pauses the flight. On touch (`touch-look`) a move stick, a look
//! pad and Up and Down buttons. Everything is driven through the input
//! actions and params, so a headless test flies it with synthetic events.
//!
//! The kit or app that shows a scene calls [`install`] once, then each frame
//! [`engage`] (whether the fly camera owns the view now), optionally
//! [`frame_scene`] once the scene's bounds are known (the start view, used
//! only while nobody has flown yet), and [`camera`] for the pose. The pure
//! parts ([`Flyer::step`], [`frame`], [`FlyBounds`]) carry the rules and are
//! tested on their own.

use crate::camera::CameraPose;

// The pure parts (the pose, a step of flight, the bounds, the start view)
// are always compiled: they are small, and a build that doesn't call them
// carries none of them. The plugin (actions, params, systems, the page's
// flag) comes with the `fly` feature, and in this crate's own tests.
#[cfg(any(feature = "fly", test))]
mod run;
#[cfg(any(feature = "fly", test))]
pub use run::*;

/// The console line a page writes once the fly camera owns the view of a
/// loaded scene (`evani-fly {"mode":"free-fly","ready":true,...}`): the
/// headless proof Evani.App's checks wait for (docs/SCENES.md "Free-fly").
pub const READY_LINE: &str = "evani-fly";

/// The free-fly camera's pose state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flyer {
    pub pos: [f32; 3],
    /// Heading (degrees from +z towards +x).
    pub yaw: f32,
    /// Tilt up (degrees).
    pub pitch: f32,
    pub paused: bool,
    /// Someone has flown or turned it: the start view no longer follows the
    /// scene's bounds.
    pub moved: bool,
}

impl Flyer {
    /// Standing at `eye`, looking at `look`.
    pub fn looking(eye: [f32; 3], look: [f32; 3]) -> Self {
        let d = [look[0] - eye[0], look[1] - eye[1], look[2] - eye[2]];
        let flat = (d[0] * d[0] + d[2] * d[2]).sqrt();
        let yaw = if flat > 1e-4 { d[0].atan2(d[2]).to_degrees() } else { 180.0 };
        let pitch = d[1].atan2(flat.max(1e-4)).to_degrees().clamp(-85.0, 85.0);
        Self { pos: eye, yaw, pitch, paused: false, moved: false }
    }

    pub fn forward(&self) -> [f32; 3] {
        let (h, p) = (self.yaw.to_radians(), self.pitch.to_radians());
        [h.sin() * p.cos(), p.sin(), h.cos() * p.cos()]
    }

    /// One fixed step of flight: turn, move along the view, stay in `b`.
    pub fn step(&mut self, i: &FlyInput, t: &FlyTune, dt: f32, b: &FlyBounds) {
        if i.pause {
            self.paused = !self.paused;
        }
        if self.paused {
            return;
        }
        let (mdx, mdy) = if i.mouse_look { (i.aim_x, i.aim_y) } else { (0.0, 0.0) };
        let turn_x = i.look_x * t.rate * dt + mdx * t.sens;
        let turn_y = i.look_y * t.rate * dt + mdy * t.sens;
        let up = f32::from(u8::from(i.rise)) - f32::from(u8::from(i.sink));
        if turn_x != 0.0 || turn_y != 0.0 || i.move_x != 0.0 || i.move_y != 0.0 || up != 0.0 {
            self.moved = true;
        }
        self.yaw = (self.yaw - turn_x).rem_euclid(360.0);
        self.pitch = (self.pitch - turn_y).clamp(-85.0, 85.0);
        let fw = self.forward();
        let h = self.yaw.to_radians();
        let right = [-h.cos(), 0.0, h.sin()];
        let v = t.speed * if i.fast { t.fast } else { 1.0 } * dt;
        let ahead = -i.move_y;
        for (k, p) in self.pos.iter_mut().enumerate() {
            *p += (fw[k] * ahead + right[k] * i.move_x) * v + if k == 1 { up * v } else { 0.0 };
        }
        b.hold(&mut self.pos);
    }

    /// The pose this frame, with a vertical field of view of `fov_y_deg`.
    pub fn pose(&self, fov_y_deg: f32) -> CameraPose {
        let fw = self.forward();
        CameraPose { eye: self.pos, target: [self.pos[0] + fw[0], self.pos[1] + fw[1], self.pos[2] + fw[2]], up: [0.0, 1.0, 0.0], fov_y_deg }
    }
}

/// One step's input, read from the actions (or made by a test).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FlyInput {
    pub move_x: f32,
    pub move_y: f32,
    pub look_x: f32,
    pub look_y: f32,
    pub aim_x: f32,
    pub aim_y: f32,
    pub rise: bool,
    pub sink: bool,
    pub fast: bool,
    /// The mouse turns the view (the pointer lock is on, the button is held
    /// or a touch look pad drives it).
    pub mouse_look: bool,
    pub pause: bool,
}

/// The tunables' values this step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlyTune {
    /// Metres a second.
    pub speed: f32,
    /// Speed multiplier while Shift is held.
    pub fast: f32,
    /// Degrees a pixel of mouse (or look pad) movement.
    pub sens: f32,
    /// Degrees a second on the arrow keys.
    pub rate: f32,
}

impl Default for FlyTune {
    fn default() -> Self {
        Self { speed: 14.0, fast: 5.0, sens: 0.12, rate: 80.0 }
    }
}

/// Where the camera may fly: a cylinder round `centre` (x and z) of
/// `radius`, from `floor` up to `ceiling`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlyBounds {
    pub centre: [f32; 3],
    pub radius: f32,
    pub floor: f32,
    pub ceiling: f32,
}

impl FlyBounds {
    /// The bounds the community scenes always had: 3 km round the origin,
    /// 0.3 m to 1.5 km up.
    pub const OPEN: FlyBounds = FlyBounds { centre: [0.0; 3], radius: 3000.0, floor: 0.3, ceiling: 1500.0 };

    /// Bounds for a scene whose geometry spans `lo`..`hi`, holding the start
    /// view's `eye`: the scene and a wide margin round it, from just above
    /// its lowest point (never under the ground plane at 0 when it stands on
    /// it) to well over its top and the start view.
    pub fn for_scene(lo: [f32; 3], hi: [f32; 3], eye: [f32; 3]) -> Self {
        let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
        let rh = ((hi[0] - lo[0]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt() * 0.5;
        let de = ((eye[0] - c[0]).powi(2) + (eye[2] - c[2]).powi(2)).sqrt();
        let radius = (rh * 3.0).max(de * 1.5).max(200.0);
        let floor = lo[1].min(0.0) + 0.3;
        let ceiling = (hi[1] + rh * 2.0).max(eye[1] * 1.5).max(floor + 300.0);
        Self { centre: c, radius, floor, ceiling }
    }

    /// Whether `p` is inside (with a hair of slack).
    pub fn holds(&self, p: [f32; 3]) -> bool {
        let (dx, dz) = (p[0] - self.centre[0], p[2] - self.centre[2]);
        (dx * dx + dz * dz).sqrt() <= self.radius * 1.0001 && p[1] >= self.floor - 1e-3 && p[1] <= self.ceiling + 1e-3
    }

    /// Bring `p` back inside.
    pub fn hold(&self, p: &mut [f32; 3]) {
        let (dx, dz) = (p[0] - self.centre[0], p[2] - self.centre[2]);
        let d = (dx * dx + dz * dz).sqrt();
        if d > self.radius {
            p[0] = self.centre[0] + dx / d * self.radius;
            p[2] = self.centre[2] + dz / d * self.radius;
        }
        p[1] = p[1].clamp(self.floor, self.ceiling);
    }
}

/// The start view's heading round a scene (degrees from +z towards +x) and
/// its tilt down: a three-quarter view from above, as the server's own
/// overview of a landform.
pub const FRAME_YAW: f32 = 30.0;
pub const FRAME_PITCH: f32 = 30.0;

/// The start view of a scene spanning `lo`..`hi`: `(eye, look)`, looking at
/// its middle from [`FRAME_YAW`] and [`FRAME_PITCH`] above, just far enough
/// back that every corner of its box is in a picture of `fov_y_deg` high and
/// `aspect` wide (with a tenth of margin). Every corner lies in front of the
/// eye, so the eye is never inside the box (or the geometry in it).
pub fn frame(lo: [f32; 3], hi: [f32; 3], fov_y_deg: f32, aspect: f32) -> ([f32; 3], [f32; 3]) {
    let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
    let (h, p) = (FRAME_YAW.to_radians(), (-FRAME_PITCH).to_radians());
    // From the eye towards the middle.
    let fw = [-(h.sin() * p.cos()), p.sin(), -(h.cos() * p.cos())];
    let right = [-fw[2], 0.0, fw[0]];
    let rl = (right[0] * right[0] + right[2] * right[2]).sqrt().max(1e-6);
    let right = [right[0] / rl, 0.0, right[2] / rl];
    let up = [right[1] * fw[2] - right[2] * fw[1], right[2] * fw[0] - right[0] * fw[2], right[0] * fw[1] - right[1] * fw[0]];
    let ty = (fov_y_deg.clamp(5.0, 170.0) * 0.5).to_radians().tan() * 0.9;
    let tx = ty * aspect.clamp(0.2, 5.0);
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut d: f32 = 0.0;
    for k in 0..8 {
        let q = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }];
        let v = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
        let need = (dot(v, right).abs() / tx).max(dot(v, up).abs() / ty) - dot(v, fw);
        d = d.max(need);
    }
    // A hair more, so the nearest corner is never at the eye; and a floor for
    // a point-sized scene.
    let d = (d * 1.02).max(3.0);
    ([c[0] - fw[0] * d, c[1] - fw[1] * d, c[2] - fw[2] * d], c)
}

/// `evani-fly {"mode":"free-fly","ready":true,"character":false,"eye":[..],"yaw":..,"pitch":..}`.
pub fn ready_line(f: &Flyer) -> String {
    let r = |v: f32| (v * 100.0).round() / 100.0;
    format!(
        "{READY_LINE} {{\"mode\":\"free-fly\",\"ready\":true,\"character\":false,\"eye\":[{},{},{}],\"yaw\":{},\"pitch\":{}}}",
        r(f.pos[0]),
        r(f.pos[1]),
        r(f.pos[2]),
        r(f.yaw),
        r(f.pitch)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(lo: [f32; 3], hi: [f32; 3], p: [f32; 3]) -> bool {
        (0..3).all(|i| p[i] >= lo[i] && p[i] <= hi[i])
    }

    #[test]
    fn the_start_view_frames_every_size_of_scene_from_outside_it() {
        // A pebble, a house, a hill, a valley and a 6 km sea.
        let scenes: [([f32; 3], [f32; 3]); 5] = [
            ([-0.1, 0.0, -0.1], [0.1, 0.05, 0.1]),
            ([-6.0, 0.0, -5.0], [6.0, 9.0, 5.0]),
            ([-120.0, 0.0, -80.0], [120.0, 40.0, 80.0]),
            ([-400.0, -60.0, -900.0], [400.0, 120.0, 900.0]),
            ([-3000.0, -3.0, -3000.0], [3000.0, 1.0, 3000.0]),
        ];
        for (lo, hi) in scenes {
            for aspect in [0.5, 1.0, 16.0 / 9.0, 2.4] {
                let (eye, look) = frame(lo, hi, 50.0, aspect);
                assert!(!inside(lo, hi, eye), "{lo:?}..{hi:?}: the eye {eye:?} is inside the scene's box");
                let b = FlyBounds::for_scene(lo, hi, eye);
                assert!(b.holds(eye), "{lo:?}..{hi:?}: the eye {eye:?} is outside the fly bounds {b:?}");
                let f = Flyer::looking(eye, look);
                let fw = f.forward();
                let ty = (25.0f32).to_radians().tan();
                let tx = ty * aspect;
                let h = f.yaw.to_radians();
                let right = [-h.cos(), 0.0, h.sin()];
                let up = [right[1] * fw[2] - right[2] * fw[1], right[2] * fw[0] - right[0] * fw[2], right[0] * fw[1] - right[1] * fw[0]];
                for k in 0..8 {
                    let q = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }];
                    let v = [q[0] - eye[0], q[1] - eye[1], q[2] - eye[2]];
                    let z = v[0] * fw[0] + v[1] * fw[1] + v[2] * fw[2];
                    let x = v[0] * right[0] + v[2] * right[2];
                    let y = v[0] * up[0] + v[1] * up[1] + v[2] * up[2];
                    assert!(z > 0.0 && x.abs() <= tx * z * 1.001 && y.abs() <= ty * z * 1.001, "{lo:?}..{hi:?} at {aspect}: corner {q:?} is out of the picture");
                }
            }
        }
    }

    #[test]
    fn wasd_moves_along_the_view_and_the_mouse_turns_it() {
        let b = FlyBounds::OPEN;
        let t = FlyTune::default();
        let mut f = Flyer::looking([0.0, 10.0, 50.0], [0.0, 10.0, 0.0]);
        let before = f;
        // W: forward is -z here.
        for _ in 0..60 {
            f.step(&FlyInput { move_y: -1.0, ..FlyInput::default() }, &t, 1.0 / 60.0, &b);
        }
        assert!((f.pos[2] - (50.0 - 14.0)).abs() < 0.01 && f.moved, "{f:?}");
        // Space up, Ctrl down, Shift faster.
        let y = f.pos[1];
        f.step(&FlyInput { rise: true, fast: true, ..FlyInput::default() }, &t, 1.0, &b);
        assert!((f.pos[1] - (y + 70.0)).abs() < 0.01, "{f:?}");
        f.step(&FlyInput { sink: true, ..FlyInput::default() }, &t, 1.0, &b);
        assert!((f.pos[1] - (y + 56.0)).abs() < 0.01, "{f:?}");
        // The mouse turns only while it looks (locked or held).
        let yaw = f.yaw;
        f.step(&FlyInput { aim_x: 100.0, ..FlyInput::default() }, &t, 1.0 / 60.0, &b);
        assert_eq!(f.yaw, yaw, "an unlocked, unheld mouse doesn't turn the view");
        f.step(&FlyInput { aim_x: 100.0, aim_y: -50.0, mouse_look: true, ..FlyInput::default() }, &t, 1.0 / 60.0, &b);
        assert!((f.yaw - (yaw - 12.0).rem_euclid(360.0)).abs() < 1e-3 && (f.pitch - before.pitch - 6.0).abs() < 1e-3, "{f:?}");
        // Pause holds it; a second press lets it fly again.
        f.step(&FlyInput { pause: true, ..FlyInput::default() }, &t, 1.0, &b);
        let held = f.pos;
        f.step(&FlyInput { move_y: -1.0, ..FlyInput::default() }, &t, 1.0, &b);
        assert_eq!(f.pos, held);
        f.step(&FlyInput { pause: true, move_y: -1.0, ..FlyInput::default() }, &t, 1.0, &b);
        assert_ne!(f.pos, held);
    }

    #[test]
    fn the_camera_stays_in_its_bounds_with_no_ground_or_collision_otherwise() {
        let b = FlyBounds { centre: [100.0, 0.0, 0.0], radius: 50.0, floor: 0.3, ceiling: 40.0 };
        let mut f = Flyer::looking([100.0, 5.0, 0.0], [100.0, 5.0, -10.0]);
        let t = FlyTune { speed: 100.0, ..FlyTune::default() };
        for _ in 0..10 {
            f.step(&FlyInput { move_y: -1.0, sink: true, ..FlyInput::default() }, &t, 1.0, &b);
            assert!(b.holds(f.pos), "{f:?}");
        }
        assert!((f.pos[1] - 0.3).abs() < 1e-4 && (f.pos[2] + 50.0).abs() < 1e-3, "{f:?}");
        for _ in 0..10 {
            f.step(&FlyInput { rise: true, ..FlyInput::default() }, &t, 1.0, &b);
        }
        assert_eq!(f.pos[1], 40.0);
    }

    #[test]
    fn the_far_plane_reaches_the_whole_scene_and_the_ready_line_says_free_fly() {
        assert_eq!(far_for(6000.0, [0.0; 3], None), 6000.0);
        assert!(far_for(6000.0, [0.0, 0.0, 9000.0], Some(([0.0; 3], 4000.0))) >= 13000.0);
        assert_eq!(far_for(6000.0, [0.0, 0.0, 1e6], Some(([0.0; 3], 4000.0))), 100_000.0);
        let line = ready_line(&Flyer::looking([1.0, 2.0, 3.0], [0.0; 3]));
        assert!(line.starts_with("evani-fly {\"mode\":\"free-fly\",\"ready\":true,\"character\":false,\"eye\":[1,2,3]"), "{line}");
    }
}
