//! Road furniture follows surveyed verge contours. The solid base, visible
//! anchors and the render batch are derived from the same resident tile.
use super::{Grid, MeshId, MeshInstance, P, Parts, survey};
use evani_render::math::quat_axis_angle;
use evani_world_engram::style::{Role as R, transform};
use std::f32::consts::{FRAC_PI_2, PI};

struct Post {
    x: f64,
    z: f64,
    base: f32,
    height: f32,
    radius: f32,
}
#[derive(Default)]
pub(super) struct Fixtures {
    posts: Vec<Post>,
    parts: Parts,
}

impl Fixtures {
    pub fn grow(grid: &Grid) -> Self {
        let mut list = Self::default();
        for axis in 0..2 {
            // Leave a full turning circle between bases, including on the inside of a bend.
            for i in (4..64).step_by(16) {
                for j in 2..62 {
                    let node = |a, b| {
                        if axis == 0 {
                            grid.node(a, b)
                        } else {
                            grid.node(b, a)
                        }
                    };
                    let a = node(i, j);
                    let b = node(i, j + 1);
                    if (a.road < 1.37) == (b.road < 1.37)
                        || a.path.min(b.path).min(a.pavement).min(b.pavement) < 1.25
                    {
                        continue;
                    }
                    let d = b.road - a.road;
                    let side = (node(i + 1, j).road - node(i - 1, j).road) * 0.5;
                    if d.abs() < 0.65 || side.abs() >= d.abs() {
                        continue;
                    }
                    let sign = d.signum();
                    let across = j as f32 + (1.37 - a.road) / d;
                    let mut u = i as f32;
                    let mut v = across;
                    if grid.blocks {
                        u += 0.25;
                        v = (v * 2.).floor() * 0.5 + 0.25;
                    }
                    let (x, z) = if axis == 0 { (u, v) } else { (v, u) };
                    let (wx, wz) = (grid.local[0] + x as f64, grid.local[1] + z as f64);
                    if survey::margin(wx, wz) < 10.
                        || grid.road_distance(wx, wz) < 0.80
                        || grid.plots.iter().any(|q| {
                            (q.site.x - wx).hypot(q.site.z - wz) < f64::from(q.site.radius) + 1.4
                        })
                        || list.posts.iter().any(|p| (p.x - wx).hypot(p.z - wz) < 4.)
                    {
                        continue;
                    }
                    let y = grid.surface(wx, wz);
                    if [(-0.3, 0.), (0.3, 0.), (0., -0.3), (0., 0.3)]
                        .iter()
                        .any(|&(dx, dz)| (grid.surface(wx + dx, wz + dz) - y).abs() > 0.29)
                    {
                        continue;
                    }
                    let station = (i / 16 + if sign < 0. { 1 } else { 0 }) % 4;
                    let start = list.parts.len();
                    let Some((height, radius)) = furnish(&mut list.parts, &grid.style, station)
                    else {
                        continue;
                    };
                    let alpha = if grid.blocks { 0. } else { (side / d).atan() };
                    let rot = if axis == 0 { alpha } else { FRAC_PI_2 - alpha };
                    let yaw = rot + if sign > 0. { 0. } else { PI };
                    transform(&mut list.parts[start..], [x, y, z], yaw, 1.);
                    list.posts.push(Post {
                        x: wx,
                        z: wz,
                        base: y,
                        height,
                        radius,
                    });
                }
            }
        }
        list
    }
    pub fn blocks(&self, x: f64, y: f32, z: f64, pad: f32) -> bool {
        self.posts.iter().any(|p| {
            y < p.base + p.height
                && y + 1.65 > p.base - 0.16
                && (x - p.x).hypot(z - p.z) < f64::from(pad + p.radius)
        })
    }
    pub fn draw(&self, out: &mut Parts, origin: P) {
        out.extend(self.parts.iter().copied().map(|mut part| {
            part.position[0] += origin[0];
            part.position[2] += origin[2];
            part
        }));
    }
}

fn piece(parts: &mut Parts, mesh: MeshId, material: u32, position: P, scale: P, tint: P) {
    parts.push(MeshInstance {
        material,
        scale,
        color: [tint[0], tint[1], tint[2], 1.],
        ..MeshInstance::new(mesh, position)
    });
}

