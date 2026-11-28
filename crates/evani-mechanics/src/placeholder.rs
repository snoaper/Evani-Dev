//! The placeholders: a very simple biped, a box-and-wheels vehicle, a plane,
//! a submarine, a boat, a spaceship and a hover craft, built from the
//! renderer's own primitives in neutral greys. They show where the player is, which way it faces and what it is
//! doing, and nothing more: a game swaps them for its own models.
//!
//! The biped is clearly not a person: a capsule-like torso, a ball head with
//! a dark visor bar (the front), and box arms and legs that swing as it
//! walks.

use evani_physics::bodies::{Quat, V3};
use evani_render::math::{quat_axis_angle, quat_mul};
use evani_render::{MeshId, MeshInstance, RenderWorld};

use crate::zone::{BODY, MARK, Paint};

/// `v` turned by the unit quaternion `q`.
pub fn rotate(q: Quat, v: V3) -> V3 {
    let u = [q[0], q[1], q[2]];
    let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let t = cross(u, v);
    let t = [t[0] * 2.0, t[1] * 2.0, t[2] * 2.0];
    let c = cross(u, t);
    [v[0] + q[3] * t[0] + c[0], v[1] + q[3] * t[1] + c[1], v[2] + q[3] * t[2] + c[2]]
}

/// Where a placeholder stands and how it is turned; its parts are placed in
/// its own space (x to its left, y up, z forward).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub pos: V3,
    pub rot: Quat,
}

impl Frame {
    /// Standing at `pos`, facing heading `yaw`.
    pub fn facing(pos: V3, yaw: f32) -> Self {
        Self { pos, rot: quat_axis_angle([0.0, 1.0, 0.0], yaw) }
    }

    /// The same, tipped nose-up by `pitch` and leaning by `roll` (radians).
    pub fn tilted(pos: V3, yaw: f32, pitch: f32, roll: f32) -> Self {
        let q = quat_mul(quat_axis_angle([0.0, 1.0, 0.0], yaw), quat_mul(quat_axis_angle([1.0, 0.0, 0.0], -pitch), quat_axis_angle([0.0, 0.0, 1.0], roll)));
        Self { pos, rot: q }
    }

    /// A point of its own space in the world.
    pub fn point(&self, local: V3) -> V3 {
        let r = rotate(self.rot, local);
        [self.pos[0] + r[0], self.pos[1] + r[1], self.pos[2] + r[2]]
    }

    /// Draw one part: `mesh` at `at`, turned by `turn` (in its own space) and
    /// sized `size`, in grey `grey`.
    #[allow(clippy::too_many_arguments)] // one flat call per primitive reads best where the placeholders are listed
    pub fn part(&self, rw: &mut RenderWorld, paint: &Paint, mesh: MeshId, at: V3, turn: Quat, size: V3, grey: f32) {
        let mut m = MeshInstance::new(mesh, self.point(at));
        m.rotation = quat_mul(self.rot, turn);
        m.scale = size;
        m.material = paint.material;
        m.color = paint.grey(grey);
        rw.draw_mesh(m);
    }
}

const NO_TURN: Quat = [0.0, 0.0, 0.0, 1.0];

/// The biped at `feet` facing `yaw`. `stride` is the distance walked (its
/// limbs swing by it), `speed` its speed along the ground, `air` whether it
/// is off the ground (arms up a little).
pub fn biped(rw: &mut RenderWorld, paint: &Paint, feet: V3, yaw: f32, stride: f32, speed: f32, air: bool) {
    biped_on(rw, paint, feet, yaw, stride, speed, air, 0.0);
}

/// [`biped`] over a floor that is not the ground (a block's top): its shadow
/// is drawn at height `floor`.
#[allow(clippy::too_many_arguments)] // the biped's pose, flat, as `biped` takes it
pub fn biped_on(rw: &mut RenderWorld, paint: &Paint, feet: V3, yaw: f32, stride: f32, speed: f32, air: bool, floor: f32) {
    biped_in(rw, paint, &Frame::facing(feet, yaw), stride, speed, air);
    rw.draw_blob([feet[0], floor, feet[2]], 0.45);
}

