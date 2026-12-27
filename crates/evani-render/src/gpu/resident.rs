//! The source bank is immutable. Every visible static instance is one u32,
//! independent of the order or number of instances in the previous frame.
//! Ordinary meshes, decals and the view-model tail supply literal records.

use crate::shaders::InstanceRaw;
use std::ops::Range;

pub(crate) const GROUP: usize = 64;
// Avoid a dispatch for small scenes. Cap the GPU source at 8 MiB and the
// edit buffer at 2 MiB. The normal vertex buffer holds the output.
pub(crate) const MIN_ROWS: usize = 4_096;
pub(crate) const MAX_ROWS: usize = 131_072;
const LITERAL: u32 = 1 << 31;
const UNUSED: u32 = u32::MAX;

/// After an oversize direct upload, wait for a substantial drop in visible
/// rows before allocating a smaller storage buffer. Crossing the ceiling by
/// one row must not repeatedly replace the 16 MiB and 8 MiB buffers.
pub(crate) fn eligible(rows: usize, capacity_rows: usize) -> bool {
    (MIN_ROWS..=MAX_ROWS).contains(&rows) && (capacity_rows <= MAX_ROWS || rows <= MAX_ROWS * 3 / 4)
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Update {
    Keep,
    Write(Range<usize>),
    Gather,
}

#[derive(Default)]
pub(crate) struct History {
    last_rows: usize,
    pub(crate) patch: Vec<u32>,
}

impl History {
    pub(crate) fn invalidate(&mut self) {
        self.last_rows = 0;
        self.patch.clear();
    }

    /// The caller invalidates when replacing either the immutable bank or
    /// the destination buffer. A prior literal can never compare equal to
    /// the dynamic sentinel, even if its position hasn't moved.
    pub(crate) fn plan(&mut self, rows: &[InstanceRaw], ids: &[u32], source_len: usize) -> Update {
        let n = rows.len();
        if !(MIN_ROWS..=MAX_ROWS).contains(&n)
            || !(1..=MAX_ROWS).contains(&source_len)
            || ids.is_empty()
            || ids.len() > n
        {
            self.invalidate();
            return Update::Write(0..n);
        }
        // Compare contiguous indices, never all 64 bytes of each record.
        // A short moving run (e.g. a view model) costs less to upload
        // directly than the complete index list and a compute dispatch.
        if self.last_rows == n {
            let old = &mut self.patch[..n];
            let mut first = 0;
            while first < ids.len() && old[first] == ids[first] {
                first += 1;
            }
            if first == n {
                return Update::Keep;
            }
            let mut end = n;
            if ids.len() == n {
                while end > first && old[end - 1] == ids[end - 1] {
                    end -= 1;
                }
            }
            if end - first <= n / 16 {
                for (i, dst) in old[first..end].iter_mut().enumerate() {
                    *dst = ids
                        .get(first + i)
                        .copied()
                        .filter(|&id| (id as usize) < source_len)
                        .unwrap_or(LITERAL);
                }
                return Update::Write(first..end);
            }
        }
        // One queue write. Each lane reads one index, or the top bit plus
        // a vec4 offset into the literal records after the padded indices.
        let padded = n.next_multiple_of(GROUP);
        let budget = 4 * n;
        // If a fully dynamic prefix or tail already breaks the budget,
        // do not assemble the rest of the upload just to throw it away.
        let literals = (budget - padded) / 16;
        if n - ids.len() > literals || ids.iter().take(literals + 1).all(|&id| id == UNUSED) {
            self.invalidate();
            return Update::Write(0..n);
        }
        self.patch.clear();
        self.patch.extend_from_slice(ids);
        self.patch.resize(padded, UNUSED);
        for (i, row) in rows.iter().enumerate() {
            if i < ids.len() && (ids[i] as usize) < source_len {
                continue;
            }
            if self.patch.len() + 16 > budget {
                self.invalidate();
                return Update::Write(0..n);
            }
            self.patch.as_mut_slice()[i] = LITERAL | (self.patch.len() / 4) as u32;
            self.patch
                .extend_from_slice(bytemuck::cast_ref::<_, [u32; 16]>(row));
        }
        self.last_rows = n;
        Update::Gather
    }
}

#[cfg(test)]
#[path = "resident_tests.rs"]
mod tests;
