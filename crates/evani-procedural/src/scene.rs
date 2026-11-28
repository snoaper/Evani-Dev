//! Where a game puts CPU assets: the [`ProcScene`] resource. Each frame
//! [`crate::ProcModule`] draws every placement whose asset is switched on,
//! regenerating an asset's mesh only when its params, seed or style change.

use crate::style::REALISM;

/// One placed asset.
#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    /// The asset's feature (`terrain-rolling-hills`).
    pub feature: String,
    /// Where its base sits (m).
    pub position: [f32; 3],
    /// Turn about y (radians).
    pub yaw: f32,
    /// Uniform scale over the asset's own size.
    pub scale: f32,
    /// The way the asset's own up (+y) points once placed (a unit vector;
    /// `[0, 1, 0]`, the default, stands it level). A sheet laid on sloping
    /// ground takes the ground's normal here; the turn about y comes first.
    pub normal: [f32; 3],
    /// A tilt applied after the turn and the lie on `normal`, as a unit
    /// quaternion `[x, y, z, w]` (`[0, 0, 0, 1]`, the default: level). A
    /// sheet laid on sloping ground may take the ground's tilt here instead.
    pub tilt: [f32; 4],
}

/// Level: the asset's up stays up.
pub const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// No tilt.
pub const LEVEL: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

impl Placement {
    /// The whole rotation as a unit quaternion `[x, y, z, w]`: the turn
    /// (`yaw` about y), then the shortest tilt that takes up (+y) to
    /// `normal`, then `tilt`.
    pub fn rotation(&self) -> [f32; 4] {
        let laid = self.laid();
        if self.tilt == LEVEL {
            return laid;
        }
        mul(self.tilt, laid)
    }

    /// The turn, then the lie on `normal`.
    fn laid(&self) -> [f32; 4] {
        let (sy, cy) = (self.yaw * 0.5).sin_cos();
        let turn = [0.0, sy, 0.0, cy];
        let [nx, ny, nz] = self.normal;
        let len = (nx * nx + ny * ny + nz * nz).sqrt();
        if len.is_nan() || len < 1e-6 || ny / len > 1.0 - 1e-7 {
            return turn;
        }
        // The half-angle quaternion from up to n through their bisector
        // (stable for any tilt short of straight down): (up x b, up . b).
        let h = [nx / len, ny / len + 1.0, nz / len];
        let hl = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt();
        if hl < 1e-6 {
            // Straight down: half a turn about x.
            return mul([1.0, 0.0, 0.0, 0.0], turn);
        }
        let b = [h[0] / hl, h[1] / hl, h[2] / hl];
        mul([b[2], 0.0, -b[0], b[1]], turn)
    }
}

/// The quaternion product `a * b` (b first, then a).
fn mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

/// The placed CPU assets and the art style they are made in.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcScene {
    pub placements: Vec<Placement>,
    /// The style every placement is generated in (`WK01`..`WK24`).
    pub style: String,
}

impl Default for ProcScene {
    fn default() -> Self {
        Self { placements: Vec::new(), style: REALISM.to_string() }
    }
}

impl ProcScene {
    /// Place `feature` with its base at `position`; returns its index.
    pub fn place(&mut self, feature: &str, position: [f32; 3]) -> usize {
        self.placements.push(Placement { feature: feature.to_string(), position, yaw: 0.0, scale: 1.0, normal: UP, tilt: LEVEL });
        self.placements.len() - 1
    }

    pub fn clear(&mut self) {
        self.placements.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// v turned by the unit quaternion q.
    fn rot(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
        let c = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let t = c([q[0], q[1], q[2]], v).map(|x| 2.0 * x);
        let u = c([q[0], q[1], q[2]], t);
        [v[0] + q[3] * t[0] + u[0], v[1] + q[3] * t[1] + u[1], v[2] + q[3] * t[2] + u[2]]
    }

    fn near(a: [f32; 3], b: [f32; 3], tol: f32) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < tol)
    }

    /// Level, a placement turns about y only; laid on a slope, its up is the
    /// slope's normal and its own +z, turned by the yaw, keeps its heading in
    /// plan (only tipped up or down the slope).
    #[test]
    fn a_placement_lies_on_its_normal_after_its_turn() {
        let mut s = ProcScene::default();
        let k = s.place("x", [0.0; 3]);
        let p = &mut s.placements[k];
        p.yaw = 0.7;
        assert!(near(rot(p.rotation(), [0.0, 0.0, 1.0]), [0.7f32.sin(), 0.0, 0.7f32.cos()], 1e-5));
        let l = (0.05f32 * 0.05 + 1.0).sqrt();
        p.normal = [0.05 / l, 1.0 / l, 0.0];
        let q = p.rotation();
        assert!(near(rot(q, [0.0, 1.0, 0.0]), p.normal, 1e-5), "{:?}", rot(q, [0.0, 1.0, 0.0]));
        let f = rot(q, [0.0, 0.0, 1.0]);
        let plan = (f[0] * f[0] + f[2] * f[2]).sqrt();
        assert!(near([f[0] / plan, 0.0, f[2] / plan], [0.7f32.sin(), 0.0, 0.7f32.cos()], 2e-3), "{f:?}");
        assert!((q.iter().map(|x| x * x).sum::<f32>().sqrt() - 1.0).abs() < 1e-5);
    }

    /// Level, the rotation is the plain turn about y; tilted, the turn comes
    /// first and the tilt after it.
    #[test]
    fn the_tilt_comes_after_the_turn() {
        let mut s = ProcScene::default();
        let k = s.place("x", [0.0; 3]);
        let p = &mut s.placements[k];
        p.yaw = 0.7;
        let r = rot(p.rotation(), [0.0, 0.0, 1.0]);
        assert!((r[0] - 0.7f32.sin()).abs() < 1e-5 && r[1].abs() < 1e-5 && (r[2] - 0.7f32.cos()).abs() < 1e-5, "{r:?}");
        // A tilt of 0.2 rad about x after it.
        let h = 0.1f32;
        p.tilt = [h.sin(), 0.0, 0.0, h.cos()];
        let turn = [0.0, 0.35f32.sin(), 0.0, 0.35f32.cos()];
        for v in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.3, 1.0, -0.5]] {
            let want = rot(p.tilt, rot(turn, v));
            let got = rot(p.rotation(), v);
            assert!((0..3).all(|i| (want[i] - got[i]).abs() < 1e-5), "{want:?} {got:?}");
        }
    }

    /// Both at once: the lie on the normal comes before the tilt.
    #[test]
    fn the_tilt_comes_after_the_lie_on_the_normal() {
        let mut s = ProcScene::default();
        let k = s.place("x", [0.0; 3]);
        let p = &mut s.placements[k];
        p.yaw = 0.4;
        let l = (0.1f32 * 0.1 + 1.0).sqrt();
        p.normal = [0.0, 1.0 / l, 0.1 / l];
        let laid = p.rotation();
        let h = 0.15f32;
        p.tilt = [0.0, 0.0, h.sin(), h.cos()];
        for v in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.3, 1.0, -0.5]] {
            let want = rot(p.tilt, rot(laid, v));
            let got = rot(p.rotation(), v);
            assert!(near(want, got, 1e-5), "{want:?} {got:?}");
        }
    }
}
