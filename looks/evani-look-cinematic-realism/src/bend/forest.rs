//! Permanent stands of Alpine fir, stone pine and deciduous larch. Each
//! whorl has actual branches, hanging spurs and split fans of needles.
//! Assemblies share the same source mesh at every distance.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Species {
    Fir,
    Pine,
    Larch,
    Oak,
    Orchard,
}

const FIR: [u32; 4] = [0x1e3329, 0x354932, 0x50613d, 0x687647];
const PINE: [u32; 4] = [0x293d32, 0x44583e, 0x5c703e, 0x71834d];
const LARCH: [u32; 4] = [0x534c27, 0x756936, 0x998440, 0xb4924b];

pub(super) fn plant(b: &mut Batch, r: &mut Rng, ground: P, h: f32, species: Species) {
    use crate::overlook::{TreeKind, plant_tree};
    // Keep a template stable when districts load in different orders.
    // The survey seed selects its form, pose, proportions and foliage tint.
    let forms = if matches!(species, Species::Orchard | Species::Oak) {
        2.
    } else {
        3.
    };
    let variation = (r.unit() * forms) as u32;
    let id = 0x42000000 + (species as u32) * 16 + variation;
    let mut random = Rng(id.wrapping_mul(0x9e3779b9));
    let tint = r.pick(&[0xfffdf5, 0xf1f1ff, 0xffedde, 0xe5eddb, 0xdedbc8, 0xfde5c7]);
    let size = h / 6.7;
    let shape = [size * r.range(0.84, 1.22), size, size * r.range(0.89, 1.14)];
    b.grove(
        id,
        ground,
        r.unit() * TAU,
        shape,
        tint,
        |tree| match species {
            Species::Oak => trees::oak(tree, &mut random, [0.; 3], 6.7, [0.25, 0., 0.17]),
            Species::Orchard => plant_tree(tree, &mut random, [0.; 3], 6.7, TreeKind::Orchard),
            _ => conifer(tree, &mut random, species),
        },
    );
}

