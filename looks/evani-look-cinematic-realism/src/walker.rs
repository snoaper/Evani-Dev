//! Valdora's courier. Rigid, overlapping organic sections share one
//! articulated skeleton in metre units. Mesh construction is a one-off,
//! with only joint transforms and instance copies in the draw path.
#![cfg(feature = "sculpt")]
use crate::atelier::*;
use std::f32::consts::TAU;

mod gear;
mod head;
mod limbs;
mod motion;
mod tailor;
use limbs::Side;

pub struct Walker {
    torso: Parts,
    pelvis: Parts,
    satchel: Parts,
    cinch: Parts,
    skirts: Parts,
    head: Parts,
    sides: [Side; 2],
}

impl Walker {
    pub fn new(lib: &mut MeshLibrary, seed: u32) -> Result<Self, String> {
        // Reserve capacity logically before installing the first batch.
        // On a full scene the caller keeps its entire existing library.
        let body = [
            gear::torso(),
            gear::pelvis(),
            gear::bag(),
            gear::cinch(),
            gear::skirts(),
            head::head(seed),
        ];
        let sides = [Side::sew(1.), Side::sew(-1.)];
        let slots = body.iter().map(Batch::len).sum::<usize>()
            + sides.iter().map(Side::slots).sum::<usize>();
        let free = evani_render::mesh::MAX_CUSTOM_MESHES - lib.live_count();
        if slots > free {
            return Err(format!("Walker needs {slots} mesh slots, {free} available"));
        }
        let [torso, pelvis, satchel, cinch, skirts, head] = body;
        let [right, left] = sides;
        Ok(Self {
            torso: torso.install(lib)?,
            pelvis: pelvis.install(lib)?,
            satchel: satchel.install(lib)?,
            cinch: cinch.install(lib)?,
            skirts: skirts.install(lib)?,
            head: head.install(lib)?,
            sides: [right.install(lib)?, left.install(lib)?],
        })
    }
}

#[cfg(test)]
mod tests;
