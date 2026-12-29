//! Kit figures in the frame (feature `kit-figures`; their buffers and
//! pipelines are `gpu/kit_figures.rs`). A child of `frame`, so its hooks there
//! are appended to lines that were there already.

use evani_core::ecs::World;
use evani_core::plugin::MaterialDesc;

use crate::cull::planes;
use crate::kit_figures::{KitFigures, camera_rows};
use crate::shaders::{self, Lighting};
use crate::world::RenderWorld;

impl super::Gpu {
    /// Take in the frame's figures, after the views' uniforms and before the
    /// lamps look for casters. What is held before the camera gets a frame
    /// uniform of its own.
    pub(super) fn figures_prepare(&mut self, world: &World, rw: &RenderWorld, lighting: &Lighting, materials: &[MaterialDesc]) {
        self.hand = None;
        let size = [0.0, 0.0, self.size[0] as f32, self.size[1].max(1) as f32];
        let views: Vec<_> = if rw.views.is_empty() { vec![(rw.camera, size)] } else { rw.views.iter().map(|v| (v.camera, v.pixels(self.size))).collect() };
        let aspect = |px: [f32; 4]| px[2] / px[3].max(1.0);
        let seen: Vec<_> = views.iter().map(|(cam, px)| planes(&shaders::view_proj(cam, aspect(*px)))).collect();
        let (cam, px) = views[0];
        if !self.figures.prepare(&self.device, &self.queue, world, cam.eye, &seen, &camera_rows(&cam), self.msaa.is_some()) {
            return;
        }
        let hand = world.res::<KitFigures>().hand;
        shaders::write_frame(&mut self.frame_words, &hand.view_proj(&cam, aspect(px)), cam.eye, lighting, materials);
        self.hand = Some((self.ring.push(&self.frame_words[..]), px));
    }

    /// Draw them inside the forward pass. The hand's own share of the depth
    /// range is the near half: only what is nearer than twice the near plane
    /// is in it otherwise.
    pub(super) fn figures_draw(&self, rp: &mut wgpu::RenderPass<'_>, frame: &wgpu::BindGroup, tris: &mut u32) -> u32 {
        #[cfg(feature = "point-lights")]
        self.lights.bind(rp);
        self.kit.bind(rp);
        let four = self.msaa.is_some();
        let mut draws = 0;
        if let Some((off, px)) = self.hand {
            rp.set_bind_group(0, frame, &[off]);
            rp.set_viewport(px[0], px[1], px[2], px[3], 0.5, 1.0);
            draws += self.figures.draw(rp, true, four, tris);
        }
        for &(off, px) in &self.views {
            rp.set_bind_group(0, frame, &[off]);
            rp.set_viewport(px[0], px[1], px[2], px[3], 0.0, 1.0);
            draws += self.figures.draw(rp, false, four, tris);
        }
        draws
    }
}
