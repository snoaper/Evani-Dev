//! Point lights (feature `point-lights`, S5-R3): a kit pushes [`Light`]s
//! each frame with [`RenderWorld::draw_light`]; the forward pass adds them to
//! lit meshes, models and skinned models (unlit materials and HUD sprites are
//! unaffected). The tier's `max_point_lights` caps how many are drawn: over
//! it, the lights nearest the camera are kept ([`nearest`]). With `clustered`
//! a compute pass bins them into screen tiles x depth slices so many lights
//! cost little; without it (or on a tier capped at 8 or less) each lit pixel
//! loops over at most [`MAX_LINEAR`].

use crate::world::RenderWorld;

/// Lights the plain (unclustered) path applies per pixel.
pub const MAX_LINEAR: usize = 8;

/// One point light. Its reach ends smoothly at `range` metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub position: [f32; 3],
    /// Linear RGB, usually 0..1; scaled by `intensity`.
    pub color: [f32; 3],
    /// Metres; nothing is lit beyond it.
    pub range: f32,
    /// Brightness multiplier (1 = `color` as given at close range).
    pub intensity: f32,
}

impl Light {
    pub fn new(position: [f32; 3], color: [f32; 3], range: f32, intensity: f32) -> Self {
        Self { position, color, range, intensity }
    }
}

impl RenderWorld {
    /// A point light for this frame. Lights with no range or no intensity
    /// are dropped.
    pub fn draw_light(&mut self, l: Light) {
        if l.range > 0.0 && l.intensity > 0.0 {
            self.lights.push(l);
        }
    }
}

/// The lights to draw this frame: at most `cap` indices into `lights`, the
/// ones whose sphere comes nearest any of `eyes` (distance minus range), in
/// no particular order. No sort or per-frame allocation once the scratch
/// vectors have room.
pub fn nearest(lights: &[Light], eyes: &[[f32; 3]], cap: usize, out: &mut Vec<usize>, scores: &mut Vec<f32>) {
    out.clear();
    scores.clear();
    if lights.len() <= cap {
        out.extend(0..lights.len());
        return;
    }
    if cap == 0 {
        return;
    }
    let score = |l: &Light| {
        let mut best = f32::MAX;
        for e in eyes {
            let d = [l.position[0] - e[0], l.position[1] - e[1], l.position[2] - e[2]];
            best = best.min((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() - l.range);
        }
        best
    };
    out.extend(0..cap);
    scores.extend(lights[..cap].iter().map(score));
    // At the highest tier (256 slots), keep 16 maxima of 16 scores.
    // Rejected lights cost a single comparison. A replacement only changes
    // one block. Scan both levels in slot order so the first slot wins ties.
    let mut blocks = [(0usize, f32::MIN); 16];
    let span = cap.div_ceil(blocks.len()).max(16);
    let blocks = &mut blocks[..cap.div_ceil(span)];
    let scan = |start: usize, values: &[f32]| {
        let mut worst = (start, f32::MIN);
        for (k, &v) in values.iter().enumerate() {
            if v > worst.1 {
                worst = (start + k, v);
            }
        }
        worst
    };
    for (i, chunk) in scores.chunks(span).enumerate() {
        blocks[i] = scan(i * span, chunk);
    }
    let mut candidates = lights.iter().enumerate().skip(cap).map(|(i, l)| (i, score(l)));
    loop {
        let (worst, distance) = blocks.iter().copied().fold(blocks[0], |a, b| if b.1 > a.1 { b } else { a });
        let Some((i, s)) = candidates.find(|&(_, s)| s < distance) else { break };
        out[worst] = i;
        scores[worst] = s;
        let block = worst / span;
        let start = block * span;
        blocks[block] = scan(start, &scores[start..(start + span).min(cap)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_preserves_slot_order_on_rejections_replacements_and_ties() {
        let lamp = |x: f32, range| Light::new([x, 0.0, 0.0], [1.0; 3], range, 1.0);
        let mut pick = Vec::new();
        let mut scores = Vec::new();
        for cap in [1, 8, 16, 17, 31, 64, 255, 256, 257] {
            let mut list: Vec<_> = (0..cap * 4).map(|i| lamp(i as f32, 1.0)).collect();
            nearest(&list, &[[0.0; 3]], cap, &mut pick, &mut scores);
            assert!(pick.iter().copied().eq(0..cap), "all rejections");
            list.reverse();
            nearest(&list, &[[0.0; 3]], cap, &mut pick, &mut scores);
            assert!(pick.iter().copied().eq(cap * 3..cap * 4), "every light replaces a slot");
            list.fill(lamp(4.0, 1.0));
            list[cap..cap * 2].fill(lamp(3.0, 1.0));
            nearest(&list, &[[0.0; 3]], cap, &mut pick, &mut scores);
            assert!(pick.iter().copied().eq(cap..cap * 2), "ties across blocks");
        }
        let list = [lamp(3.0, 1.0), lamp(-3.0, 1.0), lamp(7.0, 5.0), lamp(20.0, 1.0), lamp(21.0, 1.0)];
        nearest(&list, &[[0.0; 3], [20.0, 0.0, 0.0]], 2, &mut pick, &mut scores);
        assert_eq!(pick, [3, 4], "equal scores do not replace, and the second eye counts");
        nearest(&list, &[[0.0; 3]], 2, &mut pick, &mut scores);
        assert_eq!(pick, [0, 1]);
        nearest(&list, &[], 0, &mut pick, &mut scores);
        assert!(pick.is_empty() && scores.is_empty());
        nearest(&list, &[], list.len(), &mut pick, &mut scores);
        assert!(pick.iter().copied().eq(0..list.len()) && scores.is_empty());
        nearest(&[], &[], 8, &mut pick, &mut scores);
        assert!(pick.is_empty() && scores.is_empty());
    }
}
