//! The lamps' shadow passes (feature `lamp-shadows`; the plan and the maths
//! are `crate::lamp::shadow`, the maps `gpu/lights/lamps.rs`). Three steps of
//! a frame, in this order:
//!
//! 1. [`super::Gpu::lamps_plan`], before culling: which lamps cast this
//!    frame, and what must stay in the frame's lists for them.
//! 2. [`super::Gpu::lamps_faces`], once the mesh and model instances are
//!    packed: a layer for every face, and which faces changed.
//! 3. [`super::Gpu::lamps_draw`], after the sun's shadow pass: draw those.

use evani_core::ecs::World;
use evani_core::params::ParamRegistry;
use evani_core::plugin::MaterialDesc;
use evani_core::tiers::Tiers;

use crate::cull::{CullStats, inside, planes};
use crate::lamp::LampStats;
use crate::lamp::shadow::{Caster, Face, Setup, ShadeParams, face_key, face_view_proj, mix, mix_words, plan, seen_runs};
use crate::mesh::MeshId;
use crate::shaders::{self, InstanceRaw};
use crate::world::RenderWorld;

/// Most map layers a WebGPU device is sure to have.
const MAX_LAYERS: u32 = 256;

impl super::Gpu {
    /// Hand out the tier's maps, and keep every caster of the lamps on screen
    /// through this frame's culling.
    pub(super) fn lamps_plan(&mut self, world: &World, reg: &ParamRegistry, rw: &RenderWorld) {
        let m = &mut self.lights.lamps.maps;
        m.plan.clear();
        m.seen.clear();
        m.at.clear();
        m.draw.clear();
        let mut cull = world.res_mut::<CullStats>();
        cull.lamps.clear();
        let params = *m.params.get_or_insert_with(|| ShadeParams::lookup(reg));
        m.setup = if rw.lamps.is_empty() { None } else { Setup::read(reg, &params, world.res::<Tiers>().active(), self.max_dim, MAX_LAYERS) };
        if let Some(s) = &m.setup {
            let size = [0.0, 0.0, self.size[0] as f32, self.size[1] as f32];
            let main = [(&rw.camera, size)];
            let views = rw.views.iter().map(|v| (&v.camera, v.pixels(self.size)));
            m.eyes.clear();
            m.views.clear();
            for (camera, px) in main.into_iter().take(usize::from(rw.views.is_empty())).chain(views) {
                m.eyes.push(camera.eye);
                m.views.push(planes(&shaders::view_proj(camera, px[2] / px[3].max(1.0))));
            }
            plan(&rw.lamps, &m.eyes, s, &mut m.plan);
            for p in &m.plan {
                let b = rw.lamps[p.lamp].1.ball();
                let seen = m.views.iter().any(|v| inside(v, [b[0], b[1], b[2]], b[3]));
                m.seen.push(seen);
                if seen {
                    cull.lamps.push(b);
                }
            }
        }
        let mut st = world.res_mut::<LampStats>();
        *st = LampStats { lamps: 0, shadowed: m.plan.len() as u32, faces: m.plan.iter().map(|p| p.faces).sum(), redrawn: 0 };
    }

    /// Give every planned face its layer and find the ones whose picture
    /// changed since it was drawn. A lamp that lights nothing on screen waits.
    pub(super) fn lamps_faces(&mut self, world: &World, rw: &RenderWorld, materials: &[MaterialDesc]) {
        let faces = self.lights.lamps.maps.plan.iter().map(|p| p.faces).sum::<u32>();
        let Some(s) = self.lights.lamps.maps.setup.filter(|_| faces > 0) else {
            return;
        };
        if self.lights.lamps.maps.ensure(&self.device, &s, faces) {
            self.lights.rebind(&self.device, &self.layouts);
        }
        let mut meshes = core::mem::take(&mut self.lights.lamps.maps.meshes);
        self.mesh_casters(world, materials, &mut meshes);
        #[cfg(feature = "models")]
        let models = {
            let mut models = core::mem::take(&mut self.lights.lamps.maps.models);
            self.models.lamp_casters(&mut models);
            models
        };
        let m = &mut self.lights.lamps.maps;
        m.keys.clear();
        for p in &m.plan {
            m.keys.extend((0..p.faces).map(|f| face_key(&rw.lamps[p.lamp].1, f)));
        }
        m.layers.assign(&m.keys, &mut m.at);
        let mut at = m.at.iter().copied();
        for (p, &seen) in m.plan.iter().zip(&m.seen) {
            let l = &rw.lamps[p.lamp].1;
            for (f, layer) in (0..p.faces).zip(at.by_ref()) {
                if !seen {
                    continue;
                }
                let vp = face_view_proj(l, f, &s);
                let face = Face::new(layer, &vp, l.ball());
                let content = face.content(&vp, &meshes);
                #[cfg(feature = "models")]
                let content = mix(content, face.content(&vp, &models)) | 1; #[cfg(feature = "kit-figures")] let content = mix(content, face.content(&vp, self.figures.casters())) | 1;
                if m.layers.stale(layer, content) {
                    shaders::write_shadow_uniform(&mut self.shadows.words, &vp, materials);
                    m.draw.push((face, self.ring.push(&self.shadows.words[..])));
                }
            }
        }
        m.meshes = meshes;
        #[cfg(feature = "models")]
        {
            m.models = models;
        }
        world.res_mut::<LampStats>().redrawn = m.draw.len() as u32;
    }