/// The biped sliding along the ground at `feet`: laid back, feet first, so
/// all of it is under a metre high.
pub fn biped_sliding(rw: &mut RenderWorld, paint: &Paint, feet: V3, yaw: f32) {
    biped_in(rw, paint, &Frame::tilted([feet[0], feet[1] + 0.2, feet[2]], yaw, 1.15, 0.0), 0.0, 0.0, true);
    rw.draw_blob([feet[0], feet[1], feet[2]], 0.7);
}

/// The biped's parts in the frame `f` (its feet at the frame's origin).
fn biped_in(rw: &mut RenderWorld, paint: &Paint, f: &Frame, stride: f32, speed: f32, air: bool) {
    // Torso and head.
    f.part(rw, paint, MeshId::CYLINDER, [0.0, 1.05, 0.0], NO_TURN, [0.46, 0.66, 0.32], BODY);
    f.part(rw, paint, MeshId::SPHERE, [0.0, 1.58, 0.0], NO_TURN, [0.36, 0.36, 0.36], BODY);
    // The visor bar: which way it faces.
    f.part(rw, paint, MeshId::CUBE, [0.0, 1.6, 0.16], NO_TURN, [0.24, 0.07, 0.08], MARK);
    // Limbs swing with the stride, more the faster it goes.
    let swing = (stride * 3.2).sin() * (speed / 7.0).clamp(0.0, 1.0) * 0.8;
    let limb = |rw: &mut RenderWorld, pivot: V3, len: f32, thick: f32, angle: f32| {
        let turn = quat_axis_angle([1.0, 0.0, 0.0], angle);
        let mid = rotate(turn, [0.0, -len * 0.5, 0.0]);
        f.part(rw, paint, MeshId::CUBE, [pivot[0] + mid[0], pivot[1] + mid[1], pivot[2] + mid[2]], turn, [thick, len, thick], BODY * 0.85);
    };
    let lift = if air { -0.5 } else { 0.0 };
    limb(rw, [0.3, 1.32, 0.0], 0.58, 0.11, swing + lift);
    limb(rw, [-0.3, 1.32, 0.0], 0.58, 0.11, -swing + lift);
    limb(rw, [0.12, 0.74, 0.0], 0.74, 0.14, -swing);
    limb(rw, [-0.12, 0.74, 0.0], 0.74, 0.14, swing);
}

/// The vehicle's size (m): half its width, its wheelbase, its wheels' radius.
pub const CAR_HALF_WIDTH: f32 = 0.85;
pub const CAR_WHEELBASE: f32 = 2.4;
pub const CAR_WHEEL_R: f32 = 0.36;

/// The vehicle: a box body with a cabin, a dark bar across the nose and four
/// wheels. `pos` is the point on the ground under its middle; `steer` turns
/// the front wheels (radians, right is positive).
pub fn vehicle(rw: &mut RenderWorld, paint: &Paint, pos: V3, yaw: f32, pitch: f32, steer: f32) {
    let f = Frame::tilted(pos, yaw, pitch, 0.0);
    f.part(rw, paint, MeshId::BEVEL_CUBE, [0.0, 0.62, 0.0], NO_TURN, [1.6, 0.5, 3.7], BODY);
    f.part(rw, paint, MeshId::BEVEL_CUBE, [0.0, 1.08, -0.25], NO_TURN, [1.4, 0.46, 1.7], BODY * 0.9);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.66, 1.84], NO_TURN, [1.3, 0.14, 0.06], MARK);
    // Wheels: a cylinder lies along y, so each is turned onto its side.
    let side = quat_axis_angle([0.0, 0.0, 1.0], core::f32::consts::FRAC_PI_2);
    for (x, z, front) in [(1.0, 1.0, true), (-1.0, 1.0, true), (1.0, -1.0, false), (-1.0, -1.0, false)] {
        let turn = if front { quat_mul(quat_axis_angle([0.0, 1.0, 0.0], -steer), side) } else { side };
        f.part(rw, paint, MeshId::CYLINDER, [x * CAR_HALF_WIDTH, CAR_WHEEL_R, z * CAR_WHEELBASE * 0.5], turn, [CAR_WHEEL_R * 2.0, 0.26, CAR_WHEEL_R * 2.0], MARK * 2.0);
    }
    rw.draw_blob_cast([pos[0], 0.0, pos[2]], 2.0, 1.2);
}

