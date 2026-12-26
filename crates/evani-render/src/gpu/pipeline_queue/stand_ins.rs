//! A model or skin can request the same stand-in every frame. Keep the
//! decision until the pipeline lands or the shader's slot bodies change.

use crate::splice::Spliced;

enum State {
    /// Queued, warming, or awaiting validation. A changed source restarts
    /// the existing job in the pump, without a second request from a draw.
    Pending,
    /// The full shader was small enough at this slot revision.
    Light(u64),
}

/// At most one entry per model/skin and sample count.
pub(super) struct StandIns<K>(Vec<(K, State)>);

impl<K> Default for StandIns<K> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<K: Copy + Eq> StandIns<K> {
    /// Only splice once per decision. Split materials always need a
    /// stand-in, even when its own trimmed source is small.
    pub(super) fn prepare(
        &mut self,
        key: K,
        revision: u64,
        split: bool,
        heavy_bytes: usize,
        splice: impl FnOnce() -> Option<Spliced>,
    ) -> Option<Spliced> {
        if self.0.iter().any(|(k, state)| {
            *k == key
                && match state {
                    State::Pending => true,
                    State::Light(at) => *at == revision,
                }
        }) {
            return None;
        }
        let shader = splice()?;
        if split || shader.source.len() > heavy_bytes {
            Some(shader)
        } else {
            self.finished(key);
            self.0.push((key, State::Light(revision)));
            None
        }
    }

    pub(super) fn pending(&self, key: K) -> bool {
        self.0
            .iter()
            .any(|(k, state)| *k == key && matches!(state, State::Pending))
    }

    pub(super) fn queued(&mut self, key: K) {
        self.finished(key);
        self.0.push((key, State::Pending));
    }

    pub(super) fn finished(&mut self, key: K) {
        self.0.retain(|(k, _)| *k != key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shader(source: &str) -> Option<Spliced> {
        Some(Spliced {
            source: source.into(),
            spans: Vec::new(),
        })
    }

    #[test]
    fn one_slow_stand_in_leaves_the_other_compile_slots_free() {
        let mut builds = StandIns::default();
        let mut splices = 0;
        let mut starts = 0;
        // Draw every frame, including after the warm-up has resolved but
        // validation is still pending. Slot edits go through the same job.
        for frame in 0..120 {
            if builds
                .prepare("model", frame / 40, false, 4, || {
                    splices += 1;
                    shader("heavy")
                })
                .is_some()
            {
                builds.queued("model");
                starts += 1;
            }
        }
        assert_eq!((splices, starts), (1, 1));
        assert!(builds.pending("model"));
        // A failed validation can retry. A successful one is filtered by
        // the installed-pipeline check before prepare is called again.
        builds.finished("model");
        assert!(!builds.pending("model"));
        assert!(
            builds
                .prepare("model", 3, false, 4, || shader("heavy"))
                .is_some()
        );
    }

    #[test]
    fn split_stand_ins_and_background_twins_have_independent_requests() {
        let mut builds = StandIns::default();
        builds.queued("model 4x");
        for key in ["model 1x", "skin 1x", "skin 4x"] {
            assert!(builds.prepare(key, 1, true, 4, || shader("tiny")).is_some());
            builds.queued(key);
        }
        builds.finished("skin 1x");
        for key in ["model 1x", "model 4x", "skin 4x"] {
            assert!(
                builds
                    .prepare(key, 1, true, 4, || panic!("duplicate splice"))
                    .is_none()
            );
        }
        assert!(
            builds
                .prepare("skin 1x", 1, true, 4, || shader("tiny"))
                .is_some()
        );
    }

    #[test]
    fn light_full_shader_is_checked_again_only_after_an_edit() {
        let mut builds = StandIns::default();
        let mut splices = 0;
        for _ in 0..120 {
            assert!(
                builds
                    .prepare("model", 0, false, 4, || {
                        splices += 1;
                        shader("tiny")
                    })
                    .is_none()
            );
        }
        assert_eq!(splices, 1);
        assert!(!builds.pending("model"));
        // A splice error must not suppress a later successful request.
        assert!(builds.prepare("model", 1, false, 4, || None).is_none());
        assert!(
            builds
                .prepare("model", 1, false, 4, || shader("heavy"))
                .is_some()
        );
    }
}