    /// The packed mesh instances as casters, in the order of the instance
    /// buffer. Ground planes, unlit glows and decals cast nothing.
    fn mesh_casters(&self, world: &World, materials: &[MaterialDesc], out: &mut Vec<Caster>) {
        let list: &[InstanceRaw] = &self.instances.staging;
        out.clear();
        out.resize(list.len(), Caster::NONE);
        let stats = world.res::<CullStats>();
        // A kit's own cut-outs read its data, so new data is a new picture.
        #[cfg(feature = "kit-material")]
        let salt = self.kit.shadow_key();
        #[cfg(not(feature = "kit-material"))]
        let salt = 0;
        let mut fill = |slot: usize, from: usize, to: usize| {
            if slot == usize::from(MeshId::PLANE.0) {
                return;
            }
            let (Some(list), Some(out)) = (list.get(from..to), out.get_mut(from..to)) else {
                return;
            };
            for (c, i) in out.iter_mut().zip(list) {
                let unlit = materials.get(i.material as usize).or(materials.last()).is_some_and(|m| m.unlit);
                if unlit || i.pad != 0.0 {
                    continue;
                }
                let (ball, key) = stats.mesh_ball(slot as u16, i.position, i.rotation, i.scale);
                let hash = mix_words(mix(salt, key), &[i.position[0], i.position[1], i.position[2], i.material]);
                *c = Caster { ball, hash: mix_words(mix_words(hash, &i.rotation), &i.scale) };
            }
        };
        #[cfg(feature = "view-lists")]
        for r in self.view_lists.camera() {
            fill(r.slot, r.instances.start as usize, r.instances.end as usize);
        }
        #[cfg(not(feature = "view-lists"))]
        {
            let mut from = 0;
            for (slot, &n) in self.counts.iter().enumerate() {
                fill(slot, from, from + n as usize);
                from += n as usize;
            }
        }
    }

    /// Draw the faces that changed, each into its own layer.
    pub(super) fn lamps_draw(&mut self, enc: &mut wgpu::CommandEncoder, draws: &mut u32) {
        for (face, off) in &self.lights.lamps.maps.draw {
            let Some(view) = self.lights.lamps.maps.targets.get(face.layer as usize) else {
                continue;
            };
            let ts = self.timer.pass("lamp shadows");
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("lamp shadows"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view,
                    // Conventional depth (1 = far), like the sun's map.
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: ts,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_pipeline(&self.shadows.pipe);
            #[cfg(feature = "kit-material")]
            self.kit.bind_shadow(&mut rp);
            rp.set_bind_group(0, &self.small_bg, &[*off]);
            rp.set_vertex_buffer(0, self.mesh_vb.slice(..));
            rp.set_vertex_buffer(1, self.instances.buf.slice(..));
            rp.set_index_buffer(self.mesh_ib.slice(..), wgpu::IndexFormat::Uint32);
            let casters = &self.lights.lamps.maps.meshes;
            let mut slot_runs = |slot: usize, from: u32, to: u32| {
                let Some(list) = casters.get(from as usize..to as usize) else {
                    return;
                };
                let (fi, ic, bv) = self.mesh_ranges[slot];
                seen_runs(face, list, |first, n| {
                    rp.draw_indexed(fi..fi + ic, bv, from + first..from + first + n);
                    *draws += 1;
                });
            };
            #[cfg(feature = "view-lists")]
            for r in self.view_lists.camera() {
                slot_runs(r.slot, r.instances.start, r.instances.end);
            }
            #[cfg(not(feature = "view-lists"))]
            {
                let mut from = 0;
                for (slot, &n) in self.counts.iter().enumerate() {
                    slot_runs(slot, from, from + n);
                    from += n;
                }
            }
            #[cfg(feature = "models")]
            {
                *draws += self.models.draw_lamp_face(&mut rp, &self.small_bg, *off, face, &self.lights.lamps.maps.models);
            } #[cfg(feature = "kit-figures")] { self.kit.bind(&mut rp); *draws += self.figures.draw_lamp_face(&mut rp, &self.small_bg, *off, face); }
        }
    }
}
