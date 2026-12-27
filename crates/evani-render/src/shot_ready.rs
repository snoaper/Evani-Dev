//! Ready to shoot (2026-11-14, the Evani.commons "studio lost" fault): one
//! truthful answer to "is the picture on screen final?" for a script that
//! photographs the page (dev builds, feature `hooks`:
//! `window.__engine.readyToShoot()` and `readyState()`, docs/EVANI_COMMONS.md
//! "Ready to shoot").
//!
//! The page is ready only after [`READY_FRAMES`] drawn frames in a row in
//! which nothing that changes the picture is pending: no shader compile or
//! pipeline build queued or running, no slot rebuild waiting, no stand-in
//! material drawn in place of one still building, no model file still
//! loading, no param sent by the script and not yet applied, no param value
//! changed (a param change is the start of the work it causes: the look's
//! slot rewrite and its rebuild come a frame later), and nothing the app
//! itself says it is still doing ([`ShotHold`]). Any of them starts the count
//! again, so a page that said ready and then changes its picture can only do
//! so because something new was asked of it.
//!
//! [`ShotHold`] is always compiled (an app may fill it whatever its build);
//! the tracker only with `hooks`.

/// What an app still has to finish before its picture is final, set by the
/// app each frame it waits, and what it wants a shot script to see beside the
/// answer (the staging in force, its backdrop). The renderer takes both once
/// a frame, after every app system has run.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ShotHold {
    waiting: Vec<String>,
    notes: Vec<(&'static str, String)>,
}

impl ShotHold {
    /// The app is still doing `why` this frame (the picture isn't final).
    pub fn wait(&mut self, why: impl Into<String>) {
        self.waiting.push(why.into());
    }

    /// A value a shot script sees in `readyState().notes` (the last one set
    /// for `key` this frame).
    pub fn note(&mut self, key: &'static str, value: impl Into<String>) {
        let value = value.into();
        match self.notes.iter_mut().find(|(k, _)| *k == key) {
            Some(n) => n.1 = value,
            None => self.notes.push((key, value)),
        }
    }

