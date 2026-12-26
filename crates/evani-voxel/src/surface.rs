//! What a texel of a block face shows (docs/VOXEL_STYLE.md S1, S2, S4, S5,
//! S7): whose ramp (the block's own, its accent, its host's, the block below
//! its lip, an overlay's), the place on that ramp (0 shade to 3 highlight)
//! and how strongly the texel glows.
//!
//! Ported from Satoshi's Deep's surface code
//! (`satoshis-deep-voxel` `surface.rs`, the Rust twin of its `voxel.wgsl`
//! `sd_surface`; MIT, the same owner; THIRD_PARTY_NOTICES.md): the PCG hash,
//! the fades, the common cell path (each cell's own tone, the lighter
//! upper-left edge, the dark lower-right seam, four-texel blotches,
//! one-texel grain), all 24 families, the lip, the accent and the four
//! overlays (cracks, moss, soot, stamp). The surface waves use the same
//! rounding on native and wasm for the game's reference texels. The salt
//! uses the block's seed. The block record carries the ramps and looks
//! for an accent, a host, the block below a lip and an overlay in place of
//! their kind ids. A block at its default seed (the game's kind id) has
//! the game's texels exactly, and any other seed is a new variation.
//! The game's belt turning (`facing`) and its detail sliders are
//! left out: the engine draws full detail, unturned.
//!
//! No derivative functions (S6): the screen footprint `w` (texels a screen
//! pixel) is an argument; the library's geometry passes [`FULL`]. Animated
//! families (Molten, Traces, Stripes, a stamp's flicker) take the time in
//! seconds ([`sample_at`]); a still picture is time 0.

use crate::block::{Block, Face, Family, Look, OverlayKind, Ramp};
use crate::size::Size;

/// The game's own rounded full turn and diagonal: kept as its literals (not
/// `TAU` or `FRAC_1_SQRT_2`), or the texels would no longer be the game's.
#[allow(clippy::approx_constant)]
const TURN: f32 = 6.2832;
#[allow(clippy::approx_constant)]
const DIAG: f32 = 0.7071;

// Native f32 trig and wasm give different last bits, even for the same
// seeded block. Match the reference texels (tests/satoshis_deep_texels.rs)
// with the degree 9 sine and degree 10 cosine series on [-pi/4, pi/4],
// evaluating in f64 and rounding once to f32.
fn wave(angle: f32, cosine: bool) -> f32 {
    // Outside this range f32 has already lost sub-radian precision. Use
    // the library's full argument reduction for such large coordinates.
    if angle.abs() >= 16_777_216.0 {
        return if cosine { angle.cos() } else { angle.sin() };
    }
    let a = f64::from(angle);
    let quarters = (a * std::f64::consts::FRAC_2_PI).round_ties_even();
    // Split pi/2 at f32 precision so the first product is exact, even
    // when the angle is very close to a multiple of pi/2.
    const HALF_PI_HI: f64 = std::f32::consts::FRAC_PI_2 as f64;
    const HALF_PI_LO: f64 = -4.371_139_000_186_242_6e-8;
    let x = (a - quarters * HALF_PI_HI) - quarters * HALF_PI_LO;
    let z = x * x;
    let quadrant = (quarters as i32 + i32::from(cosine)) & 3;
    let value = if quadrant & 1 == 0 {
        let tail = 1.0 / 5040.0 - z * (1.0 / 362_880.0);
        x * (1.0 - z * (1.0 / 6.0 - z * (1.0 / 120.0 - z * tail)))
    } else {
        let tail = 1.0 / 40_320.0 - z * (1.0 / 3_628_800.0);
        1.0 - z * (0.5 - z * (1.0 / 24.0 - z * (1.0 / 720.0 - z * tail)))
    };
    (if quadrant < 2 { value } else { -value }) as f32
}

fn sin(angle: f32) -> f32 {
    wave(angle, false)
}

fn cos(angle: f32) -> f32 {
    wave(angle, true)
}

/// Texels a screen pixel for full detail (every fade fully on): Satoshi's
/// Deep's tile pictures use the same.
pub const FULL: f32 = 0.05;

/// The PCG hash (Jarzynski and Olano 2020), as the shader's `sd_pcg`.
fn pcg(v: u32) -> u32 {
    let s = v.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}

