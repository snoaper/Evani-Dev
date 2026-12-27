//! Optional admission control for the built-in renderer. A frame ends with
//! its final queue submission, including any earlier mesh or texture work.

/// Limit outstanding WebGPU frames while input and simulation keep running.
/// Enable the `gpu-pacing` feature on `evani-render` and add this resource
/// during setup. The default limit of zero and an absent resource both
/// leave drawing unrestricted. A game with its own surface owns its pacing.
///
/// ```
/// # use evani_core::ecs::World;
/// # let mut world = World::new();
/// use evani_render::GpuPacing;
/// world.insert_resource(GpuPacing::new(2));
/// // To return to unrestricted drawing at runtime:
/// world.res_mut::<GpuPacing>().max_frames_in_flight = 0;
/// ```
///
/// At capacity the renderer discards this update's transient draws and
/// leaves the previous image on the canvas. The next admitted frame draws
/// the latest scene. Live captures, overrides and readbacks can exceed the
/// limit. GPU completion is independent of browser display time.
#[derive(Debug, Default)]
pub struct GpuPacing {
    /// Maximum outstanding frames. Set to zero to disable tracking.
    pub max_frames_in_flight: u32,
    submitted: u64,
    skipped: u64,
    in_flight: u64,
}

impl GpuPacing {
    pub fn new(max_frames_in_flight: u32) -> Self {
        Self {
            max_frames_in_flight,
            ..Self::default()
        }
    }

    /// Frames submitted while tracking was enabled, including captures.
    pub fn submitted(&self) -> u64 {
        self.submitted
    }

    /// Draws discarded specifically because the queue was at capacity.
    pub fn skipped(&self) -> u64 {
        self.skipped
    }

    /// Outstanding frames as of the last render update, zero after device loss.
    pub fn frames_in_flight(&self) -> u64 {
        self.in_flight
    }
}

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use tracking::Backlog;

#[cfg(any(target_arch = "wasm32", test))]
mod tracking {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use evani_core::ecs::World;

    use super::GpuPacing;

    /// A fresh device starts with a fresh timeline. Old callbacks retain
    /// only their own watermark, never the device, world or a draw list.
    #[derive(Default)]
    pub(crate) struct Backlog {
        issued: u64,
        completed: Option<Arc<AtomicU64>>,
    }

    impl Backlog {
        /// Check before acquiring the surface. Only a successful submission
        /// takes a slot, so a failed acquisition cannot wedge the queue.
        pub(crate) fn skip(&mut self, world: &World, readback_busy: bool) -> bool {
            let Some(mut pace) = world.try_res_mut::<GpuPacing>() else {
                *self = Self::default();
                return false;
            };
            if pace.max_frames_in_flight == 0 {
                *self = Self::default();
                pace.in_flight = 0;
                return false;
            }
            let done = self.completed.get_or_insert_with(Default::default);
            pace.in_flight = self.issued - done.load(Ordering::Relaxed);
            if pace.in_flight < u64::from(pace.max_frames_in_flight) || readback_busy {
                return false;
            }
            #[cfg(feature = "capture")]
            {
                use evani_core::capture::{CaptureQueue, HoldCanvas};
                if world.try_res::<HoldCanvas>().is_some_and(|hold| hold.0)
                    || world
                        .try_res::<CaptureQueue>()
                        .is_some_and(|q| q.has_pending() || q.overriding())
                {
                    return false;
                }
            }
            pace.skipped += 1;
            true
        }

