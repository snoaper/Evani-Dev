//! Build wheel and walking contacts from the actual installed road and banks.
//! Reuse the engine's static collision tree, with a drive-surface tag per
//! triangle. An overhanging branch, painted line or roof is not a floor.
use evani_kit_cinematic_isles::{Contact, HeightQuery, Surface};
use evani_look_cinematic_realism::{atelier::*, bend};
use evani_physics::collide::WorldBuilder;
pub fn on_road(
    lib: &MeshLibrary,
    parts: &[MeshInstance],
    trunks: &mut Vec<P>,
) -> Result<HeightQuery, String> {
    let mut surface = WorldBuilder::new();
    let mut trees = std::collections::BTreeMap::new();
    for part in parts {
        if let Some([x, z, r]) = bend::trunk_contact(part) {
            trees.insert((x.to_bits(), z.to_bits()), [x, -z, r + 0.16]);
        }
        if !bend::drive_surface(part) {
            continue;
        }
        let m = lib.get(part.mesh).ok_or("missing road or bank")?;
        let tag = if part.material == Mat::Asphalt.slot() {
            u32::from(part.color == rgb(0x51463d))
        } else if part.material == Mat::Rock.slot() {
            3
        } else {
            2
        };
        let pts: Vec<_> = m
            .vertices
            .iter()
            .map(|p| placed(part, [p[0], p[1], p[2]]))
            .collect();
        for tri in m.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|j| pts[j as usize]);
            if a[0].min(b[0]).min(c[0]) > 240.
                || a[2].min(b[2]).min(c[2]) > 193.
                || a[2].max(b[2]).max(c[2]) < -257.
            {
                continue;
            }
            if cross(sub(b, a), sub(c, a))[1] > 1e-8 {
                surface.triangle(a, b, c, tag);
            }
        }
    }
    trunks.extend(trees.into_values());
    if surface.is_empty() {
        return Err("lakeside road has no physical triangles".into());
    }
    #[cfg(test)]
    println!("WHEEL COLLISION {} triangles on the pass", surface.len());
    let world = surface.build();
    Ok(Box::new(move |x, z| {
        if !(29. ..=240.).contains(&x) || !(-257. ..=193.).contains(&z) {
            return None;
        }
        let hit = world.raycast([x, 175., z], [0., -1., 0.], 230.)?;
        Some(Contact {
            y: hit.point[1],
            surface: match hit.tag {
                0 => Surface::Asphalt,
                1 => Surface::Gravel,
                2 => Surface::Grass,
                _ => Surface::Stone,
            },
        })
    }))
}