fn furnish(out: &mut Parts, style: &str, station: usize) -> Option<(f32, f32)> {
    let white = [1.; 3];
    let cube = MeshId::CUBE;
    let round = MeshId::BEVEL_CUBE;
    let ball = MeshId::SPHERE;
    let pole = MeshId::CYLINDER;
    match style {
        "WK01" => {
            // Enamel bollard with inset red bands, gold cap and a winged crest.
            for (id, m, h, d) in [
                (round, 9, 0.07, [0.65, 0.37, 0.65]),
                (pole, 0, 0.57, [0.415, 0.85, 0.415]),
                (pole, 1, 0.81, [0.432, 0.28, 0.432]),
                (pole, 11, 1.005, [0.49, 0.11, 0.49]),
                (ball, 1, 1.096, [0.47, 0.25, 0.47]),
            ] {
                piece(out, id, m, [0., h, 0.], d, white);
            }
            if station != 0 {
                return Some((1.22, 0.29));
            }
            piece(out, pole, 5, [0., 1.62, 0.], [0.12, 1., 0.12], white);
            piece(out, round, 0, [0., 2.11, 0.], [0.18, 0.84, 0.84], white);
            for side in [-1., 1.] {
                for s in [-1., 1.] {
                    piece(
                        out,
                        round,
                        1,
                        [side * 0.095, 2.11 + 0.128 * s, 0.],
                        [0.048, 0.163, 0.43],
                        white,
                    );
                    if let Some(p) = out.last_mut() {
                        p.rotation = quat_axis_angle([1., 0., 0.], s * 0.75);
                    }
                }
            }
            Some((2.55, 0.36))
        }
        "WK08" => {
            // Cut stone plinths with four timber corner posts around the lantern.
            for (role, h, span) in [
                (R::Rock, 0., [0.75, 0.5, 0.75]),
                (R::Rock, 0.46875, [0.5, 0.4375, 0.5]),
                (R::Wood, 0.75, [0.625, 0.125, 0.625]),
                (R::Glow, 1., [0.375, 0.375, 0.375]),
                (R::Wood, 1.25, [0.625, 0.125, 0.625]),
                (R::Roof, 1.375, [0.375, 0.125, 0.375]),
            ] {
                piece(out, cube, role as u32, [0., h, 0.], span, white);
            }
            for dx in [-0.21875, 0.21875] {
                for dz in [-0.21875, 0.21875] {
                    piece(
                        out,
                        cube,
                        R::Wood as u32,
                        [dx, 1., dz],
                        [0.0625, 0.375, 0.0625],
                        white,
                    );
                }
            }
            Some((1.4375, 0.375))
        }
        "WK22" => {
            if !station.is_multiple_of(2) {
                return None;
            }
            for (h, r, l) in [
                (0.113, 0.39, 0.50),
                (0.54, 0.192, 0.60),
                (1.85, 0.089, 2.36),
                (2.87, 0.203, 0.085),
                (2.996, 0.39, 0.126),
                (3.55, 0.52, 0.11),
                (3.64, 0.25, 0.14),
            ] {
                piece(out, pole, R::Ink as u32, [0., h, 0.], [r, l, r], white);
            }
            piece(out, ball, R::Ink as u32, [0., 3.772, 0.], [0.13; 3], white);
            piece(
                out,
                round,
                R::Glow as u32,
                [0., 3.268, 0.],
                [0.263, 0.46, 0.263],
                [0.91, 0.80, 0.68],
            );
            for dx in [-0.145, 0.145] {
                for dz in [-0.145, 0.145] {
                    piece(
                        out,
                        cube,
                        R::Ink as u32,
                        [dx, 3.27, dz],
                        [0.029, 0.5, 0.029],
                        white,
                    );
                }
            }
            Some((3.84, 0.20))
        }
        _ => {
            let anime = style == "WK04";
            let metal = if anime { R::Trim } else { R::Wood };
            let shaft = if anime { R::Wall } else { R::Wood };
            for (h, r, l, m) in [
                (0.01, 0.70, 0.42, R::Rock),
                (0.43, 0.48, 0.44, shaft),
                (0.67, 0.55, 0.108, metal),
                (0.79, 0.44, 0.16, shaft),
            ] {
                piece(out, round, m as u32, [0., h, 0.], [r, l, r], white);
            }
            if !station.is_multiple_of(2) {
                return Some((0.89, 0.33));
            }
            piece(
                out,
                pole,
                metal as u32,
                [0., 2.21, 0.],
                [0.070, 2.76, 0.070],
                white,
            );
            piece(
                out,
                ball,
                R::Trim as u32,
                [0., 3.628, 0.],
                [0.182, 0.34, 0.182],
                white,
            );
            // Pleated cloth is solid on both sides. Adjacent strips share their
            // end height and width at the attachment rod.
            for i in 0..10 {
                let t = (i as f32 + 0.5) / 10.;
                let y = 3.478 - 1.31 * t;
                let span = if anime {
                    0.719 - 0.474 * ((t - 0.68) * 3.125).max(0.)
                } else {
                    0.78 * (1. - t * 0.87)
                };
                let twist = 0.18 * (t * 7.).sin();
                let tone = if anime {
                    [0.58, 0.32, 1.15]
                } else {
                    [1.17, 0.34, 0.29]
                };
                let role = if anime && (i == 1 || i == 7) {
                    R::Trim
                } else {
                    R::Cloth
                };
                piece(
                    out,
                    cube,
                    role as u32,
                    [0., y, 0.04 + span * 0.5],
                    [0.047, 0.132, span],
                    if matches!(role, R::Trim) { white } else { tone },
                );
                if let Some(p) = out.last_mut() {
                    p.rotation = quat_axis_angle([0., 1., 0.], twist);
                    p.position[0] = span * 0.5 * twist.sin();
                }
            }
            Some((3.78, 0.32))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontier::tests::plane;

    #[test]
    fn signs_are_anchored_clear_and_solid() {
        for name in ["WK01", "WK04", "WK08", "WK14", "WK22"] {
            let mut g = plane(42, [1, 0], name == "WK08", 17);
            g.style = name.into();
            let list = Fixtures::grow(&g);
            assert!(!list.posts.is_empty(), "{name}");
            let repeat = Fixtures::grow(&g);
            assert_eq!(list.parts.len(), repeat.parts.len());
            for post in &list.posts {
                assert!(list.blocks(post.x, post.base, post.z, 0.2));
                assert!(g.road_distance(post.x, post.z) > 0.79);
                assert_eq!(post.base, g.surface(post.x, post.z));
            }
        }
    }
}
