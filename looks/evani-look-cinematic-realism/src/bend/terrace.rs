//! The market overlook is built into the descending shoulder. Its stair
//! landing, deck and final road section use one surveyed vertical curve.
use super::*;

const STEP: [u32; 3] = [0xada18d, 0xaa957c, 0x998874];
const STONE: [u32; 5] = [0x8e7c68, 0x786757, 0x9c8872, 0xa18e77, 0x736759];
const OAK: u32 = 0x59432f;
const IRON: u32 = 0x62584a;
const RISERS: usize = 22;
const FOOT: f32 = 40.95;
const APPEARANCE: u32 = 0x96826a;

fn local(x: f32, y: f32, z: f32) -> P {
    [x - 60., y - 5., z + 14.]
}

pub(super) fn surface(part: &MeshInstance) -> bool {
    part.material == Mat::Rock.slot() && STEP.iter().any(|&col| part.color == rgb(col))
}

pub(super) fn clearance([x, _, z]: P) -> f32 {
    let u = (43.3 - x - 60.).max(x + 60. - 64.5).max(0.);
    let v = (33.82 - z + 14.).max(z - 14. - FOOT).max(0.);
    u.hypot(v)
}

fn level(x: f32, z: f32) -> f32 {
    let dz = (z - 34.).clamp(0., 2.5);
    let curve = 4. - 0.32 * dz + 0.064 * dz * dz;
    curve + (3.6 - curve) * ease((x - 54.5) / 2.75)
}

fn deck(x: f32, z: f32) -> P {
    local(x, level(x, z), z)
}

fn apron(b: &mut Batch, r: &mut Rng) {
    // The outlet is exactly seven metres between x=47.5 and 54.5.
    let xs = [
        46.5, 47., 47.5, 48., 48.5, 49., 49.5, 50., 50.5, 51., 51.5, 52., 52.5, 53., 53.5, 54.,
        54.5, 55., 55.5, 56., 56.5, 57., 57.5, 58., 58.5, 59., 59.5, 60., 60.5, 61., 61.5, 62.,
        62.5, 63., 63.5, 64., 64.5,
    ];
    let corner = |x, z| {
        let p = deck(x, z);
        let xdir = sub(deck(x + 0.02, z), deck(x - 0.02, z));
        let zdir = sub(deck(x, z + 0.02), deck(x, z - 0.02));
        (p, unit(cross(zdir, xdir)))
    };
    for j in 0..26 {
        let z = 34. + j as f32 * 0.25;
        for pair in xs.windows(2) {
            let x = pair[0];
            let u = pair[1];
            let tarmac = (47.5..54.5).contains(&x) && z < 36.5;
            let (m, col) = if tarmac {
                (Mat::Asphalt, 0x504e4c)
            } else {
                (Mat::Meadow, APPEARANCE)
            };
            surface_cell(
                b,
                m,
                col,
                [
                    corner(x, z),
                    corner(x, z + 0.25),
                    corner(u, z + 0.25),
                    corner(u, z),
                ],
            );
            if !tarmac && x > 55. && j > 10 && r.unit() < 0.57 {
                let p = deck(x + r.unit() * 0.49, z + r.unit() * 0.24);
                let sz = r.range(0.012, 0.041);
                geology::scree(b, r, p, sz);
            }
        }
        // Worn edge paint carries through to the change in surface.
        if j < 10 {
            for x in [47.66, 54.24] {
                let line = |x, z| rise(deck(x, z), 0.0045);
                b.quad(
                    Mat::Asphalt,
                    0xcac6b9,
                    line(x, z),
                    line(x, z + 0.25),
                    line(x + 0.1, z + 0.25),
                    line(x + 0.1, z),
                );
            }
        }
    }
    // Three recessed bays overlook the tower. Short end marks leave the
    // gravel exposed and keep the turning area open.
    for x in [54.91, 57.79, 60.67, 63.55] {
        for (z, run) in [(35.25, 0.57), (38.17, 1.43)] {
            let paint = |x, z| rise(deck(x, z), 0.007);
            let steps = (run * 8.) as usize;
            for k in 0..steps {
                let a = z + run * k as f32 / steps as f32;
                let d = z + run * (k + 1) as f32 / steps as f32;
                b.quad(
                    Mat::Asphalt,
                    0xb6ab91,
                    paint(x, a),
                    paint(x, d),
                    paint(x + 0.078, d),
                    paint(x + 0.078, a),
                );
            }
        }
    }
}

fn stair_height(land: verge::Ground<'_>, k: usize) -> f32 {
    let top = level(45., 35.);
    let low = land(44.8, FOOT) + 0.085;
    top + (low - top) * k as f32 / RISERS as f32
}

fn steps(b: &mut Batch, r: &mut Rng, land: verge::Ground<'_>) {
    // The head of the steps is flush with the western side of the car park.
    for j in 0..4 {
        let z = 34. + 0.25 * j as f32;
        b.quad(
            Mat::Rock,
            STEP[1],
            deck(43.35, z),
            deck(43.35, z + 0.25),
            deck(46.5, z + 0.25),
            deck(46.5, z),
        );
    }
    let going = (FOOT - 35.) / RISERS as f32;
    for k in 0..RISERS {
        let z = 35. + k as f32 * going;
        let y = stair_height(land, k + 1);
        let prev = stair_height(land, k);
        let col = r.pick(&STEP);
        b.quad(
            Mat::Rock,
            col,
            local(43.35, y, z),
            local(43.35, y, z + going),
            local(46.5, y, z + going),
            local(46.5, y, z),
        );
        b.quad(
            Mat::Rock,
            STONE[0],
            local(43.35, y, z),
            local(46.5, y, z),
            local(46.5, prev, z),
            local(43.35, prev, z),
        );
        // Close both ends of each tread down to the actual valley floor.
        for x in [43.35, 46.5] {
            let a = local(x, y, z);
            let q = local(x, y, z + going);
            let u = local(x, land(x, z) - 0.25, z);
            let v = local(x, land(x, z + going) - 0.25, z + going);
            if x < 45. {
                b.quad(Mat::Rock, STONE[1], u, v, q, a);
            } else {
                b.quad(Mat::Rock, STONE[1], a, q, v, u);
            }
        }
    }
}

