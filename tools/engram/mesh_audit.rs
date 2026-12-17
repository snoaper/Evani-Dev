//! Developer-only snapshot of a game's actual mesh submission list.
//! Counts placed instances before visibility rejection, not visible GPU primitives.
use evani_core::ecs::{Stage, SystemDesc};
use evani_render::{
    mesh::{BUILTIN_MESH_COUNT, MeshLibrary, triangles_of},
    world::RenderWorld,
};
use std::collections::BTreeMap;

#[test]
fn audit_scene_meshes() {
    let mut app = super::build_app();
    let world = app.world.res::<evani_world_engram::Definition>();
    let pose = match world.style.as_str() {
        "WK01" | "WK22" => "B",
        "WK04" => "C",
        "WK08" => "D",
        "WK14" => "A",
        other => panic!("Missing proof viewpoint for {other}"),
    };
    let player = super::AuditPlayer::from_world(&world, Some(pose));
    drop(world);
    app.world.insert_resource(player);
    app.context("audit").system(SystemDesc::new("engram.audit",Stage::Frame,move|w|{
    let rw=w.res::<RenderWorld>();let lib=w.res::<MeshLibrary>();
    let mut totals=BTreeMap::new();
    let mut triangles=0u64; let mut primitives=0usize;
    let mut histogram=[0usize;BUILTIN_MESH_COUNT];
    let mut custom_triangles=0u64;
    let mut invalid=0;
    for m in &rw.meshes{
        let id=m.mesh.0 as usize;
        let count=if id<BUILTIN_MESH_COUNT{
            primitives+=1;
            histogram[id]+=1;
            triangles_of(m.mesh) as u64
        }else if let Some(g)=lib.get(m.mesh) {
            let count=g.indices.len() as u64/3;
            custom_triangles+=count;
            count
        }else{invalid+=1;0};
        *totals.entry(id).or_insert(0usize)+=1;
        triangles+=count;
        assert!(m.position.iter().chain(m.scale.iter()).chain(m.rotation.iter()).all(|v|v.is_finite()));
    }
    assert_eq!(invalid,0);
    assert!(!rw.meshes.is_empty() && triangles>0);
    println!("AUDIT {} {} instances={} builtins={} triangles={} custom_triangles={} unique={} histogram={:?}",env!("CARGO_PKG_NAME"),pose,rw.meshes.len(),primitives,triangles,custom_triangles,totals.len(),histogram);
 }).order(91));
    app.run_headless(1, 1000. / 60.);
}

#[cfg(not(target_arch = "wasm32"))]
#[path = "depth_audit.rs"]
mod depth_audit;