    /// This frame's reasons and notes, emptied for the next frame.
    pub fn take(&mut self) -> (Vec<String>, Vec<(&'static str, String)>) {
        (std::mem::take(&mut self.waiting), std::mem::take(&mut self.notes))
    }
}

/// Drawn frames in a row with nothing pending before the picture counts as
/// final (half a second at 60 frames a second; a heavy page drawing 5 a
/// second takes 6 s).
#[cfg(any(feature = "hooks", test))]
pub const READY_FRAMES: u32 = 30;

/// What the renderer saw this frame.
#[cfg(any(feature = "hooks", test))]
#[derive(Debug, Default, Clone)]
pub struct Facts {
    /// Shader compiles or pipeline builds queued or running.
    pub pipelines: bool,
    /// A slot rebuild asked for and not finished.
    pub slot_rebuilds: bool,
    /// A stand-in pipeline drew (the full one is still building).
    pub stand_in: bool,
    /// A model file the scene draws is still loading.
    pub models_loading: bool,
    /// Params a script sent that the next update applies.
    pub params_pending: bool,
    /// The param registry's revision (any value change bumps it).
    pub param_revision: u64,
    /// Adaptive quality's revision (an effect paused or restored, the render
    /// scale moved: the picture changes).
    pub quality_revision: u64,
    /// What the app said it is still doing ([`ShotHold::wait`]).
    pub app: Vec<String>,
}

/// The answer after a frame.
#[cfg(any(feature = "hooks", test))]
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ReadyState {
    pub ready: bool,
    /// Drawn frames in a row with nothing pending.
    pub settled: u32,
    /// Frames seen, excluding updates that retained the same canvas for pacing.
    pub frame: u64,
    /// Why it isn't ready (empty while it only counts settled frames).
    pub waiting: Vec<String>,
    /// The app's notes ([`ShotHold::note`]).
    pub notes: Vec<(&'static str, String)>,
}

/// Counts the settled frames ([`READY_FRAMES`]).
#[cfg(any(feature = "hooks", test))]
#[derive(Debug, Default)]
pub struct ReadyTracker {
    settled: u32,
    revision: Option<u64>,
    quality: Option<u64>,
    frames: u64,
}

#[cfg(any(feature = "hooks", test))]
impl ReadyTracker {
    fn waiting(&mut self, f: Facts) -> Vec<String> {
        let mut waiting = Vec::new();
        if f.pipelines {
            waiting.push("shaders or pipelines building".to_string());
        }
        if f.slot_rebuilds {
            waiting.push("a shader slot rebuild waiting".to_string());
        }
        if f.stand_in {
            waiting.push("a stand-in material drawn while its own builds".to_string());
        }
        if f.models_loading {
            waiting.push("a model file loading".to_string());
        }
        if f.params_pending {
            waiting.push("params sent and not applied yet".to_string());
        }
        if self.revision != Some(f.param_revision) {
            waiting.push("params changed this frame".to_string());
            self.revision = Some(f.param_revision);
        }
        if self.quality != Some(f.quality_revision) {
            waiting.push("adaptive quality changed the picture".to_string());
            self.quality = Some(f.quality_revision);
        }
        waiting.extend(f.app);
        waiting
    }

    /// One drawn frame.
    pub fn drawn(&mut self, f: Facts, notes: Vec<(&'static str, String)>) -> ReadyState {
        self.frames += 1;
        let waiting = self.waiting(f);
        self.settled = if waiting.is_empty() { self.settled.saturating_add(1) } else { 0 };
        ReadyState { ready: self.settled >= READY_FRAMES, settled: self.settled, frame: self.frames, waiting, notes }
    }

    /// A full queue left the last picture on screen. Keep its notes and both
    /// counters intact on a quiet update: asset-shoot compares their deltas
    /// across a screenshot. New work still invalidates readiness immediately.
    pub fn retained(&mut self, f: Facts) -> Option<ReadyState> {
        let waiting = self.waiting(f);
        if waiting.is_empty() {
            return None;
        }
        self.settled = 0;
        Some(ReadyState { frame: self.frames, waiting, ..ReadyState::default() })
    }

    /// A frame that drew nothing (no GPU device yet, or it was lost): the
    /// count starts again.
    pub fn not_drawn(&mut self, why: &str) -> ReadyState {
        self.frames += 1;
        self.settled = 0;
        ReadyState { ready: false, settled: 0, frame: self.frames, waiting: vec![why.to_string()], notes: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet(rev: u64) -> Facts {
        Facts { param_revision: rev, ..Facts::default() }
    }

    /// The order a param change goes through, frame by frame, as the engine
    /// runs it (hooks queue, applied in the next update, the look's slot
    /// rewrite, the rebuild, a stand-in, the full pipeline): never ready
    /// before READY_FRAMES quiet frames after the last of them, whatever
    /// lands when. No clock: the frames are the steps.
    #[test]
    fn never_ready_before_every_step_of_a_change_has_settled() {
        let mut t = ReadyTracker::default();
        let mut rev = 7;
        // Start-up: the first frame sees a revision it has no record of.
        assert!(!t.drawn(quiet(rev), vec![]).ready);
        for _ in 1..READY_FRAMES {
            assert!(!t.drawn(quiet(rev), vec![]).ready);
        }
        assert!(t.drawn(quiet(rev), vec![]).ready, "settled after {READY_FRAMES} quiet frames");
        // A script sends params: queued (the frame that saw them queued).
        let s = t.drawn(Facts { params_pending: true, ..quiet(rev) }, vec![]);
        assert!(!s.ready && s.waiting.iter().any(|w| w.contains("not applied")));
        // Applied: the revision moves.
        rev += 3;
        assert!(!t.drawn(quiet(rev), vec![]).ready);
        // The look rewrites a slot a frame later: a rebuild waits, then builds
        // with a stand-in drawn, then the full one lands.
        assert!(!t.drawn(Facts { slot_rebuilds: true, ..quiet(rev) }, vec![]).ready);
        for _ in 0..50 {
            assert!(!t.drawn(Facts { pipelines: true, stand_in: true, ..quiet(rev) }, vec![]).ready);
        }
        // The full pipeline landed; the stand-in's flag comes a frame late.
        assert!(!t.drawn(Facts { stand_in: true, ..quiet(rev) }, vec![]).ready);
        for i in 1..READY_FRAMES {
            let s = t.drawn(quiet(rev), vec![]);
            assert!(!s.ready && s.settled == i, "{i}: {s:?}");
        }
        assert!(t.drawn(quiet(rev), vec![]).ready);
        // Adaptive quality pauses an effect or moves the render scale: the
        // picture changes, so the count starts again.
        let s = t.drawn(Facts { quality_revision: 1, ..quiet(rev) }, vec![]);
        assert!(!s.ready && s.settled == 0 && s.waiting.iter().any(|w| w.contains("adaptive quality")), "{s:?}");
        for _ in 1..READY_FRAMES {
            assert!(!t.drawn(Facts { quality_revision: 1, ..quiet(rev) }, vec![]).ready);
        }
        assert!(t.drawn(Facts { quality_revision: 1, ..quiet(rev) }, vec![]).ready);
        // The app says it is still staging: not ready, and the count restarts.
        let s = t.drawn(Facts { app: vec!["the asset isn't placed yet".into()], ..quiet(rev) }, vec![("staging", "sky".into())]);
        assert!(!s.ready && s.settled == 0 && s.notes == vec![("staging", "sky".to_string())]);
    }

    #[test]
    fn a_full_queue_pauses_the_count_and_leaves_a_ready_picture_ready() {
        let mut t = ReadyTracker::default();
        let mut state = t.drawn(quiet(1), vec![]);
        for i in 1..=READY_FRAMES {
            assert!(t.retained(quiet(1)).is_none());
            assert!(!state.ready);
            state = t.drawn(quiet(1), vec![("tier", "high".into())]);
            assert_eq!(state.settled, i);
            assert_eq!(state.frame, u64::from(i) + 1);
        }
        assert!(state.ready);
        for _ in 0..100 {
            assert!(t.retained(quiet(1)).is_none());
        }
        let after = t.drawn(quiet(1), vec![]);
        assert!(after.ready);
        assert_eq!(after.frame - state.frame, u64::from(after.settled - state.settled));
    }

    #[test]
    fn changes_during_a_queue_skip_still_invalidate_a_shot() {
        for changed in [
            quiet(2),
            Facts { quality_revision: 1, ..quiet(1) },
            Facts { params_pending: true, ..quiet(1) },
            Facts { pipelines: true, ..quiet(1) },
            Facts { app: vec!["placing".into()], ..quiet(1) },
        ] {
            let mut t = ReadyTracker::default();
            for _ in 0..READY_FRAMES {
                t.drawn(quiet(1), vec![]);
            }
            assert!(t.drawn(quiet(1), vec![]).ready);
            let s = t.retained(changed).unwrap();
            assert!(!s.ready && s.settled == 0 && !s.waiting.is_empty());
            assert!(!t.drawn(quiet(1), vec![]).ready);
        }
    }

    #[test]
    fn a_lost_device_starts_the_count_again() {
        let mut t = ReadyTracker::default();
        for _ in 0..=READY_FRAMES {
            t.drawn(quiet(1), vec![]);
        }
        assert!(t.drawn(quiet(1), vec![]).ready);
        let s = t.not_drawn("the GPU device is starting");
        assert!(!s.ready && s.waiting == vec!["the GPU device is starting".to_string()]);
        assert!(!t.drawn(quiet(1), vec![]).ready, "one frame after the device came back");
        // Model files loading hold it too.
        for _ in 0..100 {
            assert!(!t.drawn(Facts { models_loading: true, ..quiet(1) }, vec![]).ready);
        }
    }

    #[test]
    fn a_hold_keeps_one_note_per_key_and_empties_each_frame() {
        let mut h = ShotHold::default();
        h.wait("placing");
        h.note("staging", "sweep");
        h.note("staging", "sky");
        let (w, n) = h.take();
        assert_eq!((w, n), (vec!["placing".to_string()], vec![("staging", "sky".to_string())]));
        assert_eq!(h, ShotHold::default());
    }
}