/// The plane's size (m): from its middle out to a wing tip.
pub const PLANE_HALF_SPAN: f32 = 3.2;

/// The plane: a tube body with a dark nose, a canopy, wings, a tail and
/// three wheels. `f` is its middle and how it is turned (nose up, banked).
pub fn plane(rw: &mut RenderWorld, paint: &Paint, f: &Frame) {
    // A cylinder lies along y: turned to lie along the body.
    let along = quat_axis_angle([1.0, 0.0, 0.0], core::f32::consts::FRAC_PI_2);
    let side = quat_axis_angle([0.0, 0.0, 1.0], core::f32::consts::FRAC_PI_2);
    f.part(rw, paint, MeshId::CYLINDER, [0.0, 0.0, 0.0], along, [0.9, 5.0, 0.9], BODY);
    f.part(rw, paint, MeshId::CONE, [0.0, 0.0, 2.85], along, [0.8, 0.7, 0.8], MARK);
    f.part(rw, paint, MeshId::SPHERE, [0.0, 0.42, 0.7], NO_TURN, [0.6, 0.5, 1.3], BODY * 0.9);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.1, 0.3], NO_TURN, [PLANE_HALF_SPAN * 2.0, 0.1, 1.2], BODY);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.1, -2.2], NO_TURN, [2.4, 0.08, 0.7], BODY);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.55, -2.2], NO_TURN, [0.1, 0.9, 0.8], BODY * 0.9);
    for (x, y, z, r) in [(1.0, -0.75, 0.4, 0.35), (-1.0, -0.75, 0.4, 0.35), (0.0, -0.6, -2.2, 0.2)] {
        f.part(rw, paint, MeshId::CYLINDER, [x, y, z], side, [r * 2.0, 0.2, r * 2.0], MARK * 2.0);
    }
}

/// The submarine's drawn hull (m): half its length and half its beam. Its
/// collision spheres (`submersible::HULL`) are fitted to these.
pub const SUB_HALF_LENGTH: f32 = 2.3;
pub const SUB_HALF_BEAM: f32 = 0.75;
/// The drawn tower: its middle in the submarine's own space, and its size (m).
pub const SUB_TOWER_AT: V3 = [0.0, 0.9, 0.4];
pub const SUB_TOWER_SIZE: V3 = [0.5, 0.8, 1.1];

/// The submarine: a long round hull with a dark bow, a tower, planes, a
/// rudder fin and a propeller disc. `f` is its middle and how it is turned.
pub fn submarine(rw: &mut RenderWorld, paint: &Paint, f: &Frame) {
    let along = quat_axis_angle([1.0, 0.0, 0.0], core::f32::consts::FRAC_PI_2);
    f.part(rw, paint, MeshId::SPHERE, [0.0, 0.0, 0.0], NO_TURN, [SUB_HALF_BEAM * 2.0, SUB_HALF_BEAM * 2.0, SUB_HALF_LENGTH * 2.0], BODY);
    f.part(rw, paint, MeshId::SPHERE, [0.0, 0.0, 2.05], NO_TURN, [0.7, 0.7, 0.6], MARK);
    f.part(rw, paint, MeshId::BEVEL_CUBE, SUB_TOWER_AT, NO_TURN, SUB_TOWER_SIZE, BODY * 0.9);
    f.part(rw, paint, MeshId::CUBE, [0.0, 1.5, 0.55], NO_TURN, [0.08, 0.5, 0.08], MARK * 2.0);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.0, 1.3], NO_TURN, [2.2, 0.08, 0.5], BODY * 0.9);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.0, -1.9], NO_TURN, [1.8, 0.08, 0.5], BODY * 0.9);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.0, -1.9], NO_TURN, [0.08, 1.3, 0.5], BODY * 0.9);
    f.part(rw, paint, MeshId::CYLINDER, [0.0, 0.0, -2.35], along, [0.7, 0.08, 0.7], MARK * 2.0);
}