/// A true retaining wall, with a mortar backing and overlapping courses
/// of varying block lengths. The wall extends below the local terrain.
fn retaining(b: &mut Batch, r: &mut Rng, land: verge::Ground<'_>, a: P, c: P) {
    let delta = sub(c, a);
    let length = delta[0].hypot(delta[2]);
    let direction = [delta[0] / length, 0., delta[2] / length];
    let outward = cross(direction, UP);
    let top = |s: f32| {
        let p = add(a, mul(direction, s));
        deck(p[0] + 60., p[2] - 14.)
    };
    let bottom = |p: P| local(p[0] + 60., land(p[0] + 60., p[2] - 14.) - 0.43, p[2] - 14.);
    let spans = (length * 4.).ceil() as usize;
    for i in 0..spans {
        let left = top(length * i as f32 / spans as f32);
        let right = top(length * (i + 1) as f32 / spans as f32);
        b.quad(
            Mat::Rock,
            0x615645,
            bottom(left),
            bottom(right),
            right,
            left,
        );
    }
    let mut bed = 0.;
    while bed < 5.4 {
        let height = r.range(0.172, 0.28);
        let mut s = 0.;
        while s < length - 0.04 {
            let d = (s + r.range(0.34, 0.79)).min(length);
            let p = top(s);
            let q = top(d);
            if p[1] - bed > bottom(p)[1].min(bottom(q)[1]) {
                let at = |p: P| add(rise(p, -bed - height * 0.5), mul(outward, 0.014));
                let shift = mul(direction, 0.007);
                b.beam(
                    Mat::Rock,
                    r.pick(&STONE),
                    add(at(p), shift),
                    sub(at(q), shift),
                    r.range(0.145, 0.207),
                    height - 0.009,
                );
            }
            s = d;
        }
        bed += height;
    }
}

fn railing(
    b: &mut Batch,
    a: P,
    c: P,
    spans: usize,
    barriers: &mut Vec<[f32; 4]>,
    posts: &mut Vec<P>,
) {
    let mut prev = a;
    for k in 0..=spans {
        let raw = lerp(a, c, k as f32 / spans as f32);
        let at = if c[2] > 54.6 {
            let step = ((raw[2] - 49.) * RISERS as f32 / (FOOT - 35.))
                .ceil()
                .clamp(0., RISERS as f32);
            [raw[0], a[1] + (c[1] - a[1]) * step / RISERS as f32, raw[2]]
        } else {
            deck(raw[0] + 60., raw[2] - 14.)
        };
        if !posts.iter().any(|&p| dot(sub(p, at), sub(p, at)) < 0.015) {
            posts.push(at);
            b.block(Mat::Wood, OAK, rise(at, 0.47), [0.139, 1.04, 0.139], 0.008);
            b.block(
                Mat::Metal,
                IRON,
                rise(at, 0.942),
                [0.145, 0.066, 0.145],
                0.004,
            );
        }
        if k > 0 {
            for y in [0.39, 0.82] {
                b.beam(
                    Mat::Wood,
                    if y < 0.7 { OAK } else { 0x796041 },
                    rise(prev, y),
                    rise(at, y),
                    0.116,
                    0.137,
                );
            }
            barriers.push([prev[0], prev[2], at[0], at[2]]);
        }
        prev = at;
    }
}

pub(super) fn build(
    b: &mut Batch,
    r: &mut Rng,
    land: verge::Ground<'_>,
    barriers: &mut Vec<[f32; 4]>,
) {
    apron(b, r);
    steps(b, r, land);
    // End the road on the high ground. Keep the centre throat open.
    for (a, c) in [
        (deck(46.5, 40.5), deck(64.5, 40.5)),
        (deck(64.5, 40.5), deck(64.5, 34.)),
        (deck(64.5, 34.), deck(54.5, 34.)),
        (deck(54.5, 34.), deck(47.5, 34.)),
        (deck(47.5, 34.), deck(43.35, 34.)),
        (deck(43.35, 34.), deck(43.35, 35.)),
        (deck(46.5, 35.), deck(46.5, 40.5)),
    ] {
        retaining(b, r, land, a, c);
    }
    let mut posts = Vec::new();
    for (a, c, n) in [
        (deck(46.6, 40.31), deck(64.34, 40.31), 9),
        (deck(64.34, 40.31), deck(64.34, 34.16), 4),
        (deck(64.34, 34.16), deck(55.06, 34.16), 5),
        (deck(47.12, 34.16), deck(43.51, 34.16), 3),
        (deck(46.65, 35.32), deck(46.65, 40.31), 3),
        (deck(43.51, 34.16), deck(43.51, 35.), 1),
        (
            deck(43.51, 35.),
            local(43.51, stair_height(land, RISERS), 40.76),
            4,
        ),
    ] {
        railing(b, a, c, n, barriers, &mut posts);
    }
}