/// The shader's `sd_hash`: 0..1 from three whole numbers and a salt.
pub fn hash(a: i32, b: i32, c: i32, salt: u32) -> f32 {
    let h = pcg((c as u32).wrapping_add(pcg((b as u32).wrapping_add(pcg((a as u32).wrapping_add(salt))))));
    (h >> 8) as f32 * (1.0 / 16_777_216.0)
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Detail fades from full at 2.5 screen pixels to nothing at 1 (S5).
pub fn fade(px: f32) -> f32 {
    smoothstep(1.0, 2.5, px)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// The covered share of a texel `w` wide by the band `[lo, hi]` repeating
/// every `period` (an edge or seam line, filtered so it never shimmers).
fn band(x: f32, lo: f32, hi: f32, w: f32, period: f32) -> f32 {
    let h = 0.5 * w.max(1e-3);
    let mut sum = 0.0;
    for i in -1..=1 {
        let c = x + i as f32 * period;
        sum += ((c + h).min(hi) - (c - h).max(lo)).max(0.0);
    }
    (sum / (2.0 * h)).clamp(0.0, 1.0)
}

/// The salt of a face direction: the block's seed and the axis.
pub fn salt(seed: u32, axis: usize) -> u32 {
    seed.wrapping_mul(7919).wrapping_add((axis as u32).wrapping_mul(104_729))
}

/// The face a normal along `axis` with sign `up` (for the y axis) shows.
pub fn face_of(axis: usize, tn: [f32; 3]) -> Face {
    if axis == 1 {
        if tn[1] > 0.0 { Face::Top } else { Face::Bottom }
    } else {
        Face::Side
    }
}

/// Whether a nugget of `size` texels and `shape` covers `local` (Ore).
fn nugget(local: [f32; 2], size: f32, shape: f32) -> bool {
    let f = [local[0].floor(), local[1].floor()];
    if shape > 2.5 {
        // A flake: two texels side by side in the middle row.
        let m = (size * 0.5).floor();
        return f[1] == m && f[0] >= m - 1.0 && f[0] <= m;
    }
    if shape > 1.5 {
        return (f[0] + f[1] - (size - 1.0)).abs() < 0.5;
    }
    if shape > 0.5 {
        let c = [f[0] + 0.5 - size * 0.5, f[1] + 0.5 - size * 0.5];
        return c[0] * c[0] + c[1] * c[1] <= size * size * 0.2;
    }
    true
}

/// The shader's `sd_crystal`: (ramp place, 1 when it glows); place < 0: none.
fn crystal(uv: [f32; 2], cell: [f32; 2], plane: i32, salt: u32, l: &Look) -> (f32, f32) {
    let n = l.n;
    let site = [(uv[0] / cell[0]).floor(), (uv[1] / cell[1]).floor()];
    let (sx, sy) = (site[0] as i32, site[1] as i32);
    if hash(sx, sy, plane, salt + 41) >= n[0] {
        return (-1.0, 0.0);
    }
    let (hw, hh) = (n[1], n[2]);
    let room = [(cell[0] - 2.0 * hw - 1.0).max(0.0), (cell[1] - 2.0 * hh - 1.0).max(0.0)];
    let jitter = [hash(sx, sy, plane, salt + 42) - 0.5, hash(sx, sy, plane, salt + 43) - 0.5];
    let centre = [(site[0] + 0.5) * cell[0] + jitter[0] * room[0], (site[1] + 0.5) * cell[1] + jitter[1] * room[1]];
    let d = [uv[0].floor() + 0.5 - centre[0], uv[1].floor() + 0.5 - centre[1]];
    let ax = d[0].abs();
    let reach = hh * (1.0 - 0.5 * ax / hw.max(0.5));
    if ax > hw || d[1].abs() > reach {
        return (-1.0, 0.0);
    }
    if ax > hw - 1.0 || d[1].abs() > reach - 1.0 {
        // n: density, half width, half height, lit, shaded, outline, glint.
        return (n[5], 0.0);
    }
    if d[0] < 0.0 && d[1] < -0.4 * hh {
        return (n[6], 1.0);
    }
    (if d[0] < 0.0 { n[3] } else { n[4] }, 1.0)
}

/// What a texel shows: whose ramp, where on it (0 shade .. 3 highlight) and
/// how strongly it glows (0: lit like any face).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Texel {
    pub ramp: Ramp,
    pub t: f32,
    pub glow: f32,
}

impl Texel {
    /// Its colour (linear light): the ramp at `t`, between steps.
    pub fn rgb(&self) -> [f32; 3] {
        crate::block::ramp_at(&self.ramp, self.t)
    }
}

/// The game's size tier: 0 Large (and Tiny: its record's look on its own
/// grid), 1 Medium, 2 Fine.
fn tier(size: Size) -> u8 {
    match size {
        Size::Large | Size::Tiny => 0,
        Size::Medium => 1,
        Size::Fine => 2,
    }
}

/// The texel at `p` (metres, world or block space) on a face of `block`
/// with true normal `tn` along `axis`, a screen pixel `w` texels wide, built
/// to `seed`, at time 0: its place on the block's ramps.
pub fn sample(block: &Block, p: [f32; 3], tn: [f32; 3], axis: usize, w: f32, seed: u32) -> Texel {
    sample_at(block, p, tn, axis, w, seed, 0.0)
}

/// [`sample`] at `seconds` (molten rock churns, lights blink, a belt runs,
/// a stamp's glowing marks flicker).
pub fn sample_at(block: &Block, p: [f32; 3], tn: [f32; 3], axis: usize, w: f32, seed: u32, seconds: f32) -> Texel {
    let mut s = Texel { ramp: block.ramp, t: 2.0, glow: 0.0 };
    let time = seconds;
    let face = face_of(axis, tn);
    let mut look: &Look = &block.looks[face.index()];
    let glow = block.glow;
    let g = block.size.texels_per_m() as f32;
    let tier = tier(block.size);
    let tp = [p[0] * g - tn[0] * 0.5, p[1] * g - tn[1] * 0.5, p[2] * g - tn[2] * 0.5];
    let (mut uv, plane) = match axis {
        0 => ([tp[2], -tp[1]], tp[0].floor() as i32),
        2 => ([tp[0], -tp[1]], tp[2].floor() as i32),
        _ => ([tp[0], tp[2]], tp[1].floor() as i32),
    };
    // The ramp the texel takes unless a family says otherwise.
    let mut k: Ramp = block.ramp;
    let host: Ramp = block.host.map_or(block.ramp, |h| h.ramp);
    let mut salt = salt(seed, axis);
    let mut fam = look.family;

    if tier != 0 {
        if fam != Family::Molten {
            look = block.look(face);
            fam = look.family;
        }
    } else {
        if let (Some(lip), Some(below)) = (look.lip, block.lip.as_ref()) {
            let down = uv[1] - (uv[1] / 16.0).floor() * 16.0;
            let edge = lip.min + (hash(uv[0].floor() as i32, plane, 3, salt) * lip.range).floor();
            if down >= edge {
                k = below.ramp;
                look = &below.looks[lip.face.index()];
                fam = look.family;
                // The block below is built to its own seed, moved as far as
                // this block's is from its default.
                salt = self::salt(below.seed.wrapping_add(seed.wrapping_sub(block.seed)), axis);
            }
        }
        if fam == Family::Ore {
            let n = look.n;
            let nc = [(uv[0] / n[0]).floor(), (uv[1] / n[0]).floor()];
            let nug = hash(nc[0] as i32, nc[1] as i32, plane, salt + 11);
            let vc = [(uv[0] / n[3]).floor(), (uv[1] / n[3]).floor()];
            let mut vein = hash(vc[0] as i32, vc[1] as i32, plane, salt + 12);
            if n[7] > 0.0 {
                // A thin diagonal vein stripe.
                let q = (uv[0].floor() + uv[1].floor()).rem_euclid(n[3]);
                vein = if q < n[7] { 1.0 } else { 0.0 };
            }
            if nug < n[1] + n[2] * vein * vein && nugget([uv[0] - nc[0] * n[0], uv[1] - nc[1] * n[0]], n[0], n[6]) {
                s.t = n[4] + n[5] * hash(uv[0].floor() as i32, uv[1].floor() as i32, plane, salt + 13);
                s.glow = glow;
                return s;
            }
            if let Some(h) = block.host.as_ref() {
                k = h.ramp;
                look = &h.looks[face.index()];
                fam = look.family;
            }
        } else if fam == Family::Crystal {
            let (t, gl) = crystal(uv, look.cell, plane, salt, look);
            if t >= 0.0 {
                s.t = t;
                s.glow = glow * gl;
                return s;
            }
            if let Some(h) = block.host.as_ref() {
                k = h.ramp;
                look = &h.looks[face.index()];
                fam = look.family;
            }
        }
    }

    let n = look.n;
    let mut cell = look.cell;
    if look.swap {
        uv = [uv[1], uv[0]];
    }
    if fam == Family::Mottle && hash((uv[0] / 16.0).floor() as i32, (uv[1] / 16.0).floor() as i32, plane, salt + 1) < n[0] {
        cell = [n[1], n[1]];
    }
    let row = (uv[1] / cell[1]).floor();
    let mut shift = look.bond * (row - 2.0 * (row * 0.5).floor());
    if look.shift > 0.0 {
        shift = (hash(row as i32, plane, 17, salt) * look.shift).floor();
    }
    let col = ((uv[0] + shift) / cell[0]).floor();
    let cu = uv[0] + shift - col * cell[0];
    let cv = uv[1] - row * cell[1];
    let tex = [uv[0].floor() as i32, uv[1].floor() as i32];

    if fam == Family::Molten {
        let nn = if tier != 2 { if tier == 0 { 4.0 } else { 2.0 } } else { 1.0 };
        let big = nn * n[8];
        let bx = (uv[0] / big).floor();
        let by = (uv[1] / big).floor();
        let ph0 = hash(bx as i32, by as i32, plane, salt + 7);
        let slow = 0.5 + 0.5 * sin(time * (n[5] + n[6] * ph0) + ph0 * TURN);
        let ph = hash((uv[0] / nn).floor() as i32, (uv[1] / nn).floor() as i32, plane, salt);
        let pulse = 0.5 + 0.5 * sin(time * (n[7] + ph) + ph * TURN);
        let hot = hash(tex[0], tex[1], plane, salt + 5) - 0.5;
        let crust = if tier == 0 { band(uv[0] - bx * big, big - 1.0, big, w, big).max(band(uv[1] - by * big, big - 1.0, big, w, big)) } else { 0.0 };
        s.t = n[0] + n[1] * slow + n[2] * pulse * pulse + hot * n[3] * fade(1.0 / w) - n[4] * crust;
        s.glow = glow;
        return s;
    }

    let cell_px = cell[0].min(cell[1]) / w;
    let mut d = (hash(col as i32, row as i32, plane, salt) * 2.0 - 1.0) * look.tone * fade(cell_px);
    if look.line > 0.0 {
        let hi = band(cu, 0.0, look.line, w, cell[0]).max(band(cv, 0.0, look.line, w, cell[1]));
        let seam = band(cu, cell[0] - look.line, cell[0], w, cell[0]).max(band(cv, cell[1] - look.line, cell[1], w, cell[1]));
        d += look.edge * hi * (1.0 - seam) - look.seam * seam;
    }
    d += (hash(tex[0] >> 2, tex[1] >> 2, plane, salt + 2) * 2.0 - 1.0) * look.blotch * fade(4.0 / w);
    let grain = hash(tex[0], tex[1], plane, salt + 3);
    let fine = fade(1.0 / w);
    d += (grain * 2.0 - 1.0) * look.grain * fine;
    let mut base = 2.0;
    // Whose ramp the texel takes: the look's own, or its accent.
    let acc = look.accent.unwrap_or(k);
    let mut kk = k;
    let c = Cell { uv, cu, cv, cell, tex, plane, salt, w, fine, time, glow };
    match fam {
        Family::Shingle => {
            d += (cv / cell[1] - 0.5) * n[0];
            if n[1] > 0.0 {
                // A rounded barrel tile: lit across its middle, shaded at its
                // sides, a little more on the right (light from the left).
                let x = (cu.floor() + 0.5) / cell[0] * 2.0 - 1.0;
                d += (n[1] * (0.5 - x * x) - n[1] * 0.3 * x) * fade(cell[0] / w);
            }
        }
        Family::Grain => d += (hash((uv[0] / n[0]).floor() as i32, row as i32, plane, salt + 4) * 2.0 - 1.0) * n[1] * fade(n[0] / w),
        Family::Tufts => d += ((if grain > n[1] { n[0] } else { 0.0 }) - (if grain < n[3] { n[2] } else { 0.0 })) * fine,
        Family::Speckle => {
            if n[0] > 0.0 {
                let gc = [(uv[0] / n[1]).floor(), (uv[1] / n[1]).floor()];
                if hash(gc[0] as i32, gc[1] as i32, plane, salt + 21) < n[0] {
                    d += n[2] * fade(n[1] / w);
                }
            }
        }
        Family::Strata => {
            d += (hash(row as i32, plane, 31, salt) * 2.0 - 1.0) * n[0] * fade(cell[1] / w);
            d += (if hash(tex[0], tex[1], plane, salt + 32) < n[1] { n[2] } else { 0.0 }) * fine;
            d += (0.5 - cu / cell[0]) * n[3] * fade(cell_px);
        }
        Family::Blobs => base = blobs(&c, &n, &mut s),
        Family::Pits => pits(&c, &n, &mut s, &mut d, &mut base, &mut kk, acc),
        Family::Flecks => {
            let fc = [(uv[0] / n[0]).floor(), (uv[1] / n[0]).floor()];
            let h = hash(fc[0] as i32, fc[1] as i32, plane, salt + 71);
            let shown = fade(n[0] / w);
            if h < n[1] {
                base = mix(2.0, n[3], shown);
            } else if h > 1.0 - n[2] {
                base = mix(2.0, n[4], shown);
            }
        }
        Family::Gills => d += (0.5 - cv / cell[1]) * n[0],
        Family::Plates => plates(&c, &n, &mut d, &mut base, &mut kk, acc),
        Family::Slots => slots(&c, &n, &mut s, &mut base, &mut kk, acc),
        Family::Traces => traces(&c, &n, &mut s, &mut d, &mut base, &mut kk, acc),
        Family::Stripes => stripes(&c, &n, &mut d, &mut base, &mut kk, acc),
        Family::Veins => veins(&c, &n, &mut s, &mut d, &mut base, &mut kk, acc),
        Family::Facets => base = facets(&c, &n, &mut s),
        Family::Rings => rings(&c, &n, &mut d, &mut base),
        Family::Weave => weave(&c, &n, &mut d, &mut base),
        Family::Spines => spines(&c, &n, &mut d, &mut base, &mut kk, [acc, k, host]),
        Family::Mottle | Family::Cobble | Family::Courses | Family::Ore | Family::Molten | Family::Crystal => {}
    }
    s.ramp = kk;
    s.t = base + d;

    if let (Some(ov), 0) = (look.overlay, tier) {
        let on = ov.n;
        match ov.kind {
            OverlayKind::Cracks => {
                let cg = on[0];
                let (gx, gy) = ((uv[0] / cg).floor(), (uv[1] / cg).floor());
                let (fx, fy) = (uv[0] / cg - gx, uv[1] / cg - gy);
                let (ix, iy) = (gx as i32, gy as i32);
                let mut crack = false;
                if hash(ix, iy, plane, salt + 83) < on[1] {
                    let y0 = (gy + 0.5) * cg + (hash(ix, iy, plane, salt + 82) - 0.5) * ov.wander;
                    let y1 = (gy + 0.5) * cg + (hash(ix + 1, iy, plane, salt + 82) - 0.5) * ov.wander;
                    crack = (uv[1] - mix(y0, y1, fx).floor() - 0.5).abs() < 0.5;
                }
                if !crack && hash(ix, iy, plane, salt + 85) < on[2] {
                    let x0 = (gx + 0.5) * cg + (hash(ix, iy, plane, salt + 84) - 0.5) * ov.wander;
                    let x1 = (gx + 0.5) * cg + (hash(ix, iy + 1, plane, salt + 84) - 0.5) * ov.wander;
                    crack = (uv[0] - mix(x0, x1, fy).floor() - 0.5).abs() < 0.5;
                }
                if crack {
                    s.t = mix(s.t, on[3], fade(1.0 / w));
                }
            }
            OverlayKind::Moss if face != Face::Bottom => {
                let pc = [(uv[0] / on[0]).floor(), (uv[1] / on[0]).floor()];
                let hc = [(uv[0] / (on[0] * 0.5)).floor(), (uv[1] / (on[0] * 0.5)).floor()];
                let m = 0.65 * hash(pc[0] as i32, pc[1] as i32, plane, salt + 91) + 0.35 * hash(hc[0] as i32, hc[1] as i32, plane, salt + 92);
                let mut cover = on[1];
                if face == Face::Side {
                    let down = uv[1] - (uv[1] / 16.0).floor() * 16.0;
                    cover = on[1] * (1.0 - down / on[2].max(1.0));
                }
                if m < cover {
                    s.ramp = ov.ramp;
                    s.t = mix(s.t, on[3] + 1.4 * hash(tex[0], tex[1], plane, salt + 93), fade(on[0] / w));
                }
            }
            OverlayKind::Moss => {}
            OverlayKind::Soot => {
                // Soot streaks down a side from its top; a top all over.
                let mut soot = 0.0;
                if face == Face::Side {
                    let down = uv[1] - (uv[1] / 16.0).floor() * 16.0;
                    let col = (uv[0] / on[1].max(1.0)).floor();
                    let strength = hash(col as i32, 0, plane, salt + 191);
                    soot = strength * (1.0 - down / on[0].max(1.0)).max(0.0);
                } else if face == Face::Top {
                    soot = 0.65;
                }
                if soot > 0.0 {
                    let m = soot * (0.55 + 0.45 * hash(tex[0] >> 1, tex[1] >> 2, plane, salt + 192));
                    if m > 0.5 {
                        s.ramp = ov.ramp;
                        s.t = on[3] + 1.2 * (1.0 - m) + 0.3 * (hash(tex[0], tex[1], plane, salt + 193) - 0.5);
                    } else {
                        s.t -= on[2] * m * 2.0;
                    }
                }
            }
            OverlayKind::Stamp => {
                // A 16 by 16 mark on every face: own shade, accent, or the
                // overlay's ramp (glowing when the block glows).
                let (bx, by) = (uv[0].floor().rem_euclid(16.0) as usize, uv[1].floor().rem_euclid(16.0) as usize);
                let speck = (hash(tex[0], tex[1], plane, salt + 151) * 2.0 - 1.0) * 0.15 * fade(1.0 / w);
                match ov.code(bx, by) {
                    1 => {
                        s.ramp = k;
                        s.t = on[1] + speck;
                    }
                    2 => {
                        s.ramp = look.accent.unwrap_or(k);
                        s.t = on[2] + speck + if bx == 0 || by == 0 { 0.3 } else { 0.0 };
                    }
                    3 => {
                        s.ramp = ov.ramp;
                        let h = hash((bx >> 1) as i32, (by >> 1) as i32, plane, salt + 152);
                        let flick = 0.5 + 0.5 * sin(time * (3.0 + 2.0 * h) + h * TURN);
                        s.t = on[3] + ov.wander * (flick - 0.5) + speck;
                        if glow > 0.0 {
                            s.glow = glow;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    s
}

/// The place on the ramp of the texel at `p` ([`sample`]'s `t`): what the
/// first port (Mottle only) answered, kept for callers that need one ramp.
pub fn texel(block: &Block, p: [f32; 3], tn: [f32; 3], axis: usize, w: f32, seed: u32) -> f32 {
    sample(block, p, tn, axis, w, seed).t
}

/// Where a texel is in its look's cells: what the family arms read.
struct Cell {
    uv: [f32; 2],
    cu: f32,
    cv: f32,
    cell: [f32; 2],
    tex: [i32; 2],
    plane: i32,
    salt: u32,
    w: f32,
    fine: f32,
    time: f32,
    glow: f32,
}

/// Blobs: round blobs or leaves on a ground; the ramp place.
fn blobs(c: &Cell, n: &[f32; 12], s: &mut Texel) -> f32 {
    let (uv, plane, salt) = (c.uv, c.plane, c.salt);
    let site = [(uv[0] / n[0]).floor(), (uv[1] / n[0]).floor()];
    let tc = [uv[0].floor() + 0.5, uv[1].floor() + 0.5];
    let mut best = 99.0;
    let mut q = [0.0f32; 2];
    let mut rib = 9.0f32;
    for j in -1..=1 {
        for i in -1..=1 {
            let cc = [site[0] + i as f32, site[1] + j as f32];
            let (cx, cy) = (cc[0] as i32, cc[1] as i32);
            if hash(cx, cy, plane, salt + 51) < n[1] {
                let off = [hash(cx, cy, plane, salt + 52) - 0.5, hash(cx, cy, plane, salt + 53) - 0.5];
                let centre = [(cc[0] + 0.5) * n[0] + off[0] * n[0] * 0.6, (cc[1] + 0.5) * n[0] + off[1] * n[0] * 0.6];
                let r = n[2] * (0.7 + 0.6 * hash(cx, cy, plane, salt + 54));
                let e = [(tc[0] - centre[0]) / r, (tc[1] - centre[1]) / r];
                let mut e2 = e[0] * e[0] + e[1] * e[1];
                let mut b = 9.0;
                if n[7] > 0.5 {
                    // A leaf: a narrow oval along one of four directions.
                    let dir = (hash(cx, cy, plane, salt + 55) * 4.0).floor();
                    let v = if dir < 0.5 {
                        [DIAG, DIAG]
                    } else if dir < 1.5 {
                        [DIAG, -DIAG]
                    } else if dir < 2.5 {
                        [1.0, 0.0]
                    } else {
                        [0.0, 1.0]
                    };
                    let a = e[0] * v[0] + e[1] * v[1];
                    b = (e[0] * v[1] - e[1] * v[0]) / 0.55;
                    e2 = a * a + b * b;
                }
                if e2 < best {
                    best = e2;
                    q = e;
                    rib = b.abs();
                }
            }
        }
    }
    let shown = fade(n[2] / c.w);
    if best < 1.0 {
        if n[5] > 0.5 {
            s.glow = c.glow;
        }
        mix(2.0, n[3] - n[6] * (q[0] + q[1]) * 0.5 - if rib < 0.3 && best < 0.6 { 0.6 } else { 0.0 }, shown)
    } else {
        mix(2.0, n[4], shown)
    }
}

/// Pits: pores, some hot (their floor glows in the accent).
fn pits(c: &Cell, n: &[f32; 12], s: &mut Texel, d: &mut f32, base: &mut f32, kk: &mut Ramp, acc: Ramp) {
    let (uv, plane, salt, tex) = (c.uv, c.plane, c.salt, c.tex);
    let site = [(uv[0] / n[0]).floor(), (uv[1] / n[0]).floor()];
    let (sx, sy) = (site[0] as i32, site[1] as i32);
    if hash(sx, sy, plane, salt + 61) < n[1] {
        let r = n[2] * (0.75 + 0.5 * hash(sx, sy, plane, salt + 62));
        let room = (n[0] - 2.0 * r - 1.0).max(0.0);
        let off = [hash(sx, sy, plane, salt + 63) - 0.5, hash(sx, sy, plane, salt + 64) - 0.5];
        let centre = [(site[0] + 0.5) * n[0] + off[0] * room, (site[1] + 0.5) * n[0] + off[1] * room];
        let e = [(uv[0].floor() + 0.5 - centre[0]) / r, (uv[1].floor() + 0.5 - centre[1]) / r];
        let e2 = e[0] * e[0] + e[1] * e[1];
        if e2 < 0.6 && n[4] > 0.0 && hash(sx, sy, plane, salt + 65) < n[4] {
            // A hot pit: its floor glows in the accent ramp (cinder).
            *kk = acc;
            *base = n[5] + 0.5 * (hash(tex[0], tex[1], plane, salt + 66) - 0.5);
            *d *= 0.25;
            s.glow = c.glow;
        } else if e2 < 1.0 {
            *d += (0.5 * e[1] - 1.0) * n[3] * fade(r / c.w);
        }
    }
}

/// Plates: brushing, trim, brackets, rust near the seams, rivets.
fn plates(c: &Cell, n: &[f32; 12], d: &mut f32, base: &mut f32, kk: &mut Ramp, acc: Ramp) {
    let (uv, plane, salt, tex, cell) = (c.uv, c.plane, c.salt, c.tex, c.cell);
    let (ci, cj) = (c.cu.floor(), c.cv.floor());
    let e = ci.min(cell[0] - 1.0 - ci).min(cj).min(cell[1] - 1.0 - cj);
    if n[4] > 0.0 {
        let off = (hash(tex[1], plane, 7, salt + 102) * n[5]).floor();
        *d += (hash(((uv[0] + off) / n[5]).floor() as i32, tex[1], plane, salt + 101) * 2.0 - 1.0) * n[4] * c.fine;
    }
    if n[6] > 0.0 && e < n[6] {
        *kk = acc;
        *base = n[7];
    }
    if n[8] > 0.0 {
        let near_x = ci < n[8] || ci >= cell[0] - n[8];
        let near_y = cj < n[8] || cj >= cell[1] - n[8];
        let rim = ci < 2.0 || ci >= cell[0] - 2.0 || cj < 2.0 || cj >= cell[1] - 2.0;
        if near_x && near_y && rim {
            *kk = acc;
            *base = n[7];
        }
    }
    if n[9] > 0.0 && e < n[11] && hash(tex[0], tex[1], plane, salt + 105) < n[9] * (1.0 - e / n[11].max(1.0)) {
        *kk = acc;
        *base = n[10] + 0.6 * hash(tex[0], tex[1], plane, salt + 106);
    }
    if n[0] > 0.5 {
        // The rivet nearest this texel: corners, the middle, or a row along
        // the top and bottom of the plate.
        let mut at = [cell[0] * 0.5, cell[1] * 0.5];
        if n[0] < 1.5 || n[0] > 2.5 {
            at[0] = if ci + 0.5 < cell[0] * 0.5 { n[2] } else { cell[0] - n[2] };
            at[1] = if cj + 0.5 < cell[1] * 0.5 { n[2] } else { cell[1] - n[2] };
        }
        if n[0] > 2.5 {
            let last = ((cell[0] - 2.0 * n[2]) / n[1].max(1.0)).floor();
            at[0] = n[2] + ((ci + 0.5 - n[2]) / n[1].max(1.0) + 0.5).floor().clamp(0.0, last) * n[1];
        }
        let r = [ci + 0.5 - at[0], cj + 0.5 - at[1]];
        if r[0].abs() < 0.75 && r[1].abs() < 0.75 {
            *base = n[3];
            *d *= 0.3;
        } else if (r[0] - 1.0).abs() < 0.75 && (r[1] - 1.0).abs() < 0.75 {
            *d -= 0.9 * c.fine;
        }
    }
}

/// Slots: louvres, upright bars or a grate, in a frame.
fn slots(c: &Cell, n: &[f32; 12], s: &mut Texel, base: &mut f32, kk: &mut Ramp, acc: Ramp) {
    let (uv, plane, salt, tex) = (c.uv, c.plane, c.salt, c.tex);
    let (bx, by) = (uv[0].floor().rem_euclid(16.0), uv[1].floor().rem_euclid(16.0));
    let fr = n[3];
    if bx < fr || by < fr || bx >= 16.0 - fr || by >= 16.0 - fr {
        *kk = acc;
        *base = n[7] + if bx < 1.0 || by < 1.0 { 0.6 } else if bx >= 15.0 || by >= 15.0 { -0.6 } else { 0.0 };
        return;
    }
    let (ix, iy) = (bx - fr, by - fr);
    let (p, o) = (n[1].max(1.0), n[2]);
    let mut hole = -1.0;
    if n[0] < 0.5 {
        let q = iy.rem_euclid(p);
        if q < o {
            hole = q / o.max(1.0);
        } else {
            *base = if q < o + 1.0 { n[5] } else { n[6] };
        }
    } else if n[0] < 1.5 {
        let q = ix.rem_euclid(p);
        if q < o {
            hole = hash(tex[0], tex[1], plane, salt + 107);
        } else {
            *base = if q < o + 1.0 { n[5] } else { n[6] };
        }
    } else {
        let (qx, qy) = (ix.rem_euclid(p), iy.rem_euclid(p));
        if qx < o && qy < o {
            hole = hash(tex[0], tex[1], plane, salt + 107);
        } else {
            *base = if qx >= o && qy >= o { n[5] } else { n[6] };
        }
    }
    if hole >= 0.0 {
        *base = n[4] + n[9] * hole;
        if n[8] > 0.5 {
            s.glow = c.glow;
        }
    }
}

/// Traces: circuit traces, rows of lights or lines of text.
#[allow(clippy::too_many_arguments)]
fn traces(c: &Cell, n: &[f32; 12], s: &mut Texel, d: &mut f32, base: &mut f32, kk: &mut Ramp, acc: Ramp) {
    let (uv, plane, salt, tex) = (c.uv, c.plane, c.salt, c.tex);
    let (bx, by) = (uv[0].floor().rem_euclid(16.0), uv[1].floor().rem_euclid(16.0));
    let fr = n[8];
    *base = n[3];
    let shown = fade(1.0 / c.w);
    if fr > 0.0 && (bx < fr || by < fr || bx >= 16.0 - fr || by >= 16.0 - fr) {
        *base = n[9] + if bx < 1.0 || by < 1.0 { 0.5 } else if bx >= 15.0 || by >= 15.0 { -0.5 } else { 0.0 };
    } else if n[0] < 0.5 {
        let g = n[1].max(2.0);
        let ctr = (g * 0.5).floor();
        let (i, j) = ((uv[0] / g).floor() as i32, (uv[1] / g).floor() as i32);
        let (lx, ly) = (uv[0].floor() - i as f32 * g, uv[1].floor() - j as f32 * g);
        let right = |a: i32, b: i32| hash(a, b, plane, salt + 111) < n[2];
        let down = |a: i32, b: i32| hash(a, b, plane, salt + 112) < n[2];
        let linked = right(i, j) || right(i - 1, j) || down(i, j) || down(i, j - 1);
        let pad = linked && (lx == ctr || lx == ctr - 1.0) && (ly == ctr || ly == ctr - 1.0);
        let trace = (ly == ctr && ((lx >= ctr && right(i, j)) || (lx < ctr && right(i - 1, j)))) || (lx == ctr && ((ly >= ctr && down(i, j)) || (ly < ctr && down(i, j - 1))));
        if pad && hash(i, j, plane, salt + 113) < n[7] {
            *kk = acc;
            *base = mix(*base, n[6], shown);
            s.glow = c.glow;
        } else if pad {
            *base = mix(*base, n[5], shown);
        } else if trace {
            *base = mix(*base, n[4], shown);
        }
    } else if n[0] < 1.5 {
        let r = n[11].max(2.0);
        let ry = uv[1].floor().rem_euclid(r);
        let g = n[1].max(1.0);
        if ry < 1.0 {
            *d -= 0.5;
        } else if ry == (r * 0.5).floor() && uv[0].floor().rem_euclid(g) == 0.0 && (1.0..15.0).contains(&bx) {
            let (lx, ly) = ((uv[0] / g).floor() as i32, (uv[1] / r).floor() as i32);
            let ph = hash(lx, ly, plane, salt + 121);
            let step = (c.time * n[10] * (0.5 + ph) + ph * 7.0).floor() as i32;
            if hash(lx, ly.wrapping_add(step.wrapping_mul(131)), plane, salt + 122) < n[2] {
                *kk = acc;
                *base = mix(*base, n[6], shown);
                s.glow = c.glow;
            } else {
                *base = mix(*base, n[5], shown);
            }
        }
    } else {
        let r = n[11].max(2.0);
        let li = ((uv[1] / r).floor() + (c.time * n[10]).floor()) as i32;
        let len = 3.0 + (hash(li, (uv[0] / 16.0).floor() as i32, plane, salt + 131) * (13.0 - 2.0 * fr)).floor();
        let gap = hash((uv[0] / 3.0).floor() as i32, li, plane, salt + 132) < 0.25;
        if uv[1].floor().rem_euclid(r) == 0.0 && bx - fr < len && !gap && hash(tex[0], li, plane, salt + 133) < n[2] {
            *kk = acc;
            *base = mix(*base, n[6], shown);
            s.glow = c.glow;
        }
    }
}

/// Stripes: painted stripes, chevrons, bands with tie marks, a checker, a
/// pipe.
fn stripes(c: &Cell, n: &[f32; 12], d: &mut f32, base: &mut f32, kk: &mut Ramp, acc: Ramp) {
    let uv = c.uv;
    let bx = uv[0].floor().rem_euclid(16.0);
    let v = (uv[1] - c.time * n[5]).floor();
    let p = n[1].max(1.0);
    *base = n[3];
    let shown = fade(p / c.w);
    if n[6] > 0.0 && (bx < n[6] || bx >= 16.0 - n[6]) {
        *base = n[7] + if bx < 1.0 { 0.6 } else if bx >= 15.0 { -0.6 } else { 0.0 };
    } else if n[0] < 0.5 {
        if (uv[0].floor() + v).rem_euclid(p) < n[2] * p {
            *kk = acc;
            *base = mix(*base, n[4], shown);
        }
    } else if n[0] < 1.5 {
        if (v + (bx - 7.5).abs()).rem_euclid(p) < n[2] * p {
            *kk = acc;
            *base = mix(*base, n[4], shown);
        }
    } else if n[0] < 2.5 {
        let q = v.rem_euclid(p);
        if (q + 0.5 - p * 0.5).abs() < n[2] * p * 0.5 {
            *kk = acc;
            *base = n[4];
            if n[8] > 0.0 && uv[0].floor().rem_euclid(n[8]) == 0.0 {
                *base = mix(*base, n[9], fade(1.0 / c.w));
            }
        }
    } else if n[0] > 3.5 {
        // A two-tone checker: every other square in the accent ramp.
        if ((uv[0] / p).floor() + (v / p).floor()).rem_euclid(2.0) > 0.5 {
            *kk = acc;
            *base = mix(*base, n[4], shown);
        }
    } else {
        let q = v.rem_euclid(p);
        if q < n[2] * p {
            *kk = acc;
            *base = n[4];
            if n[11] > 0.0 && q == (n[2] * p * 0.5).floor() && uv[0].floor().rem_euclid(n[11]) == 1.0 {
                *base += 0.8 * fade(1.0 / c.w);
            }
        }
        let r = ((bx + 0.5) / 16.0 - 0.4) / 0.6;
        *d += n[10] * (0.5 - r * r);
    }
}

/// Veins: a web of veins between irregular cells (in the accent when the
/// look has one: lava's cracks through cooled rock).
#[allow(clippy::too_many_arguments)]
fn veins(c: &Cell, n: &[f32; 12], s: &mut Texel, d: &mut f32, base: &mut f32, kk: &mut Ramp, acc: Ramp) {
    let (uv, plane, salt, tex) = (c.uv, c.plane, c.salt, c.tex);
    let site = n[0].max(2.0);
    let mut wuv = uv;
    if n[9] > 0.0 {
        // Bent by a slow wave: curved veins (marble).
        wuv = [uv[0] + n[9] * sin(uv[1].floor() * 0.23 + plane as f32 * 0.37), uv[1] + n[9] * sin(uv[0].floor() * 0.19 + 1.3)];
    }
    let tc = [wuv[0].floor() + 0.5, wuv[1].floor() + 0.5];
    let sc = [(wuv[0] / site).floor(), (wuv[1] / site).floor()];
    let (mut d1, mut d2) = (99.0f32, 99.0f32);
    let mut near = (0i32, 0i32);
    let mut next = (0i32, 0i32);
    for j in -1..=1 {
        for i in -1..=1 {
            let cc = [sc[0] + i as f32, sc[1] + j as f32];
            let (cx, cy) = (cc[0] as i32, cc[1] as i32);
            let at = [(cc[0] + 0.1 + 0.8 * hash(cx, cy, plane, salt + 141)) * site, (cc[1] + 0.1 + 0.8 * hash(cx, cy, plane, salt + 142)) * site];
            let dd = ((tc[0] - at[0]).powi(2) + (tc[1] - at[1]).powi(2)).sqrt();
            if dd < d1 {
                d2 = d1;
                d1 = dd;
                next = near;
                near = (cx, cy);
            } else if dd < d2 {
                d2 = dd;
                next = (cx, cy);
            }
        }
    }
    if n[10] > 0.0 {
        *d += (hash(near.0, near.1, plane, salt + 144) * 2.0 - 1.0) * n[10] * fade(site / c.w);
    }
    let mut edge = (d2 - d1) * 0.5;
    // Only a share of the joints carry a vein (marble's open lines).
    if n[11] > 0.0 && hash(near.0 + next.0, near.1 + next.1, (near.0 - next.0).abs() + 3 * (near.1 - next.1).abs(), salt + 145) >= n[11] {
        edge = 99.0;
    }
    let shown = fade(n[1] / c.w);
    *base = n[6];
    if hash(tex[0], tex[1], plane, salt + 143) < n[7] {
        *base = mix(*base, n[8], fade(1.0 / c.w));
    }
    if edge < n[1] * 0.5 {
        *kk = acc;
        *base = mix(*base, n[2], shown);
        if n[5] > 0.5 {
            s.glow = c.glow;
        }
    } else if edge < n[1] * 0.5 + n[3] {
        *base = mix(*base, n[4], shown);
    }
}

/// Facets: flat facets between straight ridges, each shaded across its own
/// slope; a share crossed by a sharp diagonal glint. The ramp place.
fn facets(c: &Cell, n: &[f32; 12], s: &mut Texel) -> f32 {
    let (uv, plane, salt) = (c.uv, c.plane, c.salt);
    let site = n[0].max(2.0);
    let tc = [uv[0].floor() + 0.5, uv[1].floor() + 0.5];
    let sc = [(uv[0] / site).floor(), (uv[1] / site).floor()];
    let (mut d1, mut d2) = (99.0f32, 99.0f32);
    let mut near = (0i32, 0i32);
    let mut at = [0.0f32; 2];
    for j in -1..=1 {
        for i in -1..=1 {
            let cc = [sc[0] + i as f32, sc[1] + j as f32];
            let (cx, cy) = (cc[0] as i32, cc[1] as i32);
            let a = [(cc[0] + 0.15 + 0.7 * hash(cx, cy, plane, salt + 201)) * site, (cc[1] + 0.15 + 0.7 * hash(cx, cy, plane, salt + 202)) * site];
            let dd = ((tc[0] - a[0]).powi(2) + (tc[1] - a[1]).powi(2)).sqrt();
            if dd < d1 {
                d2 = d1;
                d1 = dd;
                near = (cx, cy);
                at = a;
            } else if dd < d2 {
                d2 = dd;
            }
        }
    }
    let o = [tc[0] - at[0], tc[1] - at[1]];
    let ang = hash(near.0, near.1, plane, salt + 203) * TURN;
    let shown = fade(1.0 / c.w);
    let mut base = n[2] + n[1] * (o[0] * cos(ang) + o[1] * sin(ang)) / site * fade(site / c.w);
    if n[7] > 1.5 {
        s.glow = c.glow;
    }
    if (d2 - d1) * 0.5 < n[4] * 0.5 {
        base = mix(base, n[3], shown);
        if n[7] > 0.5 {
            s.glow = c.glow;
        }
    } else if hash(near.0, near.1, plane, salt + 204) < n[5] && (o[0] + o[1]).abs() < 0.75 && o[0] > -0.6 * site {
        base = mix(base, n[6], shown);
        if n[7] > 0.5 {
            s.glow = c.glow;
        }
    }
    base
}

/// Rings: wood end on (growth rings round a heart in a bark rim, round or
/// square) or along its bark (upright furrows).
fn rings(c: &Cell, n: &[f32; 12], d: &mut f32, base: &mut f32) {
    let (uv, plane, salt, tex) = (c.uv, c.plane, c.salt, c.tex);
    let blk = [(uv[0] / 16.0).floor(), (uv[1] / 16.0).floor()];
    let (bi, bj) = (blk[0] as i32, blk[1] as i32);
    let sp = n[1].max(1.0);
    let shown = fade(sp / c.w);
    if n[0] < 1.5 {
        let b = [uv[0].floor() - blk[0] * 16.0 + 0.5, uv[1].floor() - blk[1] * 16.0 + 0.5];
        let ctr = [8.0 + hash(bi, bj, plane, salt + 161) - 0.5, 8.0 + hash(bi, bj, plane, salt + 162) - 0.5];
        let e = [b[0] - ctr[0], b[1] - ctr[1]];
        let ph = hash(bi, bj, plane, salt + 163) * TURN;
        let mut r = if n[0] < 0.5 { (e[0] * e[0] + e[1] * e[1]).sqrt() } else { e[0].abs().max(e[1].abs()) };
        // Round the polar angle to f32 before applying the game's phase.
        let angle = f64::from(e[1]).atan2(f64::from(e[0])) as f32;
        r += n[6] * sin(angle * 3.0 + ph);
        let q = r - (r / sp).floor() * sp;
        *base = n[3];
        *d += (q / sp - 0.5) * 0.35 * shown;
        if q < 1.0 {
            *base = mix(*base, n[2], shown);
        }
        if r < 1.2 {
            *base = n[7];
        }
        if hash(bi, bj, plane, salt + 164) < n[8] {
            // A drying crack from the heart outwards.
            let a = hash(bi, bj, plane, salt + 165) * TURN;
            let (s, c) = (sin(a), cos(a));
            let along = e[0] * c + e[1] * s;
            let across = (e[0] * s - e[1] * c).abs();
            if along > 1.0 && across < 0.5 + 0.06 * along {
                *base = mix(*base, n[5], shown);
            }
        }
        let edge = b[0].min(16.0 - b[0]).min(b[1]).min(16.0 - b[1]);
        if edge < n[4] {
            *base = n[5] + 0.6 * hash(tex[0], tex[1], plane, salt + 166);
        }
    } else {
        let y = uv[1].floor();
        let x = uv[0] + n[6] * sin(y * 0.5 + hash(bi, 0, plane, salt + 167) * TURN);
        let lane = (x / sp).floor();
        let q = x - lane * sp;
        let wid = n[4] * (0.6 + 0.8 * hash(lane as i32, (y / 4.0).floor() as i32, plane, salt + 168));
        *base = n[3];
        if q < wid || hash(lane as i32, y as i32, plane, salt + 169) < n[9] * 0.25 {
            *base = mix(*base, n[5], shown);
        } else if q < wid + 1.0 {
            *base = mix(*base, n[2], shown);
        }
    }
}

/// Weave: threads or boards crossing, or loose diagonal strands.
fn weave(c: &Cell, n: &[f32; 12], d: &mut f32, base: &mut f32) {
    let (uv, plane, salt) = (c.uv, c.plane, c.salt);
    let th = n[2].max(1.0);
    let shown = fade(th / c.w);
    if n[0] < 1.5 {
        let sq = n[1].max(1.0);
        let (si, sj) = ((uv[0] / sq).floor(), (uv[1] / sq).floor());
        let across = (si + sj).rem_euclid(2.0) < 0.5;
        let (lu, lv) = (uv[0].floor() - si * sq, uv[1].floor() - sj * sq);
        let (along, acr) = if across { (lu, lv) } else { (lv, lu) };
        let ti = (acr / th).floor();
        let within = acr - ti * th;
        *base = if across { n[5] } else { n[6] };
        // A thread or board is lit on its upper-left side and towards the
        // middle of its run.
        let x = (within + 0.5) / th * 2.0 - 1.0;
        let xa = (along + 0.5) / sq * 2.0 - 1.0;
        *d += n[4] * (0.5 - 0.5 * xa * xa - 0.35 * x) * shown;
        *d += (hash(si as i32 * 8 + ti as i32, sj as i32, plane, salt + 171) * 2.0 - 1.0) * n[10] * shown;
        let gap = if n[0] < 0.5 { th > 1.0 && within >= th - 1.0 && along >= sq - 1.0 } else { (th > 1.0 && within >= th - 1.0) || along >= sq - 1.0 };
        if gap {
            *base = mix(*base, n[3], shown);
            *d *= 0.3;
        }
    } else {
        let y = uv[1].floor();
        let si = ((uv[0].floor() + (y * n[7]).floor()) / th).floor();
        let len = n[8].max(2.0);
        let off = (hash(si as i32, 0, plane, salt + 172) * len).floor();
        let seg = ((y + off) / len).floor();
        let pos = y + off - seg * len;
        let h = hash(si as i32, seg as i32, plane, salt + 173);
        *base = mix(n[6], n[5], h);
        *d += (hash(si as i32, seg as i32, plane, salt + 174) * 2.0 - 1.0) * n[10] * shown;
        if h < n[11] {
            *base = mix(*base, n[3], shown);
        } else if pos < 1.0 {
            *base = mix(*base, n[9], shown);
        } else if pos >= len - 1.0 {
            *base = mix(*base, n[3] + 0.5, shown);
        }
    }
}

/// Spines: rows of book spines in a plank frame; a book takes the accent,
/// the look's own or the host's ramp (`ramps`: accent, own, host).
fn spines(c: &Cell, n: &[f32; 12], d: &mut f32, base: &mut f32, kk: &mut Ramp, ramps: [Ramp; 3]) {
    let (uv, plane, salt) = (c.uv, c.plane, c.salt);
    let bx = uv[0].floor().rem_euclid(16.0);
    let shown = fade(1.0 / c.w);
    let rows = n[0].max(2.0);
    let r = (uv[1].floor() / rows).floor();
    let ry = uv[1].floor() - r * rows;
    if bx < n[2] || bx >= 16.0 - n[2] {
        *base = n[3] + if bx < 1.0 { 0.4 } else if bx >= 15.0 { -0.4 } else { 0.0 };
    } else if ry >= rows - n[1] {
        *base = n[3] - 0.2 + if ry < rows - n[1] + 1.0 { 0.5 } else { 0.0 };
    } else {
        let wd = n[5].max(1.0);
        let si = (uv[0].floor() / wd).floor();
        let (ii, rr) = (si as i32, r as i32);
        let top = (hash(ii, rr, plane, salt + 182) * (n[7] + 1.0)).floor();
        if hash(ii, rr, plane, salt + 181) >= n[6] || ry < top {
            *base = n[4];
        } else {
            let cc = hash(ii, rr, plane, salt + 183);
            let own = cc >= 2.0 * n[9];
            *kk = if cc < n[9] { ramps[0] } else if own { ramps[1] } else { ramps[2] };
            *base = if own { n[11] } else { n[8] } + (hash(ii, rr, plane, salt + 184) - 0.5) * 0.8;
            if hash(ii, rr, plane, salt + 185) < 0.5 && ry == top + 1.0 {
                *base = mix(*base, n[10], shown);
            }
            if wd > 1.0 && uv[0].floor() - si * wd >= wd - 1.0 {
                *d -= 0.5 * shown;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::size::Size;

    const STONE: Block = Block {
        key: "voxel-block-stone",
        id: "block-stone",
        name: "Stone",
        seed: 2,
        ramp: [0x6f5f73, 0x877486, 0x9c8794, 0xb59fa7],
        size: Size::Large,
        looks: [Look::MOTTLE; 3],
        glow: 0.0,
        light: 0,
        dark: false,
        host: None,
        lip: None,
    };

    fn top(b: &Block, seed: u32) -> Vec<f32> {
        (0..256).map(|i| texel(b, [((i % 16) as f32 + 0.5) / 16.0, 1.0, ((i / 16) as f32 + 0.5) / 16.0], [0.0, 1.0, 0.0], 1, FULL, seed)).collect()
    }

    #[test]
    fn surface_waves_stay_within_one_float_step_of_the_f64_reference() {
        // Sample both sides of quadrant boundaries and the largest angles
        // the surface reduces itself, including negative world coordinates.
        for i in -1024..=1024 {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            for x in [a.next_down(), a, a.next_up(), i as f32 * 16_383.0] {
                let (s, c) = f64::from(x).sin_cos();
                for (got, want) in [(sin(x), s as f32), (cos(x), c as f32)] {
                    assert!((want.next_down()..=want.next_up()).contains(&got), "angle {x}: {got} vs {want}");
                }
            }
        }
    }

    #[test]
    fn the_hash_matches_known_values() {
        assert_eq!(pcg(0), {
            let s = 2_891_336_453u32;
            let w = ((s >> ((s >> 28) + 4)) ^ s).wrapping_mul(277_803_737);
            (w >> 22) ^ w
        });
        assert!((0.0..1.0).contains(&hash(3, -4, 5, 77)));
        assert_ne!(hash(1, 2, 3, 4), hash(1, 2, 3, 5));
    }

    #[test]
    fn a_large_face_has_its_seam_and_edge_and_stays_near_the_lit_step() {
        let t = top(&STONE, STONE.seed);
        let mean = t.iter().sum::<f32>() / 256.0;
        assert!((mean - 2.0).abs() < 0.35, "mean {mean}");
        // The lower-right seam row is darker than the face; the upper-left edge lighter.
        let row = |j: usize| t[j * 16..j * 16 + 16].iter().sum::<f32>() / 16.0;
        assert!(row(15) < mean - 0.6, "seam {} vs {mean}", row(15));
        assert!(row(0) > row(15) + 0.8, "edge {} vs seam {}", row(0), row(15));
        // Never past the ramp's ends by more than the amplitudes allow.
        assert!(t.iter().all(|x| (-0.5..=4.0).contains(x)));
    }

    #[test]
    fn the_same_seed_gives_the_same_texels_and_another_seed_another_variation() {
        assert_eq!(top(&STONE, 2), top(&STONE, 2));
        assert_ne!(top(&STONE, 2), top(&STONE, 3));
    }

    #[test]
    fn fine_cubes_take_one_tone_each() {
        let fine = Block { size: Size::Fine, ..STONE };
        // A Fine cube is one texel on the 16-to-the-metre grid.
        let a = texel(&fine, [0.005, 1.0, 0.005], [0.0, 1.0, 0.0], 1, FULL, 2);
        let b = texel(&fine, [0.055, 1.0, 0.055], [0.0, 1.0, 0.0], 1, FULL, 2);
        assert_eq!(a, b);
    }

    #[test]
    fn tiny_cubes_draw_their_records_look_on_their_own_grid() {
        // Gills (grass blades): a 2 by 16 cell, lighter towards its top.
        let gills = Look { family: Family::Gills, cell: [2.0, 16.0], tone: 0.3, grain: 0.12, edge: 0.0, seam: 0.0, blotch: 0.0, line: 0.0, n: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], ..Look::MOTTLE };
        let blade = Block { size: Size::Tiny, looks: [gills; 3], ..STONE };
        assert_eq!(blade.look(Face::Side), &gills);
        // Down one 16-texel cell of a side (half a metre at Tiny), the blade
        // gets darker: the record's Gills, not the plain small look.
        let at = |j: usize| (0..32).map(|i| texel(&blade, [(i as f32 + 0.5) / 32.0, 1.0 - (j as f32 + 0.5) / 32.0, 1.0], [0.0, 0.0, 1.0], 2, FULL, 2)).sum::<f32>() / 32.0;
        assert!(at(1) > at(14) + 0.6, "tip {} root {}", at(1), at(14));
    }
}
