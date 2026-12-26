//! Batch the mip rebuild after all level-zero uploads. Each layer has its
//! own chain, and each level sees the final contents of the preceding one.

use super::{MAX_MACRO_LAYERS, covers, mip_levels, mip_rect};

type Rect = [u32; 4];

/// Reuse the rectangle lists across frames. No pixel data is retained.
#[derive(Default)]
pub(crate) struct DirtyLayers([Vec<Rect>; MAX_MACRO_LAYERS as usize]);

impl DirtyLayers {
    pub(crate) fn add(&mut self, layer: u32, rect: Rect) {
        self.0[layer as usize].push(rect);
    }

    /// One pass per dirty layer and level. `full` means the pass may
    /// discard the old attachment contents and skip the scissor.
    pub(crate) fn drain(&mut self, size: u32, mut pass: impl FnMut(usize, u32, &[Rect], bool)) {
        for (layer, rects) in self.0.iter_mut().enumerate() {
            if rects.is_empty() {
                continue;
            }
            // Once the uploads are complete their order no longer matters.
            // Join rows then columns so even wrapped or out-of-order terrain
            // tiles reduce to strips. No sorting on a single edit.
            for axis in [1, 0] {
                if rects.len() == 1 {
                    break;
                }
                rects.sort_unstable_by_key(|r| (r[axis], r[1 - axis]));
                coalesce(rects, size);
            }
            let levels = mip_levels(size);
            let mut k = 1;
            while k < levels && rects.len() > 1 {
                let side = size >> k;
                for r in rects.iter_mut() {
                    *r = mip_rect(*r, 1, side);
                }
                let full = coalesce(rects, side);
                pass(layer, k, rects, full);
                k += 1;
            }
            // The common case is a single patch. Project directly from
            // that patch without writing a rectangle list at every level.
            let source = rects[0];
            for level in k..levels {
                let side = size >> level;
                let r = mip_rect(source, level + 1 - k, side);
                pass(layer, level, &[r], r == [0, 0, side, side]);
            }
            rects.clear();
        }
    }
}

/// Collapse neighbouring runs in place in linear time, only when their
/// union is also a rectangle. Distant edits never force a draw across
/// the untouched area between them.
fn coalesce(rects: &mut Vec<Rect>, side: u32) -> bool {
    let mut count = 0;
    for i in 0..rects.len() {
        let mut r = rects[i];
        while count > 0
            && let Some(joined) = merge(rects[count - 1], r)
        {
            count -= 1;
            r = joined;
        }
        if r == [0, 0, side, side] {
            rects[0] = r;
            rects.truncate(1);
            return true;
        }
        rects[count] = r;
        count += 1;
    }
    rects.truncate(count);
    false
}

fn merge(a: Rect, b: Rect) -> Option<Rect> {
    if covers(a, b) {
        return Some(a);
    }
    if covers(b, a) {
        return Some(b);
    }
    for (axis, other) in [(0, 1), (1, 0)] {
        if a[other] == b[other] && a[other + 2] == b[other + 2] {
            let (left, right) = if a[axis] < b[axis] { (a, b) } else { (b, a) };
            if left[axis] + left[axis + 2] >= right[axis] {
                let mut joined = left;
                joined[axis + 2] = right[axis] + right[axis + 2] - left[axis];
                return Some(joined);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pair_of_patches_has_exactly_the_right_parent_texels() {
        let mut patches = vec![];
        for x in 0..4 {
            for y in 0..4 {
                for w in 1..=4 - x {
                    for h in 1..=4 - y {
                        patches.push([x, y, w, h]);
                    }
                }
            }
        }
        let mut dirty = DirtyLayers::default();
        for &a in &patches {
            for &b in &patches {
                dirty.add(0, a);
                dirty.add(0, b);
                let mut passes = 0;
                dirty.drain(4, |layer, k, rects, full| {
                    passes += 1;
                    assert_eq!((layer, k), (0, passes));
                    let side = 4 >> k;
                    let mut expected = [false; 4];
                    let mut actual = [false; 4];
                    for [x, y, w, h] in [a, b] {
                        for j in y..y + h {
                            for i in x..x + w {
                                expected[((j >> k) * side + (i >> k)) as usize] = true;
                            }
                        }
                    }
                    if full {
                        assert_eq!(rects, [[0, 0, side, side]]);
                    }
                    for &[x, y, w, h] in rects {
                        assert!(w > 0 && h > 0 && x + w <= side && y + h <= side);
                        for j in y..y + h {
                            for i in x..x + w {
                                actual[(j * side + i) as usize] = true;
                            }
                        }
                    }
                    assert_eq!(actual, expected, "{a:?} {b:?} at level {k}");
                });
                assert_eq!(passes, 2);
            }
        }
    }

    #[test]
    fn tile_updates_share_passes_and_full_redraws_skip_loads() {
        let mut dirty = DirtyLayers::default();
        for i in 0..8 {
            dirty.add(1, [i * 256, 0, 256, 256]);
            dirty.add(3, [0, i * 256, 2048, 256]);
        }
        let (mut passes, mut draws, mut full_levels) = (0, 0, 0);
        dirty.drain(2048, |l, k, rects, full| {
            assert!(l == 1 || l == 3);
            assert_eq!(full, l == 3 || k == 11);
            passes += 1;
            draws += rects.len();
            full_levels += usize::from(full);
        });
        assert_eq!((passes, draws, full_levels), (22, 22, 12));
        dirty.drain(2048, |_, _, _, _| panic!("stale patch"));
        dirty.add(0, [0, 0, 1, 1]);
        dirty.drain(1, |_, _, _, _| panic!("1x1 has no mip work"));
    }

    #[test]
    fn wrapped_terrain_pages_keep_the_unwritten_gap() {
        // Cinematic Isles' 13 x 13 window at the origin wraps both axes
        // of a 16 x 16 tile layer. Two other layers get complete masks.
        let mut dirty = DirtyLayers::default();
        for layer in 0..2 {
            dirty.add(layer, [0, 0, 1024, 1024]);
        }
        for z in -6_i32..=6 {
            for x in -6_i32..=6 {
                dirty.add(
                    2,
                    [
                        x.rem_euclid(16) as u32 * 64,
                        z.rem_euclid(16) as u32 * 64,
                        64,
                        64,
                    ],
                );
            }
        }
        let (mut passes, mut draws, mut loads) = (0, 0, 0);
        dirty.drain(1024, |layer, k, rects, full| {
            passes += 1;
            draws += rects.len();
            loads += usize::from(!full);
            if layer == 2 && k == 1 {
                assert_eq!(rects.len(), 4);
                assert_eq!(
                    rects.iter().map(|r| r[2] * r[3]).sum::<u32>(),
                    13 * 13 * 32 * 32
                );
                assert!(rects.iter().all(|r| !covers(*r, [256, 256, 1, 1])));
            }
        });
        assert_eq!((passes, draws, loads), (30, 51, 7));
    }
}
