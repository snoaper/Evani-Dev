//! Fine blocks (Evani Cinematic Pixel, WK10): objects built in code from
//! shapes filled into 5 cm cubes, and the five OctoFight castle-courtyard
//! scenes made of them (docs/PROCEDURAL.md "Fine blocks").
//!
//! [`vox`], [`pal`] and [`objects`] are the OctoFight courtyard art crate's
//! own files, byte for byte (`../OctoFight/assets/scenes/
//! castle-courtyard/art/src/`): one source, two homes. The art crate bakes
//! them into the game's pixel sprites; here [`mesh`] turns them into cube
//! meshes and [`courtyard`] lays out the scenes. Change them in either place
//! and copy them to the other (`node tools/sync-engine-copy.mjs` in the art
//! crate checks and copies); the art crate's own tests run here too. They
//! reach `crate::vox` and `crate::pal` through the crate root's imports
//! (lib.rs), as they do in the art crate.

// The art crate's files carry its own docs and helpers this library does
// not call (the 2D bake's parts plans, debris and checks).
#[allow(dead_code, rustdoc::broken_intra_doc_links)]
pub mod objects;
#[allow(dead_code)]
pub mod pal;
#[allow(dead_code, rustdoc::broken_intra_doc_links)]
pub mod vox;

pub mod courtyard;
pub mod mesh;

/// Register the courtyard scenes compiled into this build.
pub fn register(r: &mut evani_procedural::Registry) {
    #[cfg(feature = "buildings-castle-walls-tower-gate")]
    r.add(Box::new(courtyard::WALLS_GATE));
    #[cfg(feature = "architecture-griffin-statue-plaza")]
    r.add(Box::new(courtyard::GRIFFIN_PLAZA));
    #[cfg(feature = "props-market-corner-breakables")]
    r.add(Box::new(courtyard::MARKET_CORNER));
    #[cfg(feature = "water-harbour-dock-pier")]
    r.add(Box::new(courtyard::HARBOUR_DOCK));
    #[cfg(feature = "sky-sunset-sky-cliffs-backdrop")]
    r.add(Box::new(courtyard::SUNSET_BACKDROP));
    let _ = r;
}
