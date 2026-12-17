//! Windward cottages have enamel chimney pots, confectionery valances
//! and little citrus espaliers on the kitchen elevation.
use super::Finish as F;
use evani_render::{math::quat_axis_angle, mesh::MeshId, world::MeshInstance};

/// Local wall dimensions before the site survey stretches the building.
pub fn frontage(o: &mut Vec<MeshInstance>, width: f32, cut: usize) {
    let mut add = |id: MeshId, finish: F, p, size, roll| {
        o.push(MeshInstance {
            material: finish.slot(),
            scale: size,
            rotation: quat_axis_angle([0., 0., 1.], roll),
            ..MeshInstance::new(id, p)
        });
    };
    let stripe = if cut == 1 { F::Gold } else { F::Lacquer };
    if cut != 3 {
        let x = width * if cut == 1 { -0.304 } else { 0.269 };
        let h = 4.26 + cut as f32 * 0.134;
        add(
            MeshId::BEVEL_CUBE,
            F::Plaster,
            [x, h - 0.751, 0.711],
            [0.553, 1.522, 0.561],
            0.,
        );
        for (dy, rise, span, finish) in [
            (0., 0.152, 0.689, F::GlazedTile),
            (0.14, 0.143, 0.517, F::Gold),
            (0.25, 0.135, 0.62, F::GlazedTile),
            (0.322, 0.038, 0.342, F::Bark),
        ] {
            add(
                MeshId::CYLINDER,
                finish,
                [x, h + dy, 0.711],
                [span, rise, span],
                0.,
            );
        }
    }
    for side in [-1., 1.] {
        // The shop carries a two-colour canopy over its side casements.
        if cut == 1 || cut == 2 {
            for j in -5i32..=5 {
                let z = j as f32 * 0.239;
                let cloth = if j % 2 == 0 { stripe } else { F::Plaster };
                add(
                    MeshId::BEVEL_CUBE,
                    cloth,
                    [side * (width * 0.5 + 0.259), 2.453, z],
                    [0.631, 0.106, 0.235],
                    -0.35 * side,
                );
                add(
                    MeshId::LOW_SPHERE,
                    cloth,
                    [side * (width * 0.5 + 0.534), 2.275, z],
                    [0.151, 0.297, 0.242],
                    0.,
                );
            }
            for z in [-1.189, 1.189] {
                add(
                    MeshId::BEVEL_CUBE,
                    F::Bark,
                    [side * (width * 0.5 + 0.224), 2.163, z],
                    [0.56, 0.069, 0.077],
                    0.632 * side,
                );
            }
        }
        let x = side * width * 0.263;
        add(
            MeshId::BEVEL_CUBE,
            F::Bark,
            [x, 1.057, 1.863],
            [0.075, 0.915, 0.068],
            0.,
        );
        add(
            MeshId::BEVEL_CUBE,
            F::Bark,
            [x, 0.963, 1.779],
            [0.987, 0.226, 0.377],
            0.,
        );
        for j in -2i32..=2 {
            let u = x + j as f32 * 0.176;
            let y = 1.116 + 0.059 * (j % 2) as f32;
            add(
                MeshId::LOW_SPHERE,
                F::Foliage,
                [u, y, 1.882],
                [0.264, 0.312, 0.243],
                j as f32 * 0.45,
            );
            add(
                MeshId::LOW_SPHERE,
                if j % 2 == 0 { stripe } else { F::Gold },
                [u, y + 0.039, 1.991],
                [0.138, 0.141, 0.132],
                0.,
            );
        }
    }
}