/// The boat: an open hull with a dark pointed bow, a small cabin with a
/// windscreen bar, a mast, a rail down each side and a motor at the stern.
/// `f` is the middle of its waterline and how it is turned.
pub fn boat(rw: &mut RenderWorld, paint: &Paint, f: &Frame) {
    let along = quat_axis_angle([1.0, 0.0, 0.0], core::f32::consts::FRAC_PI_2);
    f.part(rw, paint, MeshId::BEVEL_CUBE, [0.0, 0.1, -0.1], NO_TURN, [1.5, 0.6, 3.4], BODY);
    f.part(rw, paint, MeshId::CONE, [0.0, 0.1, 2.05], along, [1.4, 1.0, 0.6], MARK);
    f.part(rw, paint, MeshId::BEVEL_CUBE, [0.0, 0.65, -0.5], NO_TURN, [0.9, 0.5, 1.1], BODY * 0.9);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.75, 0.08], NO_TURN, [0.8, 0.2, 0.06], MARK);
    f.part(rw, paint, MeshId::CUBE, [0.0, 1.4, -0.5], NO_TURN, [0.07, 1.0, 0.07], MARK * 2.0);
    for x in [0.72, -0.72] {
        f.part(rw, paint, MeshId::CUBE, [x, 0.45, -0.1], NO_TURN, [0.08, 0.12, 3.2], BODY * 0.85);
    }
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.1, -1.95], NO_TURN, [0.3, 0.7, 0.3], MARK * 2.0);
}

/// The spaceship: a tube body with a dark nose cone, a canopy, a wing, a fin
/// at each wing tip and two engines. `f` is its middle and how it is turned.
pub fn ship(rw: &mut RenderWorld, paint: &Paint, f: &Frame) {
    let along = quat_axis_angle([1.0, 0.0, 0.0], core::f32::consts::FRAC_PI_2);
    f.part(rw, paint, MeshId::CYLINDER, [0.0, 0.0, 0.0], along, [1.0, 3.6, 0.8], BODY);
    f.part(rw, paint, MeshId::CONE, [0.0, 0.0, 2.3], along, [0.9, 1.0, 0.7], MARK);
    f.part(rw, paint, MeshId::SPHERE, [0.0, 0.35, 0.6], NO_TURN, [0.6, 0.45, 1.1], BODY * 0.9);
    f.part(rw, paint, MeshId::CUBE, [0.0, -0.05, -0.6], NO_TURN, [3.6, 0.1, 1.3], BODY);
    for x in [1.8, -1.8] {
        f.part(rw, paint, MeshId::CUBE, [x, 0.3, -0.9], NO_TURN, [0.08, 0.7, 0.9], BODY * 0.9);
    }
    for x in [0.55, -0.55] {
        f.part(rw, paint, MeshId::CYLINDER, [x, 0.0, -1.9], along, [0.5, 0.5, 0.5], MARK * 2.0);
    }
}