        /// One completion covers all queue work through this frame. A later
        /// callback retires earlier frames too, even if delivered out of order.
        pub(crate) fn submitted(
            &mut self,
            world: &World,
        ) -> Option<impl FnOnce() + Send + 'static> {
            let done = Arc::clone(self.completed.as_ref()?);
            self.issued += 1;
            let issued = self.issued;
            if let Some(mut pace) = world.try_res_mut::<GpuPacing>() {
                pace.submitted += 1;
                pace.in_flight = issued - done.load(Ordering::Relaxed);
            }
            Some(move || {
                done.fetch_max(issued, Ordering::Relaxed);
            })
        }
    }

    /// The device owned the backlog. Only the cumulative counters and the
    /// configured limit survive while the renderer has no device.
    pub(crate) fn device_dropped(world: &World) {
        if let Some(mut pace) = world.try_res_mut::<GpuPacing>() {
            pace.in_flight = 0;
        }
    }

    /// RenderModule clears ordinary model draws and 2D lights on return.
    /// Drop the pose and first-person lists normally consumed by GPU prepare.
    pub(crate) fn discard(world: &World) {
        world.res_mut::<crate::RenderWorld>().clear();
        #[cfg(any(feature = "skinning", feature = "view-model-models"))]
        if let Some(mut models) = world.try_res_mut::<crate::model::Models>() {
            #[cfg(feature = "skinning")]
            models.skin.clear();
            #[cfg(feature = "view-model-models")]
            models.vm.clear();
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use tracking::{device_dropped, discard};

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::ecs::World;

    fn enabled(limit: u32) -> (World, Backlog) {
        let mut world = World::new();
        world.insert_resource(GpuPacing::new(limit));
        (world, Backlog::default())
    }

    #[test]
    fn disabled_and_absent_never_register_completions() {
        let (mut world, mut gpu) = enabled(0);
        assert!(!gpu.skip(&world, false));
        assert!(gpu.submitted(&world).is_none());
        assert_eq!(world.res::<GpuPacing>().submitted(), 0);
        world.remove_resource::<GpuPacing>();
        device_dropped(&world);
        assert!(!world.has_resource::<GpuPacing>());
        assert!(!gpu.skip(&world, false));
        assert!(gpu.submitted(&world).is_none());
    }

    #[test]
    fn admission_never_reserves_a_slot_or_replays_a_skipped_draw() {
        let (world, mut gpu) = enabled(2);
        // An early return during acquisition has no matching submission.
        assert!(!gpu.skip(&world, false));
        assert!(!gpu.skip(&world, false));
        let first = gpu.submitted(&world).unwrap();
        assert!(!gpu.skip(&world, false));
        let second = gpu.submitted(&world).unwrap();
        for _ in 0..100 {
            assert!(gpu.skip(&world, false));
        }
        let stats = world.res::<GpuPacing>();
        assert_eq!(
            (stats.submitted(), stats.skipped(), stats.frames_in_flight()),
            (2, 100, 2)
        );
        drop(stats);
        first();
        assert!(!gpu.skip(&world, false));
        assert_eq!(world.res::<GpuPacing>().frames_in_flight(), 1);
        second();
        assert!(!gpu.skip(&world, false));
        assert_eq!(world.res::<GpuPacing>().frames_in_flight(), 0);
    }

    #[test]
    fn shrinking_the_limit_and_delayed_completions_preserve_the_queue_order() {
        let (world, mut gpu) = enabled(2);
        assert!(!gpu.skip(&world, false));
        let first = gpu.submitted(&world).unwrap();
        assert!(!gpu.skip(&world, false));
        let second = gpu.submitted(&world).unwrap();
        world.res_mut::<GpuPacing>().max_frames_in_flight = 1;
        assert!(gpu.skip(&world, false));
        second();
        assert!(!gpu.skip(&world, false));
        let third = gpu.submitted(&world).unwrap();
        first();
        assert!(gpu.skip(&world, false));
        third();
        assert!(!gpu.skip(&world, false));
    }

    #[test]
    fn losing_the_device_clears_only_the_queue_depth_without_a_restart() {
        let (world, mut gpu) = enabled(1);
        assert!(!gpu.skip(&world, false));
        let late = gpu.submitted(&world).unwrap();
        assert!(gpu.skip(&world, false));
        assert_eq!(world.res::<GpuPacing>().frames_in_flight(), 1);
        device_dropped(&world);
        assert_eq!(world.res::<GpuPacing>().frames_in_flight(), 0);
        late();
        let stats = world.res::<GpuPacing>();
        assert_eq!(stats.frames_in_flight(), 0);
        assert_eq!(
            (
                stats.max_frames_in_flight,
                stats.submitted(),
                stats.skipped()
            ),
            (1, 1, 1)
        );
    }

    #[test]
    fn replacement_and_reenable_isolate_old_callbacks() {
        let (world, mut gpu) = enabled(1);
        assert!(!gpu.skip(&world, false));
        let old_device = gpu.submitted(&world).unwrap();
        let mut replacement = Backlog::default();
        assert!(!replacement.skip(&world, false));
        let before_disable = replacement.submitted(&world).unwrap();
        old_device();
        assert!(replacement.skip(&world, false));
        world.res_mut::<GpuPacing>().max_frames_in_flight = 0;
        assert!(!replacement.skip(&world, false));
        assert!(replacement.submitted(&world).is_none());
        assert_eq!(world.res::<GpuPacing>().frames_in_flight(), 0);
        world.res_mut::<GpuPacing>().max_frames_in_flight = 1;
        assert!(!replacement.skip(&world, false));
        let current = replacement.submitted(&world).unwrap();
        before_disable();
        assert!(replacement.skip(&world, false));
        current();
        assert!(!replacement.skip(&world, false));
    }

    #[test]
    fn busy_readbacks_can_exceed_the_cap_and_ordinary_draws_wait_for_them() {
        let (world, mut gpu) = enabled(1);
        assert!(!gpu.skip(&world, false));
        let first = gpu.submitted(&world).unwrap();
        assert!(!gpu.skip(&world, true));
        let capture = gpu.submitted(&world).unwrap();
        first();
        assert!(gpu.skip(&world, false));
        capture();
        assert!(!gpu.skip(&world, false));
    }

    #[cfg(feature = "capture")]
    #[test]
    fn live_captures_overrides_and_held_canvas_bypass_backpressure() {
        use evani_core::capture::{CaptureQueue, CaptureView, HoldCanvas};

        let (mut world, mut gpu) = enabled(1);
        assert!(!gpu.skip(&world, false));
        let done = gpu.submitted(&world).unwrap();
        world.insert_resource(HoldCanvas(true));
        assert!(!gpu.skip(&world, false));
        world.res_mut::<HoldCanvas>().0 = false;
        world.insert_resource(CaptureQueue::default());
        world.res_mut::<CaptureQueue>().sim_time_override = Some(0.0);
        assert!(!gpu.skip(&world, false));
        world.res_mut::<CaptureQueue>().sim_time_override = None;
        world
            .res_mut::<CaptureQueue>()
            .request(16, CaptureView::Current, true);
        assert!(!gpu.skip(&world, false));
        assert!(world.res::<CaptureQueue>().has_pending());
        world.res_mut::<CaptureQueue>().take_pending();
        assert!(gpu.skip(&world, false));
        done();
    }

    #[test]
    fn skipped_draws_drop_transient_data_and_leave_time_and_viewport_untouched() {
        use crate::RenderWorld;
        use evani_core::time::Time;

        let mut world = World::new();
        let mut draws = RenderWorld::default();
        draws.blobs.push([1.0; 4]);
        draws.viewport_css = [1280.0, 720.0];
        world.insert_resource(draws);
        world.insert_resource(Time {
            tick: 77,
            frame: 64,
            ..Time::default()
        });
        #[cfg(any(feature = "skinning", feature = "view-model-models"))]
        {
            use crate::model::{ModelId, ModelInstance, Models};

            let mut models = Models::default();
            let draw = ModelInstance::new(ModelId(0), [0.0; 3]);
            #[cfg(feature = "skinning")]
            models.draw_posed(draw, &[[1.0; 12]]);
            #[cfg(feature = "view-model-models")]
            models.draw_view_model(draw);
            world.insert_resource(models);
        }
        discard(&world);
        assert!(world.res::<RenderWorld>().blobs.is_empty());
        assert_eq!(world.res::<RenderWorld>().viewport_css, [1280.0, 720.0]);
        assert_eq!(world.res::<Time>().tick, 77);
        assert_eq!(world.res::<Time>().frame, 64);
        #[cfg(feature = "skinning")]
        assert!(world.res::<crate::model::Models>().skin.mats.is_empty());
        #[cfg(feature = "view-model-models")]
        assert!(
            world
                .res::<crate::model::Models>()
                .view_model_draws()
                .is_empty()
        );
    }
}
