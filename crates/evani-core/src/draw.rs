//! Let an [`App`](crate::App) drive a game's own draw function.
//!
//! The app owns the clock, runs fixed ticks and prepares the frame before
//! calling the function. Use the timestamp for presentation. Gameplay stays
//! in the kit's fixed-step systems so a faster display cannot change it.
//!
//! ```
//! use evani_core::{App, draw::DrawCallback};
//!
//! fn draw(now_ms: f64) {
//!     // Present the game's frame here.
//! }
//!
//! let mut app = App::new("demo")
//!     .with_module(DrawCallback::new("evani.module.demo_view", draw));
//! // Register the game's kit and look before the first frame.
//! app.frame(250.125);
//! app.set_hidden(true);
//! app.frame(280.5); // No draw.
//! app.set_hidden(false);
//! app.frame(950.0); // Draws at 950 ms with no catch-up ticks.
//! ```
//!
//! In a browser, use one frame source. The standard `web::run` runner
//! supplies both timestamps and visibility. An embedding that manages its
//! own page lifecycle can instead pass each requestAnimationFrame timestamp
//! to [`App::frame`](crate::App::frame), forward initial and subsequent
//! document visibility to [`App::set_hidden`](crate::App::set_hidden), and
//! cancel its outstanding request and drop the app on teardown.

use crate::{ecs::World, plugin::EngineModule, time::Time};

/// A game-local drawing module. Each registration runs once per visible
/// frame, after all non-drawing modules, including frames with zero or
/// several simulation ticks. The callback receives the original `f64`
/// timestamp in milliseconds, even on the first frame after a pause.
///
/// The callback lives inside the app. It can own renderer state or wrap
/// a browser function without requiring a browser dependency here. It
/// should finish synchronously and leave the next frame to the runner.
pub struct DrawCallback<F> {
    id: &'static str,
    draw: F,
}

impl<F: FnMut(f64) + 'static> DrawCallback<F> {
    /// Declare a stable `evani.module.<name>` id in the game's source so
    /// build tools can identify the module. Its suffix is the overlay label.
    pub fn new(id: &'static str, draw: F) -> Self {
        Self { id, draw }
    }
}

impl<F: FnMut(f64) + 'static> EngineModule for DrawCallback<F> {
    fn id(&self) -> &'static str {
        self.id
    }

    fn label(&self) -> &'static str {
        self.id.strip_prefix("evani.module.").unwrap_or(self.id)
    }

    fn draws(&self) -> bool {
        true
    }

    fn frame(&mut self, world: &mut World) {
        let now_ms = world.res::<Time>().now_ms;
        (self.draw)(now_ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::{
        App, BuildInfo, KitPlugin, LookContext, LookPlugin, PluginContext, PluginError,
    };
    use std::{cell::RefCell, rc::Rc};

    struct Kit;
    impl KitPlugin for Kit {
        fn name(&self) -> &'static str {
            "sample"
        }

        fn build(&self, _: &mut PluginContext) -> Result<(), PluginError> {
            Ok(())
        }
    }

    struct Look;
    impl LookPlugin for Look {
        fn name(&self) -> &'static str {
            "daylight"
        }

        fn build(&self, _: &mut LookContext) -> Result<(), PluginError> {
            Ok(())
        }
    }

    #[derive(Debug, PartialEq)]
    enum Event {
        Prepared(u64),
        Drawn(f64),
    }

    struct Prepare(Rc<RefCell<Vec<Event>>>);
    impl EngineModule for Prepare {
        fn id(&self) -> &'static str {
            "evani.module.prepare"
        }

        fn label(&self) -> &'static str {
            "prepare"
        }

        fn frame(&mut self, world: &mut World) {
            self.0
                .borrow_mut()
                .push(Event::Prepared(world.res::<Time>().tick));
        }
    }

    #[test]
    fn callback_draws_after_preparation_once_per_frame_at_the_original_timestamp() {
        let events = Rc::new(RefCell::new(Vec::new()));
        let drawn = Rc::clone(&events);
        let mut app = App::new("presentation")
            .with_module(DrawCallback::new("evani.module.sample_view", move |now| {
                drawn.borrow_mut().push(Event::Drawn(now));
            }))
            .with_kit(Kit)
            .with_look(Look)
            .with_module(Prepare(Rc::clone(&events)));
        assert!(app.has_module("sample_view"));
        {
            let info = app.world.res::<BuildInfo>();
            assert_eq!(info.kit.as_deref(), Some("evani-kit-sample"));
            assert_eq!(info.look.as_deref(), Some("evani-look-daylight"));
            assert_eq!(info.modules[0], ("evani.module.sample_view", "sample_view"));
        }
        // A fractional timestamp large enough to expose conversion to f32.
        let start = 16_777_216.125;
        app.frame(start);
        app.frame(start + 1.0);
        app.frame(start + 51.0);
        assert_eq!(
            *events.borrow(),
            [
                Event::Prepared(0),
                Event::Drawn(start),
                Event::Prepared(0),
                Event::Drawn(start + 1.0),
                Event::Prepared(3),
                Event::Drawn(start + 51.0),
            ]
        );
    }

    #[test]
    fn visibility_stops_draws_and_dropping_the_app_releases_the_callback() {
        let times = Rc::new(RefCell::new(Vec::new()));
        let output = Rc::clone(&times);
        let mut app = App::new("embedded").with_module(DrawCallback::new(
            "evani.module.embedded_view",
            move |now| output.borrow_mut().push(now),
        ));
        app.set_hidden(true);
        app.frame(1.0);
        app.set_hidden(false);
        app.frame(200.5);
        app.set_hidden(true);
        app.frame(3100.25);
        app.set_hidden(false);
        app.frame(90_000.625);
        assert_eq!(*times.borrow(), [200.5, 90_000.625]);
        assert_eq!(app.world.res::<Time>().tick, 0);
        assert_eq!(app.frame_stats().frames(), 2);
        drop(app);
        assert_eq!(Rc::strong_count(&times), 1);
    }
}