fn conifer(b: &mut Batch, r: &mut Rng, species: Species) {
    let (bark, pal, base, width, levels, limbs) = match species {
        Species::Pine => (0x664630, PINE, 0.42, 2.1, 8, 7),
        Species::Larch => (0x53412e, LARCH, 0.18, 1.49, 11, 6),
        _ => (0x4c3b28, FIR, 0.16, 1.32, 12, 6),
    };
    let wind = mul(direction(r.unit() * TAU), r.range(0.14, 0.51));
    let at = |t: f32| {
        rise(
            add(
                mul(wind, t * t),
                [0.054 * (t * 10.).sin(), 0., 0.037 * (t * 7.).sin()],
            ),
            t * 6.7,
        )
    };
    let trunk = [
        (-0.109, 0.213),
        (0., 0.192),
        (0.06, 0.141),
        (0.22, 0.119),
        (0.4, 0.091),
        (0.62, 0.063),
        (0.76, 0.051),
        (0.91, 0.031),
        (1.01, 0.004),
    ]
    .map(|(t, width)| (at(t), width));
    trees::limb(b, Mat::Wood, bark, &trunk, 13);
    for j in 0..7 {
        let d = direction(j as f32 * 2.4 + r.unit() * 0.43);
        trees::limb(
            b,
            Mat::Wood,
            bark,
            &[
                (rise(mul(d, 0.084), 0.29), 0.065),
                (rise(mul(d, 0.168), 0.039), 0.069),
                (rise(mul(d, 0.32), -0.08), 0.046),
                (rise(mul(d, 0.49), -0.19), 0.011),
            ],
            6,
        );
    }
    let rotation = r.unit() * TAU;
    for tier in 0..levels {
        let a = tier as f32 / levels as f32;
        let y = base + (1. - base) * a;
        let size = width
            * if species == Species::Pine {
                (1. - (a - 0.43).powi(2) * 2.34).max(0.16)
            } else {
                1. - 0.87 * a
            };
        for branch in 0..limbs {
            let phase = rotation
                + 1.714 * tier as f32
                + TAU * branch as f32 / limbs as f32
                + r.range(-0.22, 0.22);
            let dir = direction(phase);
            let lateral = cross(dir, UP);
            let length = size * r.range(0.73, 1.14);
            let start = at(y + r.range(-0.023, 0.023));
            let swing = r.range(-0.12, 0.13);
            let lift = match species {
                Species::Pine => r.range(0.15, 0.52),
                Species::Larch => r.range(-0.36, 0.05),
                _ => r.range(-0.24, 0.04),
            };
            let elbow = rise(
                add(start, mul(dir, 0.53 * length)),
                length * (0.39 * lift - 0.034),
            );
            let tip = rise(
                add(start, add(mul(dir, length), mul(lateral, length * swing))),
                length * lift + 0.067,
            );
            let rad = 0.024 * (1. - 0.66 * a);
            trees::limb(
                b,
                Mat::Wood,
                bark,
                &[(start, rad), (elbow, rad * 0.68), (tip, rad * 0.06)],
                5,
            );
            // Drooping laterals emerge in overlapping pairs. Upright
            // colours at the tips break up the shaded interior of each tier.
            for j in 0..11 {
                let t = (j as f32 + r.range(0.23, 0.96)) / 11.;
                let foot = if t < 0.53 {
                    lerp(start, elbow, t / 0.53)
                } else {
                    lerp(elbow, tip, (t - 0.53) / 0.47)
                };
                let side = if j % 2 == 0 { -1. } else { 1. };
                let forward = unit(add(
                    mul(dir, 0.39 + t * 0.6),
                    mul(lateral, side * (1. - t * 0.49)),
                ));
                let reach = (0.12 + 0.32 * length) * (1. - 0.48 * t);
                let pitch = match species {
                    Species::Pine => r.range(0.18, 0.63),
                    Species::Larch => r.range(-0.76, -0.23),
                    _ => r.range(-0.32, 0.22),
                };
                let end = rise(add(foot, mul(forward, reach)), pitch * reach);
                let color =
                    ((0.31 + 1.25 * a + 0.87 * t + r.range(-0.3, 1.12)).clamp(0., 3.)) as usize;
                needles(b, r, foot, end, pal[color]);
            }
        }
    }
    for k in 0..21 {
        let p = at(0.919 + r.unit() * 0.079);
        let q = rise(
            add(p, mul(direction(2.4 * k as f32), r.range(0.048, 0.19))),
            r.range(0.059, 0.21),
        );
        needles(b, r, p, q, pal[3]);
    }
}

/// A woody shoot with needles attached along its axis, keeping visible
/// gaps between clusters and allowing light through both sides.
fn needles(b: &mut Batch, r: &mut Rng, base: P, end: P, pigment: u32) {
    let along = sub(end, base);
    let side = unit(cross(along, UP));
    let middle = rise(lerp(base, end, 0.53), -0.012);
    let width = 0.049 + 0.105 * dot(along, along).sqrt();
    let rib = mul(side, width * 0.13);
    b.tri(Mat::Leaf, pigment, sub(base, rib), add(base, rib), end);
    for j in 0..9 {
        let u = (j as f32 + 0.33) / 9.;
        let sign = if j % 2 == 0 { -1. } else { 1. };
        let root = lerp(base, end, u);
        let wing = mul(side, sign * width * r.range(0.62, 1.41));
        let point = rise(
            add(root, add(wing, mul(along, r.range(0.27, 0.63)))),
            r.range(-0.067, 0.098),
        );
        let tuck = lerp(root, middle, 0.12);
        let back = add(tuck, mul(along, 0.26));
        if sign > 0. {
            b.tri(Mat::Leaf, pigment, tuck, point, back);
        } else {
            b.tri(Mat::Leaf, pigment, back, point, tuck);
        }
    }
}