/// The hover craft: a flat body with a cabin and a dark bar across the nose,
/// a pod down each side, a dark lift fan under each end and a tail fin. `f`
/// is its middle and how it is turned; its shadow falls on height `floor`.
pub fn hover_craft(rw: &mut RenderWorld, paint: &Paint, f: &Frame, floor: f32) {
    let along = quat_axis_angle([1.0, 0.0, 0.0], core::f32::consts::FRAC_PI_2);
    f.part(rw, paint, MeshId::BEVEL_CUBE, [0.0, 0.1, 0.0], NO_TURN, [1.7, 0.4, 3.4], BODY);
    f.part(rw, paint, MeshId::BEVEL_CUBE, [0.0, 0.5, -0.2], NO_TURN, [1.1, 0.4, 1.4], BODY * 0.9);
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.15, 1.72], NO_TURN, [1.4, 0.14, 0.06], MARK);
    for x in [1.0, -1.0] {
        f.part(rw, paint, MeshId::CYLINDER, [x, -0.05, 0.0], along, [0.5, 3.0, 0.5], BODY * 0.85);
    }
    for z in [1.1, -1.1] {
        f.part(rw, paint, MeshId::CYLINDER, [0.0, -0.22, z], NO_TURN, [1.1, 0.08, 1.1], MARK * 2.0);
    }
    f.part(rw, paint, MeshId::CUBE, [0.0, 0.75, -1.5], NO_TURN, [0.08, 0.5, 0.7], BODY * 0.9);
    rw.draw_blob_cast([f.pos[0], floor, f.pos[2]], 2.0, (f.pos[1] - floor).max(0.2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_puts_forward_along_its_heading() {
        let f = Frame::facing([1.0, 0.0, 2.0], core::f32::consts::FRAC_PI_2);
        // Heading a quarter turn left: its own forward (+z) is the world's +x.
        let p = f.point([0.0, 0.0, 1.0]);
        assert!((p[0] - 2.0).abs() < 1e-5 && (p[2] - 2.0).abs() < 1e-5, "{p:?}");
        // Nose up: forward gains height.
        let t = Frame::tilted([0.0; 3], 0.0, 0.3, 0.0);
        assert!(t.point([0.0, 0.0, 1.0])[1] > 0.25);
    }

    #[test]
    fn the_placeholders_are_a_handful_of_primitives() {
        let look = evani_core::plugin::LookData::default();
        let paint = Paint::new(&look);
        let mut rw = RenderWorld::default();
        biped(&mut rw, &paint, [0.0; 3], 0.0, 1.0, 4.0, false);
        assert_eq!(rw.meshes.len(), 7);
        rw.clear();
        vehicle(&mut rw, &paint, [0.0; 3], 0.0, 0.0, 0.2);
        assert_eq!(rw.meshes.len(), 7);
        rw.clear();
        plane(&mut rw, &paint, &Frame::tilted([0.0, 5.0, 0.0], 0.3, 0.1, 0.4));
        assert_eq!(rw.meshes.len(), 9);
        rw.clear();
        submarine(&mut rw, &paint, &Frame::facing([0.0, 3.0, 0.0], 0.0));
        assert_eq!(rw.meshes.len(), 8);
        rw.clear();
        boat(&mut rw, &paint, &Frame::tilted([0.0, 6.0, 0.0], 0.0, 0.1, 0.1));
        assert_eq!(rw.meshes.len(), 8);
        rw.clear();
        ship(&mut rw, &paint, &Frame::facing([0.0, 20.0, 0.0], 0.0));
        assert_eq!(rw.meshes.len(), 8);
        rw.clear();
        hover_craft(&mut rw, &paint, &Frame::facing([0.0, 0.7, 0.0], 0.0), 0.0);
        assert_eq!(rw.meshes.len(), 8);
        // Sliding, the biped is the same seven parts, all under a metre high.
        rw.clear();
        biped_sliding(&mut rw, &paint, [0.0; 3], 0.0);
        assert_eq!(rw.meshes.len(), 7);
        assert!(rw.meshes.iter().all(|m| m.position[1] < 1.0), "{:?}", rw.meshes.iter().map(|m| m.position[1]).collect::<Vec<_>>());
    }
}
