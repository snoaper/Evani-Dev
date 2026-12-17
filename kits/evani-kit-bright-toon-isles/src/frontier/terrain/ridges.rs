//! Hills continue across page boundaries. The same absolute survey feeds
//! planting, wheels, walkers, distant silhouettes and close-up rock faces.
use super::super::{Definition, survey::ease};
use evani_world_engram::expanse::Ground;

/// Interpolate local displacements at f32 precision only after resolving
/// the absolute lattice cell. The upper bits matter after long journeys.
fn fold(seed: u32, x: f64, z: f64) -> f32 {
    let i = x.floor() as i64;
    let j = z.floor() as i64;
    let at = |i: i64, j: i64| {
        let mut h = (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ (j as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9)
            ^ u64::from(seed);
        h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (h >> 40) as f32 / 16_777_216.
    };
    let u = ease(0., 1., (x - i as f64) as f32);
    let v = ease(0., 1., (z - j as f64) as f32);
    let row = |j| at(i, j) * (1. - u) + at(i.wrapping_add(1), j) * u;
    row(j) * (1. - v) + row(j.wrapping_add(1)) * v
}

pub(in crate::frontier) fn relief(w: &Definition, x: f64, z: f64, margin: f32, g: Ground) -> f32 {
    // Keep an extra lattice interval level beyond each paved edge. The
    // ring's full distance must also be used beyond the collar's last row.
    let d = g.road.min(margin - 16.5).min(g.path * 1.12);
    if d <= 1.5 || g.village >= 0.99 {
        return 0.;
    }
    let seed = w.stream("regional-relief");
    let u = 0.87 * x + 0.49 * z;
    let v = 0.87 * z - 0.49 * x;
    let grain = fold(seed, u / 13., v / 9.);
    let crease = fold(seed ^ 0x330c, x / 29. - z / 53., z / 19. + x / 36.);
    let warp = f64::from(crease - 0.5);
    let spur = fold(seed ^ 0x54d6, u / 48. + 0.31 * warp, v / 31. - 0.19 * warp);
    let range = fold(
        seed ^ 0x23be,
        x / 104. + z / 156.,
        z / 69. - x / 98. + warp * 0.17,
    );
    // Short shoulders rise first, then staggered promontories break the
    // enclosing ridge. Vary their onset so the outcrops do not trace the
    // route like a parallel embankment.
    let toe = 1.5 + 6. * (1. - crease);
    let apron = ease(toe, toe + 11., d) * (0.32 + 3.85 * crease + grain);
    let foot = 4.5 + 8. * (1. - spur);
    let shoulder = ease(foot, foot + 17., d);
    let crown = 0.62 * spur + 0.25 * crease + 0.13 * grain;
    let rise = shoulder * (1.6 + 9.8 * crown);
    let cliff = ease(0.47, 0.68, crown) * ease(foot + 4., foot + 10., d);
    let skyline = ease(15., 65., d) * (3. + 39. * range + 8.5 * (spur - 0.5));
    let profile = match w.style.as_str() {
        // A grass cap on a rounded, steep-sided sandstone bluff.
        "WK01" => apron + 0.64 * rise + 6.4 * cliff + 0.46 * skyline,
        // Broken high terraces and a second tier behind the foothills.
        "WK04" => {
            apron
                + rise
                + 9.6 * cliff
                + 1.24 * skyline
                + 5.3 * ease(0.59, 0.81, spur) * ease(26., 33., d)
        }
        // Broad shelves, left to the block mesher to cut into steps.
        "WK08" => {
            0.8 * apron
                + 0.85 * rise
                + 7.4 * cliff
                + skyline
                + 4.5 * ease(0.41, 0.68, range) * ease(22., 27., d)
        }
        // Long, soft folds on the coastal approach.
        "WK14" => 0.72 * apron + 0.93 * rise + 3.8 * cliff + 0.96 * skyline,
        // High overlapping shoulders keep a silhouette through valley mist.
        _ => 1.18 * apron + rise + 6.8 * cliff + 1.16 * skyline,
    };
    profile * ease(0.99, 0.27, g.village)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontier::{Expanse, survey};

    #[test]
    fn shoulder_outcrops_frame_the_road_without_lifting_routes_or_homes() {
        let source = Definition::parse(
            include_str!("../../../../../apps/bright-toon-isles/world.json"),
            "WK01",
        )
        .unwrap();
        for (style, seed) in [
            ("WK01", 73019),
            ("WK04", 32014),
            ("WK08", 32197),
            ("WK14", 32197),
            ("WK22", 32466),
            ("WK01", 7),
            ("WK01", 42),
        ] {
            let mut w = source.generated(seed).unwrap();
            w.style = style.to_owned();
            let land = Expanse::new(seed);
            let mut flank = [0_f32; 2];
            let mut crests = [0_f32; 3];
            for i in (85..=403).step_by(2) {
                let x = i as f64;
                let centre = land.road_center(x);
                for j in -64_i32..=64 {
                    let z = centre + j as f64;
                    let raw = land.sample(x, z);
                    let g = survey::field(&w, land, x, z);
                    let rise = g.height - raw.height;
                    if raw.road <= 1.5 || raw.path <= 1. || raw.village >= 0.99 {
                        assert_eq!(rise, 0., "grade changed at {x},{z}");
                    }
                    if i < 155 && j.abs() <= 26 {
                        let k = usize::from(j > 0);
                        flank[k] = flank[k].max(rise);
                    }
                    let k = (i - 85) / 108;
                    crests[k] = crests[k].max(rise);
                }
            }
            println!("{style} seed={seed} flank={flank:?} crests={crests:?}");
            assert!(flank.iter().all(|&h| h > 4.));
            assert!(crests.iter().all(|&h| h > 12.));
        }
    }
}
