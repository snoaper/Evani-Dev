//! Thin, import-free wasm ABI for one browser clock per WebAssembly.Instance.
//! Compile the engine source itself under evani_headless. It needs no Cargo
//! dependencies, and none of the renderer or browser glue reaches this module.

use std::cell::{Cell, RefCell};

#[allow(dead_code)]
#[path = "../../crates/evani-core/src/time.rs"]
mod time;
use time::{FixedStep, FrameStats, StepPlan};

thread_local! {
    static CLOCK: Cell<FixedStep> = Cell::default();
    static STATS: RefCell<FrameStats> = RefCell::default();
    static ALPHA: Cell<f32> = const { Cell::new(0.0) };
    static DROPPED: Cell<bool> = const { Cell::new(false) };
}

// SAFETY: these unmangled exports are unique within this standalone cdylib.
// Only numbers cross the ABI. The caller never aliases or frees Rust memory.
#[unsafe(no_mangle)]
pub extern "C" fn init(hz: u32, max_steps: u32) -> f64 {
    let clock = FixedStep::new(hz, max_steps);
    let step_ms = clock.step_ms();
    CLOCK.set(clock);
    step_ms
}

fn record(plan: StepPlan) -> u32 {
    ALPHA.set(plan.alpha);
    DROPPED.set(plan.dropped_time);
    plan.steps
}

#[unsafe(no_mangle)]
pub extern "C" fn advance(ms: f64, absolute: bool) -> u32 {
    let mut clock = CLOCK.take();
    let plan = if absolute {
        clock.advance_to(ms)
    } else {
        clock.advance_by(ms)
    };
    CLOCK.set(clock);
    record(plan)
}

#[unsafe(no_mangle)]
pub extern "C" fn reset() {
    let mut clock = CLOCK.take();
    clock.reset();
    CLOCK.set(clock);
    ALPHA.set(0.0);
    DROPPED.set(false);
}

#[unsafe(no_mangle)]
pub extern "C" fn alpha() -> f32 {
    ALPHA.get()
}

#[unsafe(no_mangle)]
pub extern "C" fn dropped() -> bool {
    DROPPED.get()
}

// Frame history belongs to this instance, independent of simulation resets.
#[unsafe(no_mangle)]
pub extern "C" fn record_frame(frame_ms: f32, cpu_ms: f32) -> f32 {
    STATS.with_borrow_mut(|stats| {
        stats.record(frame_ms, cpu_ms);
        stats.fps()
    })
}
