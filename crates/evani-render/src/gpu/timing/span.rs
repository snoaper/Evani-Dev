//! One timestamp pair belongs to one nonempty, contiguous run of passes.
//! Keep the index and readback rules independent of the WebGPU device.

pub(crate) struct Span<'a> {
    target: &'a mut Option<usize>,
    start: Option<u32>,
    end: Option<u32>,
}

impl<'a> Span<'a> {
    pub(crate) fn reserve(target: &'a mut Option<usize>, pair: u32, capacity: u32) -> Option<Self> {
        (*target)?;
        if pair >= capacity {
            // A partial frame can look fast just because its last passes
            // were omitted. Leave the slot free and retry next frame.
            *target = None;
            return None;
        }
        Some(Self {
            target,
            start: Some(pair * 2),
            end: Some(pair * 2 + 1),
        })
    }

    /// A one-pass run has both indices. WebGPU requires at least one
    /// index in a descriptor, so interior passes have no descriptor.
    pub(crate) fn writes(&mut self, last: bool) -> Option<(Option<u32>, Option<u32>)> {
        let start = self.start.take();
        let end = if last { self.end.take() } else { None };
        (start.is_some() || end.is_some()).then_some((start, end))
    }
}

impl Drop for Span<'_> {
    fn drop(&mut self) {
        // An early return before the final pass leaves an unwritten end.
        // Never resolve such a frame as a cheap or zero-cost sample.
        if self.end.is_some() {
            *self.target = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_pair_covers_exactly_the_first_and_last_pass() {
        for count in [1, 2, 3, 8, 30, 256] {
            let mut slot = Some(3);
            {
                let mut span = Span::reserve(&mut slot, 63, 64).unwrap();
                for i in 0..count {
                    let t = span.writes(i + 1 == count);
                    let begin = (i == 0).then_some(126);
                    let end = (i + 1 == count).then_some(127);
                    assert_eq!(
                        t,
                        (begin.is_some() || end.is_some()).then_some((begin, end))
                    );
                }
                assert_eq!(span.writes(true), None);
            }
            assert_eq!(slot, Some(3));
        }
    }

    #[test]
    fn missing_slot_overflow_and_unfinished_runs_never_publish_partial_frames() {
        let mut slot = None;
        assert!(Span::reserve(&mut slot, 0, 64).is_none());
        slot = Some(1);
        assert!(Span::reserve(&mut slot, 64, 64).is_none());
        assert_eq!(slot, None);
        slot = Some(2);
        {
            let mut span = Span::reserve(&mut slot, 0, 64).unwrap();
            assert_eq!(span.writes(false), Some((Some(0), None)));
        }
        assert_eq!(slot, None);
        slot = Some(2);
        assert_eq!(
            Span::reserve(&mut slot, 0, 64).unwrap().writes(true),
            Some((Some(0), Some(1)))
        );
        assert_eq!(slot, Some(2));
    }
}
