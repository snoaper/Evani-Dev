//! GPU timestamp intervals can overlap even for successive passes on one
//! encoder. Count their union for quality selection and again within each
//! named graph pass. A pass breakdown can still overlap another row.

use evani_core::overlay::PassTiming;

/// Bound the readback and its scratch together. No per-frame heap storage
/// beyond the overlay's reusable pass list.
pub(crate) const MAX_PAIRS: usize = 64;

/// Sorted by start time, a span contributes only the part after the last
/// covered tick. Do the subtraction before converting to floating point.
fn extend(until: &mut u64, start: u64, end: u64) -> u64 {
    let extra = end.saturating_sub(start.max(*until));
    *until = (*until).max(end);
    extra
}

/// A skipped pass has a zero pair. A written zero-duration or backwards
/// pair keeps its row with zero cost. Missing data keeps the last sample.
pub(crate) fn read(
    names: &[&'static str],
    bytes: &[u8],
    period_ns: f32,
    rows: &mut Vec<PassTiming>,
) -> Option<f32> {
    if names.len() > MAX_PAIRS || bytes.len() != names.len() * 16 {
        return None;
    }
    let mut spans = [(0u64, 0u64, 0usize); MAX_PAIRS];
    let mut used = 0;
    for (&name, pair) in names.iter().zip(bytes.as_chunks::<16>().0) {
        let start = u64::from_le_bytes(pair[..8].try_into().ok()?);
        let end = u64::from_le_bytes(pair[8..].try_into().ok()?);
        if start == 0 && end == 0 {
            continue;
        }
        if used == 0 {
            rows.clear();
        }
        // The overlay lists rows in graph order, independent of GPU order.
        let row = rows.iter().position(|p| p.name == name).unwrap_or_else(|| {
            rows.push(PassTiming { name, gpu_ms: 0.0 });
            rows.len() - 1
        });
        // Normally timestamps arrive in order, so this is just an append.
        let mut i = used;
        while i > 0 && start < spans[i - 1].0 {
            spans[i] = spans[i - 1];
            i -= 1;
        }
        spans[i] = (start, end, row);
        used += 1;
    }
    if used == 0 {
        return None;
    }
    let mut frame_end = 0;
    let mut row_end = [0; MAX_PAIRS];
    let mut total = 0;
    let ms = |ticks: u64| ticks as f32 * period_ns / 1.0e6;
    for &(start, end, row) in &spans[..used] {
        total += extend(&mut frame_end, start, end);
        rows[row].gpu_ms += ms(extend(&mut row_end[row], start, end));
    }
    Some(ms(total))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(spans: &[(u64, u64)]) -> Vec<u8> {
        spans
            .iter()
            .flat_map(|&(a, b)| [a, b])
            .flat_map(u64::to_le_bytes)
            .collect()
    }

    #[test]
    fn overlap_is_counted_once_per_frame_and_per_graph_pass() {
        let base = 1u64 << 57;
        let bytes = encode(&[
            (base + 5, base + 10),
            (base + 4, base + 8),
            (base + 6, base + 9),
            (base + 2, base + 2),
            (base + 12, base + 14),
            (base + 14, base + 17),
            (base + 7, base + 11),
        ]);
        let mut rows = Vec::new();
        let names = ["blur", "shade", "blur", "tiny", "blur", "grade", "shade"];
        assert_eq!(read(&names, &bytes, 500_000.0, &mut rows), Some(6.0));
        assert_eq!(
            rows,
            [
                PassTiming {
                    name: "blur",
                    gpu_ms: 3.5
                },
                PassTiming {
                    name: "shade",
                    gpu_ms: 3.5
                },
                PassTiming {
                    name: "tiny",
                    gpu_ms: 0.0
                },
                PassTiming {
                    name: "grade",
                    gpu_ms: 1.5
                },
            ]
        );
    }

    #[test]
    fn skipped_and_unmapped_passes_do_not_bias_quality_toward_zero() {
        let mut rows = Vec::new();
        assert_eq!(
            read(&["a", "b"], &encode(&[(0, 0), (1, 2)]), 1.0, &mut rows),
            Some(1e-6)
        );
        for bytes in [vec![], vec![0; 15], vec![0; 16]] {
            assert_eq!(read(&["x"], &bytes, 1.0, &mut rows), None);
            assert_eq!(
                rows,
                [PassTiming {
                    name: "b",
                    gpu_ms: 1e-6
                }]
            );
        }
        assert_eq!(
            read(&["wrap"], &encode(&[(9, 2)]), 1.0, &mut rows),
            Some(0.0)
        );
        assert_eq!(
            rows,
            [PassTiming {
                name: "wrap",
                gpu_ms: 0.0
            }]
        );
    }

    #[test]
    fn all_query_counts_match_a_reference_bitmap() {
        let mut state = 17u32;
        let mut next = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            u64::from(state >> 24)
        };
        let mut rows = Vec::new();
        for count in 1..=MAX_PAIRS {
            let mut active = [[false; 256]; 3];
            let mut names = Vec::new();
            let mut spans = Vec::new();
            for i in 0..count {
                names.push(["a", "b", "c"][i % 3]);
                let a = next();
                let b = next();
                spans.push((a, b));
                for t in a..b {
                    active[i % 3][t as usize] = true;
                }
            }
            let total = (0..256).filter(|&t| active.iter().any(|r| r[t])).count();
            assert_eq!(
                read(&names, &encode(&spans), 1.0e6, &mut rows),
                Some(total as f32)
            );
            for row in &rows {
                let busy = &active[match row.name {
                    "a" => 0,
                    "b" => 1,
                    _ => 2,
                }];
                assert_eq!(row.gpu_ms, busy.iter().filter(|&&b| b).count() as f32);
            }
        }
    }
}
