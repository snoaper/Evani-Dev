// Evani.Dev • WGSL recipes for surface-maps.mjs. Each one paints a single tile
// in uv from 0 to 1 with v pointing up. Counts passed to the helpers are cells
// per tile and are rounded, so a repeating recipe has no seam at any setting.

// Shared by every recipe, including those a host supplies.
export const surfaceHelpers = /* wgsl */ `
const TAU = 6.283185307179586;

struct Spec {
  colors: array<vec4f, 4>,
  knobs: array<vec4f, 2>,
  seed: u32,
  metres: f32,
  relief: f32,
  // one bake sample in tile units
  pixel: f32,
  tiles: u32,
}
struct Surface {
  // linear base colour
  color: vec3f,
  // 0 to 1 across the relief depth
  height: f32,
  rough: f32,
  // 1, or less where a gap keeps light out beyond what the height shows
  open: f32,
}

var<private> seed: u32;
var<private> pixel: f32;

fn wrapped(cell: vec2i, size: vec2i) -> vec2i { return ((cell % size) + size) % size; }

// Three stable random numbers in [0, 1) for a lattice cell. The integer mix is
// pcg3d by Jarzynski and Olano, so every device deals the same numbers.
fn dice(cell: vec2i, salt: u32) -> vec3f {
  var v = vec3u(vec2u(cell), (salt * 2654435761u) ^ (seed * 2246822519u));
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return vec3f(v >> vec3u(8u)) * (1. / 16777216.);
}

// Weight for detail with this many cells per tile. It leaves before it aliases.
fn fade(count: f32) -> f32 { return 1. - smoothstep(.14, .36, count * pixel); }

fn lean(cell: vec2i, size: vec2i, salt: u32) -> vec2f {
  let a = TAU * dice(wrapped(cell, size), salt).x;
  return vec2f(cos(a), sin(a));
}

// Smooth gradient noise from about -1 to 1.
fn noise(uv: vec2f, count: vec2f, salt: u32) -> f32 {
  let n = max(round(count), vec2f(1.));
  let size = vec2i(n);
  let p = uv * n;
  let cell = vec2i(floor(p));
  let f = fract(p);
  let u = f * f * f * (f * (f * 6. - 15.) + 10.);
  let low = mix(dot(lean(cell, size, salt), f),
                dot(lean(cell + vec2i(1, 0), size, salt), f - vec2f(1., 0.)), u.x);
  let high = mix(dot(lean(cell + vec2i(0, 1), size, salt), f - vec2f(0., 1.)),
                 dot(lean(cell + vec2i(1, 1), size, salt), f - vec2f(1.)), u.x);
  return 1.45 * mix(low, high, u.y);
}

fn fbm(uv: vec2f, count: vec2f, octaves: i32, salt: u32) -> f32 {
  var total = 0.;
  var weight = 1.;
  var sum = 0.;
  var n = max(round(count), vec2f(1.));
  for (var k = 0; k < octaves; k++) {
    let shift = dice(vec2i(k, 17), salt).xy;
    total += weight * fade(max(n.x, n.y)) * noise(uv + shift, n, salt + 131u * u32(k));
    sum += weight;
    weight *= .5;
    n *= 2.;
  }
  return total / sum;
}

struct Cell {
  // from the point of the owning cell to here, in cells
  at: vec2f,
  dist: f32,
  // to the nearest border, in cells of the wider axis, with rounded corners
  edge: f32,
  id: vec3f,
}
fn cells(uv: vec2f, count: vec2f, jitter: f32, corner: f32, salt: u32) -> Cell {
  let n = max(round(count), vec2f(1.));
  let size = vec2i(n);
  let p = uv * n;
  let home = vec2i(floor(p));
  let f = fract(p);
  var owner = vec2i(0);
  var at = vec2f(9.);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let o = vec2i(i, j);
      let d = vec2f(o) + .5 + jitter * (dice(wrapped(home + o, size), salt).xy - .5) - f;
      if (dot(d, d) < dot(at, at)) {
        at = d;
        owner = o;
      }
    }
  }
  let scale = n / min(n.x, n.y);
  var sum = 1e-30;
  for (var j = -2; j <= 2; j++) {
    for (var i = -2; i <= 2; i++) {
      let o = owner + vec2i(i, j);
      if (i == 0 && j == 0) { continue; }
      let d = vec2f(o) + .5 + jitter * (dice(wrapped(home + o, size), salt).xy - .5) - f;
      let dir = normalize(d - at);
      sum += exp(-dot(.5 * (d + at), dir) / (length(dir * scale) * corner));
    }
  }
  return Cell(-at, length(at), -log(sum) * corner, dice(wrapped(home + owner, size), salt + 977u));
}

// Soft domes that press against each other. x is the height from about 0 to 1,
// yzw are three random numbers that blend across the creases.
fn cushions(uv: vec2f, count: vec2f, jitter: f32, crease: f32, salt: u32) -> vec4f {
  let n = max(round(count), vec2f(1.));
  let size = vec2i(n);
  let p = uv * n;
  let home = vec2i(floor(p));
  let f = fract(p);
  var total = 0.;
  var blend = vec3f(0.);
  for (var j = -2; j <= 2; j++) {
    for (var i = -2; i <= 2; i++) {
      let o = vec2i(i, j);
      let cell = wrapped(home + o, size);
      let d = vec2f(o) + .5 + jitter * (dice(cell, salt).xy - .5) - f;
      let far = saturate(1. - .25 * dot(d, d));
      let r = dice(cell, salt + 977u);
      let w = far * far * exp((1. - dot(d, d) * (.8 + .5 * r.x)) / crease);
      total += w;
      blend += w * r;
    }
  }
  return vec4f(saturate((log(total) * crease - .1) / .9), blend / total);
}

// Shallow scoops that meet in worn ridges, as on weathered stone. x is the
// height from about 0 to 1, y runs from 0 inside a scoop to 1 on a ridge and
// zw are two random numbers that blend across it.
fn facets(uv: vec2f, count: vec2f, wear: f32, salt: u32) -> vec4f {
  let n = max(round(count), vec2f(1.));
  let size = vec2i(n);
  let p = uv * n;
  let home = vec2i(floor(p));
  let f = fract(p);
  var total = 0.;
  var most = 0.;
  var blend = vec2f(0.);
  for (var j = -2; j <= 2; j++) {
    for (var i = -2; i <= 2; i++) {
      let o = vec2i(i, j);
      let cell = wrapped(home + o, size);
      let d = vec2f(o) + .5 + .9 * (dice(cell, salt).xy - .5) - f;
      let far = saturate(1. - .25 * dot(d, d));
      let r = dice(cell, salt + 977u);
      let tilt = dice(cell, salt + 1954u).xy - .5;
      let w = far * far * exp(-(.25 * r.x + .8 * dot(d, tilt) + .55 * dot(d, d)) / wear);
      total += w;
      most = max(most, w);
      blend += w * r.yz;
    }
  }
  return vec4f(saturate((.1 - log(total) * wear) / .72), saturate(log(total / most) * 1.5), blend / total);
}

// Scattered round spots that may overlap. x is 1 at the centre of a spot, 0 on
// its edge and negative outside. yzw are the random numbers of that spot.
// share is how many cells hold one, small and large are radii in cells.
fn spots(uv: vec2f, count: vec2f, share: f32, small: f32, large: f32, salt: u32) -> vec4f {
  let n = max(round(count), vec2f(1.));
  let size = vec2i(n);
  let p = uv * n;
  let home = vec2i(floor(p));
  let f = fract(p);
  var best = vec4f(-9., 0., 0., 0.);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let o = vec2i(i, j);
      let cell = wrapped(home + o, size);
      let a = dice(cell, salt);
      if (a.z >= share) { continue; }
      let b = dice(cell, salt + 977u);
      let d = vec2f(o) + .5 + .9 * (a.xy - .5) - f;
      let inside = 1. - length(d) / mix(small, large, b.x * b.x);
      if (inside > best.x) { best = vec4f(inside, b); }
    }
  }
  return best;
}

fn turned(v: vec2f, angle: f32) -> vec2f {
  let c = cos(angle);
  let s = sin(angle);
  return vec2f(c * v.x + s * v.y, c * v.y - s * v.x);
}
// The short way round a repeating tile.
fn nearest(uv: vec2f, centre: vec2f) -> vec2f {
  let d = uv - centre;
  return d - round(d);
}
fn bell(x: f32, width: f32) -> f32 { return exp(-x * x / (width * width)); }
// A rounded edge: 0 at the border, level once width away from it.
fn shoulder(edge: f32, width: f32) -> f32 { return 1. - pow(1. - saturate(edge / width), 2.4); }
// Distance to the nearer of two borders, with the corner between them rounded.
fn corner(edge: vec2f, radius: f32) -> f32 {
  let near_ = min(edge.x, edge.y);
  return select(radius - length(max(radius - edge, vec2f(0.))), near_, near_ > radius);
}
// Even steps with soft risers. soft is the share of a step the riser takes.
fn terrace(x: f32, steps: f32, soft: f32) -> f32 {
  let k = x * steps;
  return (floor(k) + smoothstep(0., soft, fract(k))) / steps;
}
fn smin(a: f32, b: f32, k: f32) -> f32 {
  let h = max(k - abs(a - b), 0.) / k;
  return min(a, b) - .25 * k * h * h;
}
fn smax(a: f32, b: f32, k: f32) -> f32 { return -smin(-a, -b, k); }
// Shift a colour towards amber (above zero) or towards blue (below).
fn temper(color: vec3f, amount: f32) -> vec3f {
  return color * (1. + amount * vec3f(.24, .03, -.28));
}

// Uneven divisions along one axis: boards, courses, beds.
struct Slot {
  index: i32,
  // 0 to 1 across the slot
  at: f32,
  // to the nearer border, in mean widths
  edge: f32,
  // the whole slot, in mean widths
  wide: f32,
  id: vec3f,
}
fn slot(x: f32, count: f32, jitter: f32, salt: u32) -> Slot {
  let n = i32(max(1., round(count)));
  let p = x * f32(n);
  let k = i32(floor(p));
  var b: array<f32, 4>;
  for (var i = 0; i < 4; i++) {
    let j = k + i - 1;
    b[i] = f32(j) + jitter * (dice(vec2i(((j % n) + n) % n, 3), salt).x - .5);
  }
  var i = 1;
  if (p < b[1]) { i = 0; }
  if (p >= b[2]) { i = 2; }
  let low = b[i];
  let high = b[i + 1];
  let index = (((k + i - 1) % n) + n) % n;
  return Slot(index, (p - low) / (high - low), min(p - low, high - p), high - low, dice(vec2i(index, 4), salt));
}

// Level bands that fork, like combed sand. x is the phase in cycles, a whole
// number of them to the tile. y falls to 0 at the heart of each fork.
fn bands(uv: vec2f, count: f32, forks: f32, salt: u32) -> vec2f {
  let n = i32(round(forks));
  var phase = uv.y * round(count);
  var calm = 1.;
  for (var i = 0; i < n; i++) {
    let a = dice(vec2i(i, 9), salt);
    let b = dice(vec2i(i, 10), salt);
    let reach = vec2f(.08 + .12 * b.x, .06 * (b.y - .5));
    let d = nearest(uv, vec2f(a.x, (f32(i) + a.y) / f32(n)));
    let p = d + reach;
    let q = d - reach;
    let near_ = 1. - smoothstep(.3, .5, max(abs(d.x), abs(d.y)));
    phase += select(-1., 1., b.z > .5) * near_ * atan2(p.x * q.y - p.y * q.x, dot(p, q)) / TAU;
    calm *= smoothstep(0., .6 / count, min(length(p), length(q)));
  }
  return vec2f(phase, calm);
}
`

const linear = c => c <= .04045 ? c / 12.92 : ((c + .055) / 1.055) ** 2.4
const hex = code => [1, 3, 5].map(i => linear(parseInt(code.slice(i, i + 2), 16) / 255))
function recipe(id, title, {metres, relief, tiles = true}, colors, knobs, wgsl) {
    return Object.freeze({id, title, tiles, metres, relief, colors:colors.map(hex),
        knobs:Object.entries(knobs).map(([name, [value, min, max]]) => ({name, value, min, max})), wgsl})
}

export const surfaceBook = Object.freeze([

// Colours: crevice, bark, crest, growth in the damp.
recipe('bark-corded', 'Corded bark', {metres:1.2, relief:.09}, ['#241914', '#6a4b38', '#ab8864', '#74803f'], {
    cords:[7, 3, 16], wander:[.7, 0, 1.2], weave:[.5, 0, 1], fibres:[.6, 0, 1],
    knots:[2, 0, 4], knotSize:[.09, .03, .18], wear:[.5, 0, 1], growth:[.25, 0, 1],
}, /* wgsl */ `
// Sideways drift of a cord, in lanes. A chosen few lean right over onto a
// neighbour for part of the way and come back, so cords join and part.
fn drift(v: f32, a: vec3f, b: vec3f, s: Spec) -> f32 {
  let sway = .36 * sin(TAU * (v + a.x)) + .15 * sin(TAU * (2. * v + a.y)) + .05 * sin(TAU * (3. * v + a.z));
  let over = smoothstep(.08, .92, .5 + .5 * cos(TAU * (v - b.y)));
  return s.knobs[0].y * sway + step(b.x, s.knobs[0].z) * over * select(-1., 1., b.z > .5);
}

struct Cord {
  height: f32,
  // how far the cord on top stands clear of the next one down
  clear: f32,
  // distance round the cord in tile units
  arc: f32,
  twist: f32,
  id: vec3f,
}
fn cords(p: vec2f, lanes: f32, salt: u32, s: Spec) -> Cord {
  let x = p.x * lanes;
  var top = Cord(0., 0., fract(x) / lanes, 0., vec3f(.5));
  var second = 0.;
  for (var k = -3; k <= 3; k++) {
    let lane = floor(x) + f32(k);
    let cell = wrapped(vec2i(i32(lane), 0), vec2i(i32(lanes), 1));
    let a = dice(cell, salt);
    let b = dice(cell, salt + 1u);
    let here = drift(p.y, a, b, s);
    let bend = min(1.5, abs(drift(p.y + .004, a, b, s) - here) / (.004 * lanes));
    let mean = .44 + .3 * a.z * a.z;
    let girth = mean + .08 * sin(TAU * (2. * p.y + b.z)) + .04 * sin(TAU * (5. * p.y + b.x));
    let t = (x - lane - .5 - here) / (girth * sqrt(1. + bend * bend));
    if (abs(t) >= 1.) { continue; }
    // Only its width swells and thins. A cord that lies on top stays on top.
    let h = (mean * pow(1. - t * t, .6) + .3 * a.y) / 1.04;
    if (h > top.height) {
      second = top.height;
      top = Cord(h, 0., girth * asin(t) / lanes, floor(3. * a.x) - 1., b);
    } else {
      second = max(second, h);
    }
  }
  top.clear = top.height - second;
  // Cords press into each other, so round the seam between them a little.
  top.height = smax(top.height, second, .07);
  return top;
}

fn surface(uv: vec2f, s: Spec) -> Surface {
  let lanes = round(s.knobs[0].x);
  let fibres = s.knobs[0].w;
  let knots = i32(round(s.knobs[1].x));

  // Knots sit one to a band. The grain parts round each like water round a stone.
  var p = uv;
  var ring = 99.;
  var eye = vec2f(1.);
  var mark = vec3f(0.);
  for (var i = 0; i < knots; i++) {
    let r = dice(vec2i(i, 5), 71u);
    let centre = vec2f(.35 * r.x + .618 * f32(i), (f32(i) + .25 + .5 * r.y) / f32(knots));
    let radius = s.knobs[1].y * (.62 + .76 * r.z);
    let d = nearest(uv, centre) * vec2f(1., .84);
    let l = length(d);
    let calm = 1. - smoothstep(1.2 * radius, 5. * radius, l);
    p.x -= calm * d.x * min(1., radius * radius / max(l * l, .000001));
    if (l < ring * radius) {
      ring = l / radius;
      eye = d / radius;
      mark = r;
    }
  }

  // Two lower storeys of thinner cords show wherever the thick ones part.
  let low = cords(p, 2. * lanes + 1., 15u, s);
  let floor_ = cords(p + vec2f(.5 / lanes, .37), lanes + 2., 17u, s);
  var cord = cords(p, lanes, 11u, s);
  var h = cord.height;
  var under = .42 * low.height;
  if (.3 * floor_.height > under) { under = .3 * floor_.height; }
  let deep = smoothstep(.06, -.06, h - under);
  if (under > h) {
    cord = low;
    if (.3 * floor_.height > .42 * low.height) { cord = floor_; }
  }
  h = smax(h, under, .06);

  // Fibres follow the cord and wind slowly round it.
  let along = vec2f(4. * cord.arc + 7. * cord.id.x + cord.twist * p.y, p.y);
  let ply = noise(along, vec2f(13., 2.), 21u);
  let thread = noise(along + .015 * ply, vec2f(31., 7.), 22u);
  let hair = noise(along, vec2f(80., 13.), 23u) * fade(320.);
  let ragged = .35 + .65 * smoothstep(-.35, .4, noise(along, vec2f(7., 6.), 24u));
  let furrow = ragged * (1. - smoothstep(0., .42, abs(thread)));
  let split = ragged * smoothstep(.5, .72, noise(along, vec2f(9., 58.), 25u));
  let strand = 1. - smoothstep(0., .5, abs(ply));
  h += .05 - .075 * strand + fibres * (.03 * hair - .06 * furrow - .05 * split);

  let light = smoothstep(.3, .95, h + .1 * ply) * (.45 + s.knobs[1].z);
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, saturate(light));
  color *= .84 + .32 * cord.id.y;
  color = temper(color, .7 * (cord.id.z - .5));
  color *= 1. - .2 * strand + fibres * (.12 * hair - .34 * furrow - .4 * split);
  color = mix(color, s.colors[0].rgb, .66 * deep + .6 * (1. - deep) * (1. - smoothstep(0., .13, cord.clear)));

  // The knot: a swollen lip healed round a shallow dish of growth rings. The
  // cords beside it rise to meet the lip.
  let a = atan2(eye.y, eye.x);
  let rim = ring * (1. + .06 * sin(2. * a + TAU * mark.x) + .04 * sin(3. * a + TAU * mark.y));
  let inside = 1. - smoothstep(.92, 1.16, rim);
  h += .16 * (1. - smoothstep(1., 1.8, rim)) * (1. - inside);
  if (inside > 0.) {
    let heart = length(eye - .3 * (mark.xy - .5) * (1. - rim));
    let lip = bell(rim - .82, .2);
    let year = sin(TAU * (3.6 * heart + .12 * noise(uv, vec2f(19.), 31u)));
    let check = bell(sin(1.5 * a + 5. * mark.z), .16) * smoothstep(.75, .2, heart);
    let dish = .52 + .16 * rim * rim + .3 * lip + .026 * year * (1. - lip) - .14 * bell(heart, .15) - .06 * check;
    var wood = mix(s.colors[1].rgb, s.colors[2].rgb, .22 + .5 * lip + .16 * year * (1. - lip));
    wood = mix(wood, s.colors[0].rgb, .75 * bell(heart, .17) + .4 * check);
    let bark = noise(vec2f(a / TAU, .2 * rim), vec2f(26., 9.), 32u);
    wood *= 1. + .3 * fibres * bark;
    h = mix(h, dish + .02 * bark * lip, inside);
    color = mix(color, wood, inside);
    color = mix(color, s.colors[0].rgb, .4 * bell(rim - 1.06, .06));
  }

  color = mix(s.colors[0].rgb, color, smoothstep(.02, .4, h));
  let damp = fbm(uv, vec2f(4., 3.), 4, 41u) + .3 * hair - .3 * furrow;
  let green = s.knobs[1].w * smoothstep(.02, .4, damp) * smoothstep(.2, .55, h);
  color = mix(color, s.colors[3].rgb * (.7 + .6 * h), .75 * green);
  return Surface(color, h, .92 - .16 * smoothstep(.5, 1., h) + .06 * green, 1. - .2 * deep);
}
`),

// Colours: fissure, plate, weathered face, warm inner layers.
recipe('bark-plated', 'Plated bark', {metres:1.2, relief:.08}, ['#281a14', '#694a39', '#a48d78', '#a35a35'], {
    plates:[6, 2, 12], stretch:[2.4, 1, 4], gap:[.4, 0, 1], flakes:[.6, 0, 1],
    warm:[.4, 0, 1], weather:[.5, 0, 1], fibres:[.5, 0, 1], growth:[0, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let across = round(s.knobs[0].x);
  let count = vec2f(across, max(1., round(across / s.knobs[0].y)));
  let bend = vec2f(noise(uv, vec2f(3., 2.), 1u), noise(uv, vec2f(3., 2.), 2u));
  let ripple = vec2f(fbm(uv, vec2f(11., 8.), 3, 3u), fbm(uv, vec2f(11., 8.), 3, 4u));
  let p = uv + .04 * bend + vec2f(.024, .018) * ripple;
  let plate = cells(p, count, .85, .03, 5u);

  // Fissures open and close along their length, so neighbours stay joined.
  let e = plate.edge / min(count.x, count.y) - s.knobs[0].z * (.012 + .026 * noise(uv, vec2f(5., 4.), 6u));
  let rise = shoulder(e, .03);

  // Each plate is a stack of thin scales, like pieces of a jigsaw. They broke
  // away at different depths and tip a little.
  let flake = cells(p + .014 * ripple.yx, count * vec2f(3., 4.), .95, .02, 7u);
  let tip = dot(flake.at, flake.id.yz - .5);
  let worn = fbm(p, vec2f(across * 2., across * 1.5), 4, 8u);
  let depth = saturate(.42 + .5 * worn + .55 * (flake.id.x - .5) + .4 * tip + .16 * smoothstep(0., .05, e));
  let scales = terrace(depth, 6., .2);
  let lip = bell(fract(depth * 6.) - .16, .12);
  let grain = .7 * noise(p, vec2f(across * 7., 5.), 9u) + .6 * noise(p, vec2f(across * 15., 11.), 12u);
  let fine = noise(uv, vec2f(180., 50.), 10u) * fade(180.);

  let flakes = s.knobs[0].w;
  var h = .05 + rise * (.5 + .14 * (plate.id.x - .5) + .42 * flakes * (scales - .45));
  h += rise * s.knobs[1].z * (.04 * grain + .014 * fine);

  let old = saturate(.12 + 1.05 * scales + .25 * (plate.id.y - .5) + .1 * grain);
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, s.knobs[1].y * 1.5 * smoothstep(.3, .95, old));
  // Fresh layers glow where a scale has just come off, and down the flanks.
  let fresh = .9 * smoothstep(.5, .1, scales) + .75 * smoothstep(.05, .012, e);
  color = mix(color, s.colors[3].rgb, saturate(s.knobs[1].x * 1.3 * fresh));
  color = temper(color, .7 * (plate.id.z - .5) + .5 * (flake.id.y - .5)) * (.86 + .16 * plate.id.x + .14 * flake.id.z);
  color *= 1. + .2 * flakes * lip + s.knobs[1].z * (.24 * grain + .14 * fine);
  color = mix(color, s.colors[0].rgb, .94 * (1. - smoothstep(.0, .52, rise)));
  let damp = s.knobs[1].w * smoothstep(-.05, .35, fbm(uv, vec2f(4.), 4, 11u) - .2 * rise + .1);
  color = mix(color, vec3f(.1, .16, .035) * (.6 + h), .8 * damp);
  return Surface(color, h, .92 - .1 * old * rise, 1. - .3 * (1. - smoothstep(0., .4, rise)));
}
`),

// Colours: scar and crack, bark, pale patches, growth in the damp.
recipe('bark-smooth', 'Ringed smooth bark', {metres:1, relief:.05}, ['#3a2c23', '#87755f', '#cbbca3', '#75825a'], {
    rings:[7, 1, 40], lip:[.55, 0, 1], waver:[.5, 0, 1], streaks:[.5, 0, 1],
    pores:[.3, 0, 1], patches:[.5, 0, 1], growth:[.25, 0, 1], flutes:[.5, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let rings = round(s.knobs[0].x);
  let lip = s.knobs[0].y;
  let waver = s.knobs[0].z;
  let streaks = s.knobs[0].w;

  // Long shallow flutes under everything, like muscle under skin.
  let sway = noise(uv, vec2f(3., 2.), 1u);
  let flute = noise(uv + vec2f(.05 * sway, 0.), vec2f(4., 1.), 2u) + .5 * noise(uv + vec2f(.03 * sway, 0.), vec2f(9., 2.), 3u);

  // Leaves left a scar round the stem each time they fell. Every scar bends in
  // its own way and lies at its own distance from the next.
  let fray = noise(uv, vec2f(47., rings * 2.), 4u) + .6 * noise(uv, vec2f(110., rings * 3.), 5u) * fade(110.);
  let phase = uv.y * rings + .4 + waver * (.13 * sway + .2 * noise(uv, vec2f(3., rings * .5), 6u)
    + .55 * noise(vec2f(.3, uv.y), vec2f(1., rings * .5), 7u)) + .014 * fray;
  let row = floor(phase + .5);
  // below zero under the scar, above zero over it
  let d = phase - row;
  let r = dice(wrapped(vec2i(0, i32(row)), vec2i(1, i32(rings))), 17u);
  // It deepens and heals over along its length.
  let hold = lip * mix(.35, 1., smoothstep(-.4, .3, noise(vec2f(uv.x, row / rings), vec2f(4., rings), 8u) + .5 * r.y - .2));

  // A long swelling climbs to the scar, rolls over it and drops into a crease.
  let roll = select(bell(d, .045), exp(d / .17) * (1. - .25 * exp(d / .03)) / .75 * smoothstep(-.5, -.25, d), d < 0.);
  let crease = bell(d - .075, .034 + .014 * noise(uv, vec2f(19., rings * 2.), 9u));
  let grain = noise(uv + .01 * sway, vec2f(56., 4.), 10u);
  let fine = noise(uv, vec2f(190., 18.), 11u) * fade(190.);
  let split = smoothstep(.42, .72, noise(uv + .004 * grain, vec2f(29., 5.), 12u)) * smoothstep(-.1, .35, noise(uv, vec2f(6., 3.), 13u));
  var h = .3 + .28 * s.knobs[1].w * flute + .05 * sway;
  h += hold * (.42 * roll - .1 * crease) + .05 * hold * fray * roll;
  h += streaks * (.022 * grain + .01 * fine - .06 * split);

  // Breathing pores: small level lenses that crowd together in places.
  let crowd = smoothstep(-.1, .5, noise(uv, vec2f(4., 5.), 14u));
  let pore = spots(uv + vec2f(0., .001 * grain), vec2f(13., 71.), s.knobs[1].x, .03 + .06 * crowd, .08 + .4 * crowd, 15u);
  let dash = smoothstep(.25, .8, pore.x) * (1. - hold * roll);
  h += .02 * smoothstep(-.3, .4, pore.x) - .02 * dash;

  // Pale skin flakes off in soft clouds and leaves warmer bark behind.
  let cloud = fbm(uv + .05 * sway, vec2f(3., 5.), 5, 16u);
  let pale = s.knobs[1].y * 1.6 * smoothstep(-.12, .3, cloud + .15 * grain);
  let worn = hold * roll;
  let vary = noise(vec2f(.7, phase / rings), vec2f(1., rings), 21u);
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, saturate(.1 + .62 * pale + .55 * worn));
  color *= 1. + .14 * vary + streaks * (.15 * grain + .1 * fine);
  color = temper(color, .3 * vary + .8 * (.25 - cloud) * s.knobs[1].y + .3 * noise(uv, vec2f(4., 3.), 18u));
  // Torn fibres hang below each scar, and rain draws them down.
  let run = smoothstep(-.1, .5, noise(uv + vec2f(.01 * sway, 0.), vec2f(23., 2.), 19u) + .3 * grain);
  color *= 1. - streaks * run * (.22 + .4 * hold * exp(min(d, 0.) / .2) * (1. - roll));
  let shade = hold * smoothstep(.0, .06, d) * exp(-max(d, 0.) / .11);
  color = mix(color, s.colors[0].rgb, saturate(.62 * shade + .5 * hold * crease + .5 * streaks * split + .4 * dash));
  let damp = smoothstep(.0, .42, fbm(uv, vec2f(4., 3.), 5, 20u) + .35 * shade - .25 * flute + .1);
  color = mix(color, s.colors[3].rgb * (.7 + .6 * h), .8 * s.knobs[1].z * damp);
  return Surface(color, h, .72 + .14 * shade - .08 * pale + .05 * grain, 1. - .25 * hold * crease);
}
`),

// Colours: shade under a strip, warm inner bark, pale strip, old outer skin.
recipe('bark-peeling', 'Peeling bark', {metres:1.2, relief:.05}, ['#3a211a', '#b8704a', '#d9cbb4', '#8d8478'], {
    strips:[6, 3, 14], cover:[.6, 0, 1], curl:[.6, 0, 1], ragged:[.5, 0, 1],
    fibres:[.5, 0, 1], dashes:[.4, 0, 1], warm:[.5, 0, 1], sway:[.5, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let lanes = round(s.knobs[0].x);
  let curl = s.knobs[0].z;
  let sway = s.knobs[1].w * (.05 * noise(uv, vec2f(2.), 1u) + .015 * noise(uv, vec2f(7., 4.), 2u));
  let p = uv + vec2f(sway, 0.);
  let grain = noise(p, vec2f(60., 4.), 3u);
  let fine = noise(p, vec2f(180., 14.), 4u) * fade(180.);
  let fibres = s.knobs[1].x;

  // Fresh bark underneath, smooth and warm with long soft bands.
  let glow = fbm(p, vec2f(7., 3.), 4, 5u);
  let flute = noise(p, vec2f(5., 1.), 6u);
  var h = .16 + .08 * flute + fibres * (.014 * grain + .008 * fine);
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, .28 + .4 * glow) * (1. + .1 * grain);
  color = temper(color, 1.4 * s.knobs[1].z * (.35 + glow));
  var rough = .62;

  // Strips hang in three layers. Each is held at the top, narrows to a torn
  // tail and curls away from the trunk along both sides.
  for (var k = 0; k < 24; k++) {
    let layer = k / 8;
    let n = lanes + f32(layer);
    let x = p.x * n + .37 * f32(layer);
    let lane = floor(x) + f32((k % 8) / 2) - 1.;
    let cell = vec2i(((i32(lane) % i32(n)) + i32(n)) % i32(n), k % 2);
    let a = dice(cell, 40u + 3u * u32(layer));
    let b = dice(cell, 41u + 3u * u32(layer));
    let c = dice(cell, 42u + 3u * u32(layer));
    if (c.x > s.knobs[0].y * 1.15) { continue; }
    let v = uv.y - .5 * (f32(k % 2) + a.x);
    let long = .2 + .24 * a.y;
    // 0 at the torn foot, 1 where the strip still holds
    let t = (v - round(v)) / long * .5 + .5;
    if (t <= 0. || t >= 1.) { continue; }
    let torn = s.knobs[0].w * (.16 * noise(vec2f(p.x, uv.y), vec2f(n * 5., 9.), 7u) + .08 * noise(uv, vec2f(n * 13., 31.), 8u));
    let girth = (.36 + .3 * b.x) * pow(saturate(t * 1.9), .55) * pow(saturate((1. - t) * 5.), .4);
    let off = x - lane - .5 - .5 * (b.y - .5) - .14 * sin(TAU * (t * .7 + b.z));
    let edge = girth + torn * (.4 + girth) - abs(off);
    if (edge <= 0.) { continue; }
    let side = off / max(girth, .02);
    // The rolled side stands clear and shows its warm back.
    let roll = exp(-edge / .07);
    let loose = curl * (1. - .7 * t) * (.35 + .65 * c.y);
    let top = .3 + .13 * f32(layer) + .05 * a.z + loose * (.12 * side * side + .16 * roll) + .05 * flute
      + fibres * (.014 * grain + .01 * fine);
    if (top <= h) { continue; }
    h = top;
    var skin = mix(s.colors[2].rgb, s.colors[3].rgb, smoothstep(.35, .95, .6 * c.z + .3 * f32(2 - layer) * .5 + .3 * glow));
    skin = temper(skin, .5 * (b.z - .5)) * (.84 + .24 * a.z);
    skin *= 1. + fibres * (.1 * grain + .1 * fine);
    skin = mix(skin, s.colors[1].rgb * 1.1, .75 * smoothstep(.35, .95, roll) * (.4 + .6 * loose));
    skin = mix(skin, s.colors[1].rgb, .3 * smoothstep(.75, 1., t));
    // Short level dashes, as on birch.
    let dash = spots(vec2f(p.x, uv.y), vec2f(n * 2., n * 11.), s.knobs[1].y * .8, .12, .55, 50u + u32(layer));
    let mark = smoothstep(.0, .4, dash.x);
    skin = mix(skin, s.colors[0].rgb, .62 * mark);
    h -= .012 * mark;
    color = skin;
    rough = .72 + .08 * mark;
  }
  color = mix(color, s.colors[0].rgb, .35 * smoothstep(.3, .1, h));
  return Surface(color, h, rough, 1.);
}
`),

// Colours: deep shade, body, sunlit tips, fresh growth.
recipe('moss', 'Moss cushions', {metres:1, relief:.09}, ['#131c0c', '#3b5623', '#75893c', '#b3ba62'], {
    clumps:[4, 2, 9], depth:[.7, 0, 1], tufts:[.6, 0, 1], sprigs:[.6, 0, 1],
    fresh:[.4, 0, 1], shade:[.6, 0, 1], drift:[.5, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let clumps = round(s.knobs[0].x);
  // Bend the lattice a little so no two cushions share an outline.
  let bend = vec2f(noise(uv, vec2f(clumps * 2.), 1u), noise(uv, vec2f(clumps * 2.), 2u));
  let p = uv + .07 * bend / clumps;
  let big = cushions(p, vec2f(clumps), .85, .05, 3u);
  let mid = cushions(p, vec2f(clumps * 3. - 1.), .9, .05, 4u);
  let small = cushions(p, vec2f(clumps * 8. + 1.), .95, .07, 5u);

  // The pile is thousands of leafy stars in five storeys, tallest on top.
  var star = 0.;
  var tip = 0.;
  for (var k = 0; k < 45; k++) {
    let layer = k / 9;
    let n = round(clumps * (8. + .8 * f32(layer)));
    let q = (p + dice(vec2i(layer, 6), 7u).xy) * n;
    let home = vec2i(floor(q)) + vec2i(k % 3, (k / 3) % 3) - 1;
    let a = dice(wrapped(home, vec2i(i32(n))), 20u + 2u * u32(layer));
    let d = q - vec2f(home) - .5 - .7 * (a.xy - .5);
    let r = length(d) / (.62 + .4 * a.z);
    if (r >= 1.) { continue; }
    let leaves = 7. + floor(3. * a.x);
    let turn = atan2(d.y, d.x) / TAU * leaves + 9. * a.z + .5 * r * (a.y - .5);
    // Each leaf is widest near its root and ends in a point.
    let t = abs(fract(turn) - .5) * TAU / leaves * r / (.2 * pow(1. - r, .7) + .02);
    if (t >= 1.) { continue; }
    let top = .16 * f32(layer) * .8 + .2 * a.y + .34 * r * (1.5 - r) + .1 * (1. - t);
    if (top > star) {
      star = top;
      tip = .3 * f32(layer) / 4. + .45 * r + .25 * a.y - .14 * smoothstep(.3, 0., t);
    }
  }
  let sharp = fade(clumps * 40.);
  star = mix(.6, star, sharp);
  tip = mix(.55, tip, sharp);

  let swell = big.x;
  let puff = mid.x;
  let tuft = small.x;
  let depth = s.knobs[0].y;
  let pile = s.knobs[0].w;
  var h = .03 + .5 * depth * swell + .3 * puff * (.5 + .5 * swell);
  h += s.knobs[0].z * .1 * (tuft - .3) + pile * .14 * star;

  let light = saturate(.12 + .46 * puff * (.4 + .6 * swell) + .2 * swell
    + .24 * s.knobs[0].z * (tuft - .45) + .95 * pile * (tip - .5));
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, smoothstep(.25, .95, light));
  let deep = s.knobs[1].y * (1. - smoothstep(-.02, .6, light));
  color = mix(color, s.colors[0].rgb, deep);
  // New growth gathers on some clumps and only on their tips.
  let young = smoothstep(.5, .85, .6 * mid.y + .4 * big.y + .2 * noise(uv, vec2f(5.), 8u));
  color = mix(color, s.colors[3].rgb, s.knobs[1].x * young * smoothstep(.4, .95, light));
  color = temper(color, s.knobs[1].z * (1.1 * (big.z - .5) + 1.1 * (mid.z - .5) + .5 * (small.y - .5)));
  color *= .84 + .32 * mid.w;
  return Surface(color, h, .95 - .1 * tip * light, 1. - .25 * deep);
}
`),

// Colours: shaded roots, blade, lit blade, dry blade.
recipe('turf', 'Short turf', {metres:1, relief:.05}, ['#1f2f12', '#46692c', '#91a853', '#bfae70'], {
    tufts:[14, 8, 26], length:[.75, 0, 1], width:[.6, 0, 1], comb:[.6, 0, 1],
    dry:[.08, 0, 1], patches:[.5, 0, 1], shade:[.5, 0, 1], bend:[.6, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  let field = fbm(uv, vec2f(3.), 3, 1u);
  let hue = noise(uv, vec2f(4.), 2u);
  // Blades lie mostly one way, which turns slowly over the ground.
  let lie = TAU * (.25 + .24 * noise(uv, vec2f(2.), 3u) + .07 * noise(uv, vec2f(6.), 4u));
  let spread = 3.4 * (1. - .8 * s.knobs[0].w);
  var h = .14 + .05 * noise(uv, vec2f(31.), 5u);
  var color = s.colors[0].rgb * (.9 + .4 * noise(uv, vec2f(60.), 6u));
  var rough = .95;

  // Eight layers of small tufts, three blades to a root. The tallest is seen.
  for (var k = 0; k < 72; k++) {
    let layer = k / 9;
    let level = f32(layer) / 7.;
    let n = count + f32((layer * 3) % 5);
    let p = (uv + dice(vec2i(layer, 6), 7u).xy) * n;
    let home = vec2i(floor(p)) + vec2i(k % 3, (k / 3) % 3) - 1;
    let cell = wrapped(home, vec2i(i32(n)));
    let salt = 20u + 4u * u32(layer);
    let root = p - vec2f(home) - .5 - .5 * (dice(cell, salt).xy - .5);
    if (dot(root, root) > 1.6) { continue; }
    for (var j = 1; j < 4; j++) {
      let b = dice(cell + vec2i(0, 64 * j), salt + 1u);
      let c = dice(cell + vec2i(64 * j, 0), salt + 2u);
      // d.x runs from root to tip
      let d = turned(root, lie + spread * (b.x + c.x - 1.));
      let t = d.x / ((.45 + .75 * s.knobs[0].y) * (.55 + .5 * c.y));
      if (t <= 0. || t >= 1.) { continue; }
      let girth = (.03 + .055 * s.knobs[0].z) * (.65 + .7 * b.y) * pow(1. - t, .6) * smoothstep(-.1, .2, t);
      let x = (d.y - s.knobs[1].w * .7 * (c.z - .5) * t * t) / girth;
      if (abs(x) >= 1.) { continue; }
      let top = .12 + .4 * level + .14 * b.z + .32 * t * (1.4 - .8 * t) + .03 * (1. - abs(x));
      if (top <= h) { continue; }
      h = top;
      // A blade is folded along its rib, so one half always catches more light.
      let light = saturate(.02 + .42 * t + .48 * level + .2 * (b.z - .5) + .07 * smoothstep(-.3, .3, x));
      var blade = mix(s.colors[1].rgb, s.colors[2].rgb, smoothstep(.15, 1., light + s.knobs[1].y * .5 * field));
      let straw = step(fract(b.y * 7.), s.knobs[1].x * (1. + 1.6 * field));
      blade = mix(blade, s.colors[3].rgb * (.7 + .4 * t), straw);
      blade = temper(blade, s.knobs[1].y * (1.1 * hue + 1.1 * (b.z - .5))) * (.74 + .5 * c.x);
      color = mix(s.colors[0].rgb, blade, 1. - s.knobs[1].z * (1. - smoothstep(-.05, .6, light)));
      rough = .74 - .1 * t;
    }
  }
  return Surface(color, h, rough, 1.);
}
`),

// Colours: soil, old leaf, dry leaf, bright leaf.
recipe('forest-floor', 'Forest floor', {metres:1.4, relief:.065}, ['#241a14', '#513322', '#8f6035', '#c0923f'], {
    leaves:[.75, 0, 1], size:[8, 4, 14], curl:[.6, 0, 1], twigs:[.5, 0, 1],
    crumbs:[.6, 0, 1], damp:[.35, 0, 1], colour:[.6, 0, 1], veins:[.6, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  // Loose soil first: crumbs of three sizes.
  let lump = cushions(uv, vec2f(11.), .95, .1, 1u);
  let crumb = cushions(uv, vec2f(47.), .95, .1, 2u);
  let grit = fbm(uv, vec2f(120.), 3, 3u);
  var h = .02 + .13 * lump.x + s.knobs[1].x * (.07 * crumb.x + .03 * grit);
  var color = s.colors[0].rgb * (.5 + .6 * lump.x + .5 * crumb.x * crumb.y + .3 * grit);
  color = temper(color, .6 * (lump.y - .5));
  var rough = .95;

  // Leaves fall in five layers. The highest one at this point is seen.
  let base = round(s.knobs[0].y);
  let hue = s.knobs[1].z;
  for (var k = 0; k < 45; k++) {
    let layer = k / 9;
    let level = f32(layer) / 4.;
    let n = base + f32(layer % 3) - 1.;
    let p = (uv + dice(vec2i(layer, 3), 4u).xy) * n;
    let home = vec2i(floor(p)) + vec2i(k % 3, (k / 3) % 3) - 1;
    let cell = wrapped(home, vec2i(i32(n)));
    let salt = 100u + 10u * u32(layer);
    let a = dice(cell, salt);
    let b = dice(cell, salt + 1u);
    let c = dice(cell, salt + 2u);
    if (c.z > s.knobs[0].x * 1.1) { continue; }
    let long = .46 + .3 * b.x;
    let q = turned(vec2f(home) + .5 + .8 * (a.xy - .5) - p, TAU * a.z) / long;
    // A slight bend along the midrib keeps outlines from looking stamped.
    let y = q.y + .4 * (b.y - .5) * (1. - q.x * q.x);
    let slim = .3 + .24 * b.z;
    let lobed = step(.74, c.x);
    let half = slim * pow(saturate(1. - q.x * q.x), .8) * (1. + .32 * q.x) * (1. + lobed * (.12 + .2 * cos(13. * q.x)));
    let rim = half - abs(y);
    let stem = select(1., abs(y) / .035, q.x < -.94 && q.x > -1.4);
    if (rim <= 0. && stem >= 1.) { continue; }
    let v = saturate(abs(y) / max(half, .001));
    let rib = bell(y, .03);
    let barb = abs(fract(4.5 * (q.x - .75 * abs(y) / slim) + .5) - .5) * 2.;
    let vein = max(rib, .6 * (1. - smoothstep(0., .3, barb)) * smoothstep(1., .5, v));
    // Dry leaves cup along the rib and lift at one end.
    let cup = s.knobs[0].z * (.12 * (c.y - .3) * v * v + .09 * (b.x - .3) * q.x * abs(q.x));
    var top = .15 + .15 * f32(layer) + .06 * a.x + cup;
    top += select(.018 * sqrt(saturate(1. - stem * stem)), .022 * (1. - vein) + .02 * smoothstep(0., .07, rim), rim > 0.);
    if (top <= h) { continue; }
    h = top;
    // Older leaves lie deeper and darker. A few keep some green or turn russet.
    var paint = mix(s.colors[1].rgb, s.colors[2].rgb, smoothstep(.1, .8, .6 * c.y + .4 * level));
    paint = mix(paint, s.colors[3].rgb, hue * smoothstep(.62, .95, .55 * b.y + .45 * a.y + .12 * level));
    paint = mix(paint, paint * vec3f(1.12, .62, .5), hue * step(.8, c.x * .6 + .4 * b.z));
    paint = mix(paint, paint * vec3f(.72, 1., .52), hue * step(c.x * .7 + .3 * a.x, .2));
    paint = temper(paint, 1.1 * hue * (b.z - .5)) * (.66 + .56 * a.y) * (.62 + .42 * level);
    paint *= 1. + .22 * noise(q * .13 + a.xy, vec2f(9.), 5u);
    paint *= 1. - .32 * smoothstep(.09, 0., rim) - .16 * smoothstep(.35, 1., abs(q.x));
    paint = mix(paint, mix(paint, s.colors[3].rgb, .4), s.knobs[1].w * vein);
    color = select(s.colors[2].rgb * .55, paint, rim > 0.);
    rough = .8 - .24 * s.knobs[1].y + .1 * vein;
  }

  // Twigs lie over the leaves, some of them forked.
  for (var k = 0; k < 27; k++) {
    let layer = k / 9;
    let n = 3. + f32(layer);
    let p = (uv + dice(vec2i(layer, 4), 6u).xy) * n;
    let home = vec2i(floor(p)) + vec2i(k % 3, (k / 3) % 3) - 1;
    let cell = wrapped(home, vec2i(i32(n)));
    let a = dice(cell, 200u + 10u * u32(layer));
    let b = dice(cell, 201u + 10u * u32(layer));
    if (b.x > s.knobs[0].w * .8) { continue; }
    let q = turned(p - vec2f(home) - .5 - .5 * (a.xy - .5), TAU * a.z);
    let long = .38 + .36 * b.y;
    let axis = .09 * sin(3.4 * q.x + TAU * b.z) + .02 * sin(11. * q.x + TAU * a.x);
    // The fork leaves the stem part of the way along.
    let away = max(0., q.x - (a.y - .5) * long);
    let fork = axis + select(-.55, .55, a.x > .5) * away;
    let split = b.z > .45 && away > 0. && away < .5 * long;
    let near_ = select(q.y - axis, q.y - fork, split && abs(q.y - fork) < abs(q.y - axis));
    let girth = (.026 + .02 * b.z) * (1. - .55 * smoothstep(-long, long, q.x)) * select(1., .7, near_ != q.y - axis);
    let end = saturate((long - abs(q.x)) / girth);
    let t = near_ / (girth * max(.001, sqrt(1. - (1. - end) * (1. - end))));
    if (abs(t) >= 1. || end <= 0.) { continue; }
    let body = sqrt(1. - t * t);
    let top = .66 + .08 * a.x + 1.7 * girth * body;
    if (top <= h) { continue; }
    let bark = noise(vec2f(q.x * .3, t * .08) + a.xy, vec2f(44., 24.), 7u);
    h = top + .012 * bark;
    color = mix(s.colors[1].rgb, s.colors[2].rgb, .3 + .5 * a.y + .2 * bark) * (.5 + .5 * body);
    rough = .88;
  }
  return Surface(color, h, rough, 1.);
}
`),

// Colours: damp hollow, soil, dry crumb, stone.
recipe('soil', 'Loose soil', {metres:1.2, relief:.09}, ['#21160f', '#533a29', '#8b6a4e', '#8f8474'], {
    clods:[6, 2, 14], crumbs:[.6, 0, 1], stones:[.35, 0, 1], size:[.5, 0, 1],
    damp:[.4, 0, 1], roots:[.2, 0, 1], variety:[.5, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let clods = round(s.knobs[0].x);
  let bend = vec2f(noise(uv, vec2f(9.), 1u), noise(uv, vec2f(9.), 2u));
  let p = uv + .012 * bend;
  let field = fbm(uv, vec2f(3.), 3, 3u);
  let big = cushions(p, vec2f(clods), .95, .06, 4u);
  let mid = cushions(p, vec2f(clods * 2.6 + 1.), .95, .05, 5u);
  let small = cushions(p + .004 * bend.yx, vec2f(clods * 6. + 1.), .95, .06, 6u);
  let grit = cushions(uv, vec2f(clods * 17. + 1.), .95, .09, 7u);
  let dust = fbm(uv, vec2f(150.), 2, 8u);
  let loose = smoothstep(-.35, .3, field + .2 * bend.x);
  // Clods of three sizes, each only here and there, with crumbs between them.
  let lump = big.x * smoothstep(.3, .6, big.y);
  let nut = mid.x * smoothstep(.35, .65, mid.y);
  let crumb = small.x * smoothstep(.3, .7, small.y);
  var h = .06 + .26 * lump + .22 * nut * (.5 + .5 * loose) + .06 * field;
  h += s.knobs[0].y * (.15 * crumb * (.4 + .6 * loose) + .06 * grit.x * (.3 + grit.y) + .016 * dust);

  let light = saturate(1.5 * (h - .15) + .2 * field + .25 * (small.y - .5));
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, smoothstep(.2, .95, light));
  color *= .72 + .24 * mid.z + .22 * small.z + .26 * grit.x * grit.z + .14 * dust;
  color = temper(color, s.knobs[1].z * (1.1 * (big.z - .5) + .9 * (small.w - .5)));
  let wet = s.knobs[1].x * smoothstep(.6, .05, light + .4 * field);
  color = mix(color, s.colors[0].rgb, saturate(.9 * wet + .6 * smoothstep(.2, .08, h)));
  var rough = .95 - .22 * wet;

  // Root threads wander just under the crumbs.
  let path = noise(uv + .03 * bend, vec2f(3.), 9u) + .2 * noise(uv, vec2f(13.), 10u);
  let thread = s.knobs[1].y * smoothstep(-.1, .3, noise(uv, vec2f(4.), 11u)) * (1. - smoothstep(.004, .02, abs(path)));
  h = mix(h, max(h, .34), thread);
  color = mix(color, s.colors[2].rgb * vec3f(1.05, .9, .75), .6 * thread);

  // Stones sit half buried in earth that has washed up round them.
  for (var k = 0; k < 27; k++) {
    let layer = k / 9;
    let n = select(select(19., 9., layer == 1), 4., layer == 0);
    let q = (uv + dice(vec2i(layer, 12), 13u).xy) * n;
    let home = vec2i(floor(q)) + vec2i(k % 3, (k / 3) % 3) - 1;
    let cell = wrapped(home, vec2i(i32(n)));
    let a = dice(cell, 30u + 4u * u32(layer));
    let b = dice(cell, 31u + 4u * u32(layer));
    let c = dice(cell, 32u + 4u * u32(layer));
    if (b.x > s.knobs[0].z * select(.9, 1.3, layer == 0)) { continue; }
    let size = (.1 + .26 * s.knobs[0].w) * (.55 + .8 * b.y * b.y);
    var d = turned(q - vec2f(home) - .5 - .75 * (a.xy - .5), TAU * a.z) / size;
    d.y *= 1.1 + .45 * b.z;
    // Between a circle and a squarer pebble, never quite regular.
    let angle = atan2(d.y, d.x);
    let r = length(d) * (1. + .08 * sin(2. * angle + TAU * c.x) + .07 * sin(3. * angle + TAU * c.y) + .03 * sin(5. * angle));
    if (r >= 1.5) { continue; }
    // Earth banks up against the stone before it disappears under it.
    h += .05 * smoothstep(1.5, 1., r) * select(.3, 1., layer == 0);
    if (r >= 1.) { continue; }
    let dome = pow(1. - r * r, .6);
    let face = fbm(uv + a.xy, vec2f(50.), 4, 14u);
    let top = .02 + .14 * c.x + (.16 + 1.1 * size) * dome * select(.5, .9, layer == 0) + .05 * dot(d, c.xy - .5) + .012 * face;
    if (top <= h) { continue; }
    let proud = smoothstep(0., .06, top - h);
    h = top;
    var stone = mix(s.colors[3].rgb, s.colors[2].rgb, .8 * c.z) * (.42 + .75 * b.z) * (.75 + .3 * dome);
    stone = temper(stone, 1.6 * s.knobs[1].z * (c.y - .5)) * (1. + .4 * face);
    color = mix(color, stone, (.35 + .65 * proud) * (1. - .35 * smoothstep(.0, .5, -face)));
    rough = .78 + .1 * face;
  }
  return Surface(color, h, rough, 1.);
}
`),

// Colours: trough, sand, crest, coarse grit.
recipe('sand-ripples', 'Rippled sand', {metres:1.6, relief:.05}, ['#8f6f4a', '#c9a470', '#ecd2a0', '#6b5138'], {
    ripples:[11, 3, 30], waver:[.5, 0, 1], forks:[5, 0, 8], steep:[.55, 0, 1],
    grain:[.5, 0, 1], grit:[.4, 0, 1], dunes:[.5, 0, 1], cross:[.35, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  let slow = noise(uv, vec2f(2.), 1u);
  let drift = noise(uv, vec2f(5., 3.), 2u);
  let sway = noise(uv, vec2f(11., 7.), 3u);
  let flow = bands(uv, count, s.knobs[0].z, 4u);
  let phase = flow.x + s.knobs[0].y * (1.5 * slow + .62 * drift + .16 * sway);

  // A long climb up the windward side, a short fall down the lee.
  let t = fract(phase);
  let peak = .5 + .32 * s.knobs[0].w;
  let climb = select((1. - t) / (1. - peak), t / peak, t < peak);
  let wave = mix(.45, mix(.5 - .5 * cos(.5 * TAU * climb), climb * climb * (3. - 2. * climb), .5), flow.y);
  let force = .62 + .38 * smoothstep(-.5, .5, noise(uv, vec2f(4., 5.), 5u) + .4 * drift);

  // Small ripples run through the troughs at a slant.
  let minor = bands(uv + vec2f(0., .02 * drift), 3. * count, 0., 6u).x + 3. * uv.x + 1.4 * sway + 2. * drift;
  let small = (.5 + .5 * cos(TAU * minor)) * s.knobs[1].w * smoothstep(.75, .1, wave);
  let dune = fbm(uv, vec2f(2.), 2, 7u);
  let speck = noise(uv, vec2f(260.), 8u) * fade(260.);
  let dust = fbm(uv, vec2f(130.), 2, 9u);
  var h = .2 + .56 * wave * force + .2 * s.knobs[1].z * dune + .05 * small;
  h += s.knobs[1].x * (.012 * dust + .01 * speck);

  let light = .1 + .85 * wave * force + .3 * dune * s.knobs[1].z + .12 * small;
  var color = mix(s.colors[0].rgb, s.colors[1].rgb, smoothstep(-.1, .45, light));
  color = mix(color, s.colors[2].rgb, .85 * smoothstep(.45, 1.05, light));
  color = temper(color, .5 * slow + .3 * drift);
  color *= 1. + s.knobs[1].x * (.12 * dust + .16 * speck);
  // Heavy dark grains settle in the troughs and just behind the crests.
  let coarse = spots(uv, vec2f(190.), .75, .2, .5, 10u);
  let settle_ = s.knobs[1].y * (smoothstep(.45, .0, wave) + .12) * smoothstep(-.4, .4, noise(uv, vec2f(9., 14.), 11u) + .2);
  let grit = smoothstep(.0, .35, coarse.x) * step(coarse.y, settle_) * fade(190.);
  color = mix(color, mix(s.colors[3].rgb, s.colors[2].rgb * 1.05, step(.8, coarse.z)), .8 * grit);
  h += .012 * grit;
  return Surface(color, h, .92 - .06 * speck - .18 * grit, 1.);
}
`),

// Colours: hollow, snow, crest, deepest fold.
recipe('snow', 'Wind-packed snow', {metres:2, relief:.14}, ['#a3bcdc', '#dae5f0', '#fafcfd', '#7d9fcd'], {
    drifts:[3, 1, 8], wind:[.5, 0, 1], scallops:[.5, 0, 1], grain:[.5, 0, 1],
    sparkle:[.5, 0, 1], shade:[.5, 0, 1], crust:[.3, 0, 1],
}, /* wgsl */ `
// A long soft back and a short face, from 0 to 1 and round at both ends.
fn swell(phase: f32, peak: f32) -> f32 {
  let t = fract(phase);
  let climb = select((1. - t) / (1. - peak), t / peak, t < peak);
  return climb * climb * (3. - 2. * climb);
}
fn surface(uv: vec2f, s: Spec) -> Surface {
  let drifts = round(s.knobs[0].x);
  let bend = vec2f(noise(uv, vec2f(3.), 1u), noise(uv, vec2f(3.), 2u));
  let p = uv + .06 * bend;
  // Full round drifts, smoothed over by the next fall.
  let form = cushions(p, vec2f(drifts), .9, .2, 3u);
  let roll = fbm(p, vec2f(drifts + 2.), 2, 4u);

  // Wind packs the open places into low overlapping tongues.
  let sway = noise(uv, vec2f(7., 5.), 5u);
  let fray = noise(uv, vec2f(11., 7.), 6u);
  let gust = smoothstep(-.3, .35, noise(uv, vec2f(3., 4.), 7u) + .5 * (form.x - .4));
  let broad = uv.y * 6. + .65 * bend.y + .28 * sway + .06 * fray;
  let tongue = swell(broad, .78) * smoothstep(-.45, .2, noise(uv, vec2f(5., 6.), 8u));
  let narrow = uv.y * 19. + 1.5 * bend.y + .5 * sway + .2 * fray;
  let scallop = swell(narrow, .7) * smoothstep(-.3, .3, noise(uv, vec2f(9., 13.), 9u));
  let powder = fbm(uv, vec2f(75.), 4, 10u);
  let crystal = noise(uv, vec2f(300.), 11u) * fade(300.);

  let wind = s.knobs[0].y * gust;
  let ripple = s.knobs[0].z * gust * (.35 + .65 * tongue);
  var h = .08 + .46 * form.x + .14 * roll + .17 * wind * tongue + .045 * ripple * scallop;
  h += s.knobs[0].w * (.012 * powder + .006 * crystal);

  // Blue gathers in the folds, clean white stays on every crest.
  let light = .08 + .72 * form.x + .3 * roll + .5 * wind * (tongue - .35) + .3 * ripple * (scallop - .4) + .08 * powder;
  let shade = s.knobs[1].y * 2.;
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, smoothstep(.3, .8, light));
  color = mix(color, s.colors[0].rgb, saturate(shade * .8 * smoothstep(.55, .12, light)));
  color = mix(color, s.colors[3].rgb, saturate(shade * .4 * smoothstep(.22, -.05, light)));
  color *= 1. + .035 * powder * s.knobs[0].w;

  // Some crystals lie flat to the light. Only roughness knows about them, so
  // they glint near by and fade to a soft sheen far away.
  let flake = dice(vec2i(floor(uv / (2. * pixel))), 12u);
  let glint = s.knobs[1].x * step(.985, flake.x) * (.4 + .6 * flake.y);
  let glaze = s.knobs[1].z * smoothstep(.3, .9, tongue) * gust;
  return Surface(color, h, saturate(.82 - .3 * glaze - .62 * glint + .05 * powder), 1.);
}
`),

// Colours: deep water, ice, cloudy ice, fracture white.
recipe('ice', 'Clear ice', {metres:1.6, relief:.012}, ['#114461', '#4a92b0', '#a4cedb', '#eaf6fa'], {
    cracks:[2, 1, 6], veils:[.6, 0, 1], bubbles:[.45, 0, 1], scratches:[.5, 0, 1],
    frost:[.35, 0, 1], cloud:[.5, 0, 1], melt:[.5, 0, 1],
}, /* wgsl */ `
// Straight strokes along a whole-number direction, so they meet across the tile.
fn strokes(uv: vec2f, dir: vec2f, count: f32, share: f32, salt: u32) -> f32 {
  let c = dot(uv, dir) * count + .35 * noise(uv, vec2f(2.), salt + 5u);
  let id = i32(floor(c));
  let n = i32(count);
  let r = dice(vec2i(((id % n) + n) % n, 7), salt);
  if (r.x > share) { return 0.; }
  let gap = abs(fract(c) - .2 - .6 * r.y) / (count * length(dir));
  let hold = smoothstep(-.15, .25, noise(uv + r.yz, vec2f(3.), salt + 6u));
  return hold * (.35 + .65 * r.z) * (1. - smoothstep(0., .0011 + .6 * pixel, gap));
}

fn surface(uv: vec2f, s: Spec) -> Surface {
  let bend = vec2f(fbm(uv, vec2f(4.), 3, 1u), fbm(uv, vec2f(4.), 3, 2u));
  let jag = vec2f(noise(uv, vec2f(23.), 3u), noise(uv, vec2f(23.), 4u));
  let cloud = fbm(uv + .08 * bend, vec2f(2.), 5, 5u);
  let wisp = saturate(1. - abs(noise(uv + .1 * bend, vec2f(3., 5.), 6u)));
  var color = mix(s.colors[0].rgb, s.colors[1].rgb, smoothstep(-.42, .3, cloud));
  color = mix(color, s.colors[2].rgb, s.knobs[1].y * (.8 * smoothstep(.0, .5, cloud) + .4 * pow(wisp, 7.)));

  // A few long fractures cross the sheet, taper out and throw off thin forks.
  // Each dives away at an angle: a bright line, then a fading veil.
  let n = round(s.knobs[0].x);
  let main_ = cells(uv + .05 * bend + .0035 * jag, vec2f(n), .95, .008, 10u);
  let far = main_.edge / n;
  let hold = smoothstep(-.1, .3, noise(uv, vec2f(3.), 12u));
  let fork = cells(uv + .03 * bend.yx + .004 * jag, vec2f(5. * n), .95, .01, 11u);
  let near_ = hold * exp(-far / .05) * smoothstep(-.1, .35, noise(uv, vec2f(7.), 13u));
  let hair = 1.2 * pixel;
  let line = max(hold * (1. - smoothstep(.0012 * hold, .0022 * hold + hair, far)),
                 .6 * near_ * (1. - smoothstep(.0004, .0012 + hair, fork.edge / (5. * n))));
  let streak = .55 + .45 * noise(uv + .02 * bend, vec2f(37., 23.), 14u);
  let dive = step(.35, main_.id.x) * exp(-far / (.02 + .07 * main_.id.y));
  let veil = streak * (hold * dive + .5 * near_ * step(.5, fork.id.x) * exp(-fork.edge / .16));
  color = mix(color, s.colors[2].rgb, saturate(s.knobs[0].y * 1.3 * veil));
  color = mix(color, s.colors[3].rgb, saturate(.8 * line + .35 * s.knobs[0].y * veil * veil));

  // Bubbles froze in on the way up, in loose crowds: small pearls, soft edged.
  let crowd = smoothstep(.0, .5, noise(uv, vec2f(4.), 20u) + .1);
  for (var k = 0; k < 3; k++) {
    let many = 17. * pow(2., f32(k));
    let b = spots(uv + .004 * bend, vec2f(many), s.knobs[0].z, .02 + .03 * crowd, .03 + .3 * crowd, 21u + u32(k));
    let body = smoothstep(.0, .3, b.x);
    // brighter above, where the pocket is thinnest
    let pearl = body * (.4 + .5 * b.z) * (1. - .45 * smoothstep(.35, .8, b.x));
    color = mix(color, s.colors[3].rgb, .8 * pearl);
  }

  // Skates and grit have scored the top.
  var score = 0.;
  score = max(score, strokes(uv, vec2f(2., 1.), 9., .5, 30u));
  score = max(score, strokes(uv, vec2f(1., -3.), 7., .45, 31u));
  score = max(score, strokes(uv, vec2f(3., 2.), 8., .4, 32u));
  score = max(score, strokes(uv, vec2f(-1., 1.), 13., .45, 33u));
  score = max(score, strokes(uv, vec2f(1., 4.), 6., .4, 34u));
  score *= s.knobs[0].w;
  let rime = s.knobs[1].x * smoothstep(.05, .55, fbm(uv + .05 * bend, vec2f(4.), 6, 40u) + .12);
  let bloom = saturate(rime * (.75 + .6 * noise(uv, vec2f(120.), 41u)));
  color = mix(color, s.colors[3].rgb, .4 * score + .5 * bloom);

  let wave = cushions(uv + .03 * bend, vec2f(7.), .9, .3, 42u).x;
  let h = .45 + s.knobs[1].z * (.3 * (wave - .5) + .22 * bend.x) - .13 * score - .12 * line + .06 * bloom;
  let rough = .07 + .3 * score + .42 * bloom + .16 * line + .04 * saturate(cloud);
  return Surface(color, h, rough, 1.);
}
`),

// Colours: pits and seams, stone, worn ridges, lichen.
recipe('boulder', 'Rounded boulder', {metres:1.6, relief:.14}, ['#2f2d2b', '#6b6963', '#a5a195', '#8f9a76'], {
    bulges:[3, 1, 7], pits:[.35, 0, 1], speckle:[.5, 0, 1], lichen:[.4, 0, 1],
    seams:[.35, 0, 1], stain:[.4, 0, 1], polish:[.3, 0, 1], chips:[.6, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let bulges = round(s.knobs[0].x);
  let chips = s.knobs[1].w;
  let bend = vec2f(fbm(uv, vec2f(4.), 2, 1u), fbm(uv, vec2f(4.), 2, 2u));
  let p = uv + .05 * bend;
  // Broad swellings. Weather then cuts scoops out of them, and only where a
  // scoop lies below the swelling does it leave a worn ridge.
  let form = cushions(p, vec2f(bulges), .8, .2, 3u);
  let wave = fbm(uv, vec2f(bulges + 2.), 3, 6u);
  let whole = .3 + .5 * form.x + .16 * wave;
  let scoop = facets(p, vec2f(bulges + 2.), .04, 4u);
  let cut = .3 + .62 * scoop.x + .06 * wave;
  let chip = facets(p + .01 * bend.yx, vec2f(bulges * 4. + 1.), .035, 5u);
  let nick = whole - .1 + .36 * chip.x;
  var h = smin(whole, mix(whole + .2, cut, saturate(chips * 1.6)), .05);
  let ridge = bell(whole - cut, .07) * saturate(chips * 1.6);
  h = smin(h, mix(h + .2, nick, saturate(chips * 1.4)), .035);
  let worn = fbm(p, vec2f(19.), 3, 7u);
  let grain = fbm(uv, vec2f(90.), 3, 8u);
  h += .022 * worn + .007 * grain;

  // Weather pits of two sizes with soft brims.
  let q = uv + .006 * vec2f(worn, -worn) + .02 * bend;
  let large = spots(q, vec2f(9.), .5 * s.knobs[0].y, .06, .3, 20u);
  let tiny = spots(q, vec2f(41.), .5 * s.knobs[0].y, .1, .36, 21u);
  let pit = max(smoothstep(0., .8, large.x), .7 * smoothstep(0., .8, tiny.x));
  h -= .035 * smoothstep(-.2, .9, large.x) + .012 * smoothstep(-.1, .9, tiny.x);
  // Seams follow a few broad joints and close up here and there.
  let joint = cells(uv + .06 * bend + .008 * worn, vec2f(2.), .9, .02, 22u);
  let seam = s.knobs[1].x * bell(joint.edge, .007 + .008 * saturate(worn)) * smoothstep(-.2, .2, noise(uv, vec2f(5.), 9u));
  h -= .05 * seam;

  let light = .24 + 1.1 * (h - .5) + .3 * ridge * smoothstep(-.3, .3, worn) + .5 * worn + .2 * wave;
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, saturate(light));
  color = temper(color, .5 * bend.x + .25 * (scoop.z - .5));
  let fleck = smoothstep(.25, .6, noise(uv, vec2f(170.), 10u)) - smoothstep(.25, .6, noise(uv, vec2f(130.), 11u));
  color *= 1. + s.knobs[0].z * (.24 * fleck * fade(170.) + .3 * grain);
  color *= 1. - .4 * s.knobs[1].y * smoothstep(-.05, .4, fbm(uv + .03 * bend, vec2f(8., 2.), 4, 12u));
  color = mix(color, s.colors[0].rgb, saturate(.5 * pit + .8 * seam + .5 * smoothstep(.45, .2, h)));

  // Lichen crusts gather in colonies, large ones ringed by small.
  let ragged = fbm(uv, vec2f(17.), 5, 13u);
  let colony = s.knobs[0].w * smoothstep(-.2, .5, noise(uv, vec2f(3.), 15u) + .1 * worn);
  let w = uv + .022 * vec2f(ragged, fbm(uv, vec2f(17.), 4, 16u));
  let old = spots(w, vec2f(6.), .8, .02 + .2 * colony, .04 + 1.7 * colony, 30u);
  let young = spots(w, vec2f(19.), .5, .02 + .1 * colony, .04 + 1.3 * colony, 31u);
  var bloom = old;
  if (young.x > old.x) { bloom = young; }
  // Thin at the rim, broken where the stone shows through from below.
  let body = bloom.x + .7 * ragged - .05;
  let warts = cushions(uv, vec2f(103.), .95, .08, 17u).x;
  let crust = smoothstep(0., .16, body) * smoothstep(.02, .14, colony) * smoothstep(-.55, .1, noise(uv, vec2f(53.), 18u) + .6 * warts - .1);
  let margin = crust * (1. - smoothstep(.06, .35, body));
  h += crust * (.003 + .009 * warts);
  var hue = mix(s.colors[3].rgb, s.colors[2].rgb, .6 * step(.6, bloom.z));
  hue = mix(hue, s.colors[3].rgb * vec3f(1.3, .82, .3), .8 * step(.86, bloom.w));
  color = mix(color, hue * (.62 + .34 * warts + .2 * margin), .68 * crust);
  let rough = .82 - .34 * s.knobs[1].z * smoothstep(.3, .8, h) + .1 * pit + .12 * crust + .05 * grain;
  return Surface(color, h, rough, 1. - .2 * pit);
}
`),

// Colours: shaded seam, stone, pale bed, iron-stained bed.
recipe('strata', 'Layered sandstone', {metres:2, relief:.2}, ['#4a3025', '#b08360', '#dfc6a2', '#9b5a40'], {
    beds:[5, 2, 12], wave:[.45, 0, 1], ledges:[.6, 0, 1], laminae:[.5, 0, 1],
    joints:[.4, 0, 1], hollows:[.4, 0, 1], bands:[.6, 0, 1], stain:[.35, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  let slow = fbm(uv, vec2f(2.), 2, 1u);
  let chip = fbm(uv, vec2f(11., 9.), 4, 2u);
  // Beds roll together, and each one swells and pinches along its length.
  let y = uv.y + s.knobs[0].y * (.08 * slow + .06 * noise(uv, vec2f(2., count), 12u)) + .003 * chip;
  let bed = slot(y, count, .9, 3u);
  // Some beds are one massive block, others a stack of thin sheets.
  let sheets = 1. + floor(4.4 * bed.id.y * bed.id.y);
  let u = (bed.at + .24 * (bed.id.z - .5) * sin(TAU * bed.at)) * sheets;
  let id = dice(vec2i(bed.index, i32(floor(u))), 4u);
  let id2 = dice(vec2i(bed.index, i32(floor(u))), 5u);
  let thick = bed.wide / (sheets * count);
  // Rain rounds the upper edge of a sheet. The lower one stays crisper.
  let foot = fract(u) * thick + .006 * chip;
  let head = (1. - fract(u)) * thick + .009 * chip;
  let brow = shoulder(foot, .016 + .1 * thick) * shoulder(head, .022 + .28 * thick);
  let proud = mix(.45, id.x, .5 + .5 * s.knobs[0].z) * mix(1., .62, step(1.5, sheets));

  // Weather scoops the faces and splits them along upright joints.
  let scoop = facets(uv + vec2f(.02, .012) * chip, vec2f(6., count * 1.7), .07, 6u);
  let block = slot(uv.x + .014 * chip + .37 * id2.x, 2. + floor(3. * id2.y), .8, 40u + u32(bed.index * 8 + i32(floor(u))));
  let split = min(1., 1.6 * s.knobs[1].x) * step(.62, block.id.y) * smoothstep(.04, .1, thick);
  let gap = block.edge / (2. + floor(3. * id2.y)) + .004 * chip;
  let joint = split * (1. - smoothstep(.0, .006, gap));
  let cheek = mix(1., shoulder(gap, .03), split);

  // Old dunes: fine layers inside a bed, some lying at a slant.
  let slant = floor(3. * bed.id.z) - 1.;
  let bandwise = y * count * 8. + 4. * slant * uv.x + .5 * noise(uv, vec2f(5., 9.), 7u);
  let strength = smoothstep(-.3, .5, noise(vec2f(uv.x, y), vec2f(2., count * 7.), 8u));
  let lamina = (.5 - .5 * cos(TAU * bandwise)) * strength;
  let grain = fbm(uv, vec2f(120.), 3, 9u);

  // Salt eats round pockets under the harder beds.
  let pocket = spots(uv + .016 * vec2f(chip, slow), vec2f(7., count * 2.), .5 * s.knobs[1].y, .12, .75, 10u);
  let hollow = smoothstep(-.05, .7, pocket.x + .3 * chip) * brow;

  let ledge = s.knobs[0].z;
  var h = .1 + ledge * (.55 * proud * brow * cheek + .08 * brow) + .12 * slow;
  h += .13 * scoop.x * brow + .05 * chip + s.knobs[0].w * .022 * lamina * brow + .008 * grain;
  h -= .13 * hollow + .07 * joint;

  let tone = saturate(.36 + 1.1 * (id.y - .5) * s.knobs[1].z + .22 * (scoop.x - .5) + .3 * chip + .2 * brow * proud
    - .3 * s.knobs[0].w * lamina);
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, tone);
  let iron = s.knobs[1].z * smoothstep(.5, .85, id.z + .3 * chip);
  color = mix(color, s.colors[3].rgb, .85 * iron);
  color = temper(color, .9 * (id2.z - .5) + .5 * slow + .4 * (scoop.z - .5)) * (.86 + .2 * scoop.x);
  color *= 1. + .22 * grain + .16 * scoop.y * brow;
  let under = 1. - smoothstep(0., .55, brow);
  color = mix(color, s.colors[0].rgb, saturate(.8 * under * smoothstep(-.01, .06, thick) + .7 * joint + .5 * hollow));
  // Rain draws dark curtains down from the ledges.
  let curtain = s.knobs[1].w * smoothstep(.0, .5, fbm(uv + vec2f(.01 * chip, 0.), vec2f(15., 2.), 3, 11u) + .25 * slow);
  color *= 1. - .45 * curtain;
  return Surface(color, h, .9 - .05 * brow + .05 * grain, 1. - .2 * under);
}
`),

// Colours: joint, dark stone, light stone, moss in the joints.
recipe('cobbles', 'Cobbles', {metres:1.4, relief:.08}, ['#40352b', '#716e69', '#aca392', '#5f6b36'], {
    stones:[7, 3, 14], gap:[.4, 0, 1], round:[.6, 0, 1], uneven:[.5, 0, 1],
    worn:[.5, 0, 1], moss:[.3, 0, 1], variety:[.5, 0, 1], pits:[.35, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  let bend = vec2f(noise(uv, vec2f(13.), 1u), noise(uv, vec2f(13.), 2u));
  let wander = vec2f(noise(uv, vec2f(3.), 3u), noise(uv, vec2f(3.), 4u));
  let stone = cells(uv + .02 * wander + .005 * bend, vec2f(count, round(count * 1.15)), .62, .07, 5u);
  let edge = stone.edge - .012 - .075 * s.knobs[0].y;
  let dome = shoulder(edge, .1 + .26 * s.knobs[0].z);
  let tilt = dot(stone.at, dice(vec2i(vec2f(97.) * stone.id.xy), 6u).xy - .5);
  let face = fbm(uv + stone.id.xy, vec2f(21.), 4, 7u);
  let speck = noise(uv, vec2f(170.), 8u) * fade(170.);
  let dent = spots(uv + .01 * bend, vec2f(count * 5.), .45 * s.knobs[1].w, .08, .34, 9u);
  let pit = smoothstep(0., .8, dent.x) * smoothstep(.3, .8, dome);

  // Sand and small gravel fill the joints, and moss where it stays damp.
  let gravel = cushions(uv, vec2f(83.), .95, .1, 10u);
  let silt = fbm(uv, vec2f(29.), 4, 11u);
  let damp = s.knobs[1].y * smoothstep(-.3, .35, noise(uv, vec2f(3.), 12u) + .3 * silt);
  let clump = cushions(uv + .006 * bend, vec2f(29.), .95, .1, 13u);
  let tuft = clump.x * (.7 + .3 * gravel.x);
  let green = saturate(2.2 * damp);
  var fill = .17 + .05 * silt + .05 * gravel.x * smoothstep(.35, .8, gravel.y);
  fill = mix(fill, .2 + .13 * tuft, green);
  let inside = smoothstep(-.012, .02, edge);
  var h = mix(fill, max(fill, .24 + dome * (.42 + s.knobs[0].w * (.26 * (stone.id.z - .5) + .3 * tilt)) + .03 * face - .05 * pit), inside);

  var joint = s.colors[0].rgb * (.72 + .5 * silt + .3 * gravel.x * gravel.z);
  joint = mix(joint, s.colors[2].rgb * .7, .45 * smoothstep(.75, .9, gravel.y) * gravel.x);
  let moss = s.colors[3].rgb * (.3 + 1.05 * tuft + .3 * (clump.y - .5));
  joint = mix(joint, moss, green);

  let vary = s.knobs[1].z;
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, saturate(.18 + 1.1 * vary * (stone.id.x - .2) + .22 * dome * s.knobs[1].x + .4 * face));
  color = temper(color, 1.9 * vary * (stone.id.y - .5)) * (.78 + .4 * stone.id.z);
  color *= 1. + .16 * speck + .1 * bend.x;
  color = mix(color, s.colors[0].rgb, saturate(.55 * pit + .55 * (1. - smoothstep(.05, .6, dome))));
  // Moss climbs a little way up the nearest stones.
  let climb = green * smoothstep(.1, .0, edge - .05 * (tuft - .4)) * inside;
  color = mix(mix(joint, color, inside), moss, climb);
  h += .035 * climb * tuft;
  let polish = s.knobs[1].x * smoothstep(.5, 1., dome) * inside;
  return Surface(color, h, mix(.95, .8 - .36 * polish + .1 * face + .12 * climb, inside), 1.);
}
`),

// Colours: sand, grey stone, pale stone, russet stone.
recipe('pebbles', 'Loose pebbles', {metres:2, relief:.13}, ['#b09a78', '#6b6f70', '#cdc3af', '#85604b'], {
    amount:[.6, 0, 1], size:[.175, .08, .35], spread:[.6, 0, 1], sand:[.4, 0, 1],
    round:[.7, 0, 1], variety:[.6, 0, 1], wet:[.25, 0, 1], veins:[.35, 0, 1],
}, /* wgsl */ `
// Five sizes of stone lie loose in five lattices. An empty cell has radius 0.
struct Stone {
  at: vec2f,
  radius: f32,
  id: vec3f,
}
fn lattice(k: i32, s: Spec) -> f32 {
  return round(1.05 / s.knobs[0].y * pow(mix(1.25, 2.15, s.knobs[0].z), f32(k)));
}
fn stoneIn(cell: vec2i, k: i32, n: f32, s: Spec) -> Stone {
  let home = wrapped(cell, vec2i(i32(n)));
  let a = dice(home, 20u + u32(k));
  let b = dice(home, 30u + u32(k));
  let share = s.knobs[0].x * (.75 + .15 * f32(k));
  return Stone((vec2f(cell) + a.xy) / n, select(0., mix(.3, .525, b.x * b.x) / n, a.z < share), b);
}
// The larger of two stones that would touch keeps its place.
fn stands(me: Stone, cell: vec2i, k: i32, n: f32, s: Spec) -> bool {
  for (var i = 0; i < 9; i++) {
    let other = stoneIn(cell + vec2i(i % 3, i / 3) - 1, k, n, s);
    if (other.radius > me.radius && distance(other.at, me.at) < .94 * (other.radius + me.radius)) { return false; }
  }
  return true;
}
// Smaller stones settle where the larger ones leave room.
fn settles(me: Stone, k: i32, s: Spec) -> bool {
  for (var j = 0; j < k; j++) {
    let n = lattice(j, s);
    let home = vec2i(floor(me.at * n));
    for (var i = 0; i < 9; i++) {
      let cell = home + vec2i(i % 3, i / 3) - 1;
      let other = stoneIn(cell, j, n, s);
      if (other.radius > 0. && distance(other.at, me.at) < .9 * other.radius + .6 * me.radius && stands(other, cell, j, n, s)) { return false; }
    }
  }
  return true;
}
fn surface(uv: vec2f, s: Spec) -> Surface {
  let slow = vec2f(noise(uv, vec2f(3.), 1u), noise(uv, vec2f(3.), 2u));
  let silt = fbm(uv, vec2f(23.), 4, 3u);
  let speck = noise(uv, vec2f(230.), 4u) * fade(230.);
  let bed = .13 + .04 * slow.x + .025 * noise(uv, vec2f(8.), 5u) + .014 * silt;
  let sharp = mix(24., 2.6, pow(s.knobs[1].x, .45));
  let grow = 1. + log(1.25 * TAU * sharp) / (2. * sharp);
  let steep = min(8.5, 1.48 / s.knobs[0].y);

  var h = bed;
  var best = Stone(vec2f(0.), 0., vec3f(0.));
  var local = vec2f(0.);
  var crown = 0.;
  var hug = 0.;
  for (var k = 0; k < 5; k++) {
    let n = lattice(k, s);
    if (fade(1.5 * n) == 0.) { break; }
    let home = vec2i(floor(uv * n));
    for (var i = 0; i < 9; i++) {
      let cell = home + vec2i(i % 3, i / 3) - 1;
      let stone = stoneIn(cell, k, n, s);
      if (stone.radius == 0.) { continue; }
      var q = (uv - stone.at) / stone.radius;
      if (dot(q, q) > 2.6) { continue; }
      // Seven worn faces, a little different on every stone.
      let long = sqrt(1. + .5 * stone.id.y);
      q = turned(q, TAU * fract(7. * stone.id.z)) * vec2f(1. / long, long);
      var sum = 0.;
      for (var j = 0; j < 7; j++) {
        let a = TAU * (f32(j) + .45 * fract(stone.id.x * f32(13 + 8 * j))) / 7.;
        sum += exp(sharp * grow * dot(q, vec2f(cos(a), sin(a))) / (.87 + .26 * fract(stone.id.y * f32(11 + 6 * j))));
      }
      let d = max(0., log(sum / 7.) / sharp);
      let dome = pow(max(0., 1. - pow(d, 1.5)), .62);
      let tilt = dot(q, fract(vec2f(11., 17.) * stone.id.xy) - .5);
      let top = bed + stone.radius * steep * (dome * (.85 + .3 * fract(3. * stone.id.z)) + .2 * tilt * dome - .1 - .25 * fract(5. * stone.id.z));
      let near_ = k < 3 && d > .9;
      if (top <= h && !near_) { continue; }
      if (!stands(stone, cell, k, n, s) || !settles(stone, k, s)) { continue; }
      if (k > 0) {
        // Open sand between drifts of gravel.
        let bare = noise(stone.at, vec2f(4.), 7u) + .6 * noise(stone.at, vec2f(9.), 8u);
        if (bare + .6 * (stone.id.x - .5) > mix(1.1, -.7, s.knobs[0].w)) { continue; }
      }
      if (near_) { hug = max(hug, (1. - smoothstep(.95, 1.45, d)) * min(1., sqrt(stone.radius * 12.))); }
      if (top > h) {
        h = top;
        best = stone;
        local = q;
        crown = dome;
      }
    }
  }

  // Fine gravel gathers in the same drifts. Sand banks up against the big ones.
  let small = cells(uv, vec2f(83.), .9, .17, 11u);
  let centre = uv - small.at / 83.;
  let drift = noise(centre, vec2f(4.), 7u) + .6 * noise(centre, vec2f(9.), 8u) + 1.5 * (small.id.x - .5);
  let loose = shoulder(small.edge - .12 * small.id.z, .24) * step(drift, mix(1.1, -.9, s.knobs[0].w)) * fade(83.);
  let bank = bed + .03 * hug + .035 * loose * (.5 + small.id.y);
  let bare = 1. - smoothstep(0., .018, h - bank);
  h = max(h, bank);
  let grit = spots(uv, vec2f(140.), .5, .2, .5, 6u);
  let grain = smoothstep(0., .5, grit.x) * fade(140.);
  var sand = s.colors[0].rgb * (.92 + .16 * silt + .1 * slow.y + .22 * speck);
  sand = mix(sand, mix(s.colors[1].rgb, s.colors[2].rgb, grit.y), .55 * grain);
  let chip = mix(mix(s.colors[1].rgb, s.colors[2].rgb, small.id.y), s.colors[3].rgb, step(.78, small.id.z)) * (.6 + .6 * fract(9. * small.id.x));
  sand = mix(sand * (1. - .3 * hug), chip, .85 * loose);

  let vary = s.knobs[1].y;
  let tone = dice(vec2i(best.id.xy * 9973.), 50u);
  let more = dice(vec2i(best.id.yz * 9973.), 51u);
  var rock = mix(s.colors[1].rgb, s.colors[2].rgb, smoothstep(.45, .95, tone.x));
  rock = mix(rock, s.colors[3].rgb, .85 * smoothstep(.7, .8, tone.y));
  rock = mix(mix(s.colors[1].rgb, s.colors[2].rgb, .3), rock, saturate(1.7 * vary)) * (1. + 1.1 * vary * (tone.z - .5));
  let across = dot(local, vec2f(cos(TAU * more.y), sin(TAU * more.y)));
  let mottle = fbm(uv + best.id.xy, vec2f(17.), 4, 9u);
  let mineral = .7 * noise(uv, vec2f(290.), 10u) * fade(290.) + .5 * noise(uv, vec2f(130.), 12u) * fade(130.);
  rock *= .84 + .3 * crown + .16 * mottle + (.06 + .34 * more.z * more.z) * mineral;
  let line = abs(fract(across * (.8 + 1.8 * more.z) + .22 * mottle + more.x) - .5);
  rock = mix(rock, s.colors[2].rgb * 1.1, .7 * step(more.x, .8 * s.knobs[1].w) * (1. - smoothstep(.03, .09, line)) * smoothstep(.01, .02, best.radius));

  var color = mix(rock, sand, bare);
  var rough = mix(.66 + .1 * mottle, .94, bare);
  // The water has drained to a line that rises with the wet knob.
  let level = 1.25 * s.knobs[1].z - .12;
  let soak = 1. - smoothstep(level - .06, level + .06, (h - bed) / .7 + .05 * silt);
  color = mix(color, color * (.5 + .5 * color), soak);
  rough = mix(rough, mix(.24, .5, bare), soak);
  return Surface(color, h + .008 * grain * bare, rough, 1.);
}
`),

// Colours: mortar, dark block, light block, warm block.
recipe('cut-stone', 'Cut stone', {metres:2, relief:.05}, ['#6d655a', '#7f7b74', '#b9b2a4', '#a98d6b'], {
    courses:[5, 2, 12], blocks:[3, 1, 8], joint:[.4, 0, 1], bevel:[.5, 0, 1],
    tooling:[.5, 0, 1], chips:[.45, 0, 1], variety:[.5, 0, 1], stain:[.4, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let rows = round(s.knobs[0].x);
  let bend = vec2f(noise(uv, vec2f(11.), 1u), noise(uv, vec2f(11.), 2u));
  let p = uv + .0035 * bend;
  let row = slot(p.y, rows, .3, 3u);
  let block = slot(p.x + row.id.y, s.knobs[0].y, .5, 20u + u32(row.index));
  let id = dice(vec2i(row.index, block.index), 5u);
  let id2 = dice(vec2i(row.index, block.index), 6u);

  // Both edge distances in metres of the tile, so every joint is one width.
  let edge = vec2f(block.edge / round(s.knobs[0].y), row.edge / rows);
  let broken = fbm(uv, vec2f(17.), 3, 7u);
  let bite = s.knobs[1].y * max(0., broken - .08) * .05 * smoothstep(.12, .0, max(edge.x, edge.y) * .8);
  let e = corner(edge - .003 - .011 * s.knobs[0].z, .018) - bite + .0012 * bend.x;
  let rise = shoulder(e, .008 + .03 * s.knobs[0].w);

  // Each face was dressed with a chisel, in short strokes at its own angle.
  let local = turned(uv - vec2f(id.x, id2.x), TAU * (.09 + .07 * id.z) * select(-1., 1., id2.y > .5));
  let stroke = noise(local, vec2f(150., 21.), 8u) * fade(150.);
  let worn = smoothstep(-.3, .4, noise(uv, vec2f(5.), 9u));
  let swell = fbm(uv + id.xy, vec2f(6.), 4, 10u);
  let grain = fbm(uv, vec2f(120.), 2, 11u);
  let hole = spots(uv, vec2f(34.), .3, .06, .3, 12u);
  let pit = smoothstep(0., .8, hole.x);

  let mortar = .22 + .07 * fbm(uv, vec2f(46.), 3, 13u) + .04 * swell;
  var h = .3 + rise * (.4 + .12 * (id.x - .5)) + rise * (.12 * swell + .05 * dot(vec2f(block.at, row.at) - .5, id2.xy - .5));
  h += rise * s.knobs[1].x * (.05 * stroke * worn) + .012 * grain - .06 * pit * rise;
  let inside = smoothstep(-.001, .003, e);
  h = mix(mortar, max(h, mortar), inside);

  let tone = saturate(.32 + 1.1 * s.knobs[1].z * (id.y - .5) + .4 * swell + .16 * stroke * s.knobs[1].x + .18 * rise);
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, tone);
  color = mix(color, s.colors[3].rgb, s.knobs[1].z * 1.3 * smoothstep(.55, .95, id2.z) * .7);
  color = temper(color, .9 * s.knobs[1].z * (id.z - .5)) * (.88 + .22 * id2.x);
  color *= 1. + .18 * grain;
  // The arris catches the light. Dirt keeps to the pits and the lowest corners.
  color = mix(color, s.colors[2].rgb * 1.05, .4 * bell(e - .012, .009) * smoothstep(-.1, .2, broken));
  color = mix(color, s.colors[0].rgb * .55, .7 * pit + .3 * (1. - rise));
  let joint = s.colors[0].rgb * (1. + .5 * fbm(uv, vec2f(70.), 3, 14u)) * .92;
  color = mix(joint, color, inside);
  let run = smoothstep(-.02, .42, fbm(uv + .01 * bend, vec2f(13., 2.), 4, 15u));
  color *= 1. - .42 * s.knobs[1].w * run;
  return Surface(color, h, .86 + .06 * grain - .08 * rise * tone, 1. - .2 * (1. - inside));
}
`),

// Colours: gap, dark grain, pale grain, iron and rust.
recipe('planks', 'Wooden planks', {metres:1.6, relief:.03}, ['#21160f', '#6f4a30', '#b68a5c', '#4a3a33'], {
    boards:[6, 2, 14], grain:[.6, 0, 1], knots:[.4, 0, 1], gap:[.4, 0, 1],
    cup:[.5, 0, 1], nails:[.6, 0, 1], variety:[.5, 0, 1], weather:[.3, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let boards = round(s.knobs[0].x);
  let wobble = .0016 * noise(uv, vec2f(5., 7.), 1u);
  let board = slot(uv.x + wobble, boards, .22, 2u);
  // Every board is two lengths, butted where the nails go.
  let run = slot(uv.y + board.id.x + .0012 * noise(uv, vec2f(40., 9.), 3u), 1., 0., 4u + u32(board.index));
  let v = fract(uv.y + board.id.x);
  let end = min(v, 1. - v);
  let id = dice(vec2i(board.index, 1), 5u);
  let x = (board.at - .5) / boards;

  // Growth rings cut lengthwise: contours of a long slow field, pushed aside
  // by knots.
  let shift = vec2f(id.x, id.y);
  let q = vec2f(uv.x, uv.y) + shift;
  var field = 1.7 * noise(q, vec2f(boards * 1.4, 2.), 6u) + .45 * noise(q, vec2f(boards * 3., 5.), 7u) + 13. * x * (id.z - .3);
  let hole = spots(vec2f(uv.x + shift.x, uv.y + shift.y), vec2f(boards * .8, 4.), .42 * s.knobs[0].z, .06, .16, 8u);
  let away = max(0., 1. - hole.x);
  let close = exp(-.22 * away * away);
  field += 2.6 * close * step(-8., hole.x);
  let ring = fract(field * 3.4);
  let late = smoothstep(.0, .72, ring) * (1. - smoothstep(.84, 1., ring));
  let pore = noise(q, vec2f(boards * 34., 11.), 9u) * fade(boards * 34.);
  let fibre = noise(q, vec2f(boards * 13., 4.), 10u);
  let knot = smoothstep(-.1, .25, hole.x);

  let gap = .0015 + .006 * s.knobs[0].w;
  let e = corner(vec2f(board.edge / boards, end) - vec2f(gap, gap * .6), .006);
  let rise = shoulder(e, .009);
  let across = 2. * board.at - 1.;
  let cup = s.knobs[1].x * across * (.24 * (id.x - .3) * across + .16 * (id.y - .5));
  let old = s.knobs[1].w;
  var h = .1 + rise * (.62 + .16 * (id.z - .5) + cup);
  h += rise * s.knobs[0].y * (.05 * (late - .5) * (.5 + old) + .03 * pore * (.5 + old) + .02 * fibre);
  h += rise * (.07 * bell(hole.x + .1, .4) - .06 * smoothstep(.55, .9, hole.x));
  // Weather opens splits that run in from the ends.
  let split = old * smoothstep(.5, .72, noise(q, vec2f(boards * 5., 2.), 11u)) * rise;
  h -= .16 * split;

  let tone = saturate(.62 - .5 * s.knobs[0].y * late + .2 * fibre + .5 * s.knobs[1].z * (id.y - .5));
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, tone);
  color = temper(color, 1.4 * s.knobs[1].z * (id.z - .5)) * (1. + .5 * s.knobs[1].z * (id.x - .5));
  color *= 1. + s.knobs[0].y * .2 * pore;
  color = mix(color, s.colors[1].rgb * vec3f(.62, .5, .42), .85 * knot);
  let grey = dot(color, vec3f(.3, .5, .2));
  color = mix(color, vec3f(1.02, 1., .95) * grey * 1.1, .8 * old * smoothstep(-.4, .3, fibre + .5 * noise(uv, vec2f(3.), 12u) + .3));
  color = mix(color, s.colors[0].rgb, saturate(.75 * split + .85 * (1. - smoothstep(.0, .75, rise))));

  // Two nails hold each end. Iron bleeds down the grain below them.
  if (s.knobs[1].y > 0.) {
    let n = vec2f(abs(x) - .24 / boards, end - .028);
    let r = length(n) / (.0038 + .0035 * s.knobs[1].y);
    let below = v - select(.028, .972, v > .5);
    let stain = bell(n.x, .005) * exp(min(0., below) / .03) * step(below, .004) * smoothstep(1.4, 0., abs(below) / .1);
    color = mix(color, s.colors[3].rgb * vec3f(1.1, .72, .5), .55 * stain * s.knobs[1].y);
    color = mix(color, s.colors[0].rgb, .5 * bell(r - 1.15, .25));
    let head = 1. - smoothstep(.86, 1.04, r);
    h = mix(h - .05 * bell(r - 1.2, .4), .74 + .07 * sqrt(saturate(1. - r * r * .8)), head);
    color = mix(color, s.colors[3].rgb * (1.2 + .4 * noise(uv, vec2f(180.), 13u)), head);
    if (head > .5) { return Surface(color, h, .48, 1.); }
  }
  return Surface(color, h, .7 + .16 * old - .1 * late * (1. - old) + .06 * pore, 1. - .45 * (1. - smoothstep(0., .5, rise)));
}
`),

// Colours: gap, weathered dark, weathered light, moss.
recipe('shingles', 'Wooden shingles', {metres:1.6, relief:.07}, ['#241b16', '#6a5646', '#ab957b', '#6a7a3b'], {
    rows:[7, 3, 14], across:[8, 3, 18], uneven:[.5, 0, 1], thick:[.6, 0, 1],
    grain:[.5, 0, 1], curl:[.5, 0, 1], variety:[.6, 0, 1], moss:[.25, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let rows = round(s.knobs[0].x);
  let across = round(s.knobs[0].y);
  let v = uv.y * rows;
  let home = i32(floor(v));
  let n = i32(rows);
  let ripple = noise(uv, vec2f(60., 20.), 1u);
  var h = .05;
  var color = s.colors[0].rgb;
  var rough = .95;
  // Upper rows lie over lower ones. Look from the top down for the first
  // shingle that reaches this far.
  for (var k = 1; k >= -1; k--) {
    let row = home + k;
    let wrap_ = ((row % n) + n) % n;
    let lift = dice(vec2i(wrap_, 8), 2u);
    let tile = slot(uv.x + lift.x, across, .55, 10u + u32(wrap_));
    let id = tile.id;
    let id2 = dice(vec2i(tile.index, wrap_), 3u);
    let side = tile.edge - .028;
    let foot = f32(row) + s.knobs[0].z * (.34 * (id2.x - .5) + .1 * (id.x - .5) * (tile.at - .5)) + .02 * ripple;
    let up = v - foot;
    // Slightly rounded lower corners, worn differently on each.
    let e = corner(vec2f(side, up), .05 + .1 * id2.y);
    if (e <= 0. || up > 1.9) { continue; }
    let bevel = shoulder(e, .07);
    let thick = .3 + .5 * s.knobs[0].w;
    let slope = saturate(up / 1.6);
    let bow = 2. * tile.at - 1.;
    let cup = s.knobs[1].y * (.22 * (id2.z - .3) * bow * bow * (1. - slope) + .16 * (id.y - .4) * exp(-up / .25));
    let q = vec2f(uv.x + .003 * noise(uv, vec2f(9., 6.), 4u) + id.z, uv.y + id2.x);
    let grain = noise(q, vec2f(across * 9., 5.), 5u);
    let fine = noise(q, vec2f(across * 30., 16.), 6u) * fade(across * 30.);
    let split = smoothstep(.45, .7, noise(q, vec2f(across * 5., 4.), 7u)) * smoothstep(.75, .1, up);
    h = .1 + thick * (1. - .82 * slope) * (.84 + .16 * bevel) - .1 * (1. - bevel) + .07 * (id2.y - .5) + cup;
    h += s.knobs[1].x * (.022 * grain + .014 * fine) - .09 * split;
    let old = saturate(.5 + 1.1 * s.knobs[1].z * (id.y - .5) + .3 * grain * s.knobs[1].x + .22 * exp(-up / .3));
    color = mix(s.colors[1].rgb, s.colors[2].rgb, old);
    color = temper(color, 1.5 * s.knobs[1].z * (id2.z - .5)) * (1. + .5 * s.knobs[1].z * (id2.y - .5));
    color *= 1. + s.knobs[1].x * (.2 * fine + .12 * grain);
    // Shade gathers under the row above, light wears the exposed foot.
    color *= mix(1., .62, smoothstep(.55, 1.1, up));
    color = mix(color, s.colors[2].rgb * 1.08, .4 * bell(up - .05, .06) * bevel);
    color = mix(color, s.colors[0].rgb, saturate(.7 * split + .7 * (1. - smoothstep(0., .6, bevel))));
    let tuft = cushions(uv, vec2f(73.), .95, .08, 8u);
    let damp = s.knobs[1].w * 1.5 * smoothstep(.0, .5, fbm(uv, vec2f(4.), 3, 9u) + .35 * exp(-up / .2) + .3 * (tuft.x - .5));
    color = mix(color, s.colors[3].rgb * (.45 + .8 * tuft.x), saturate(damp));
    h += .05 * saturate(damp) * tuft.x;
    rough = .86 + .08 * saturate(damp) - .06 * old;
    break;
  }
  return Surface(color, h, rough, 1.);
}
`),

// Colours: deep shade, straw, sunlit straw, weathered straw.
recipe('thatch', 'Thatch', {metres:1.6, relief:.1}, ['#33231a', '#94703f', '#d0b078', '#8b7f6b'], {
    courses:[3, 1, 8], bundles:[8, 4, 18], ragged:[.5, 0, 1], straw:[.6, 0, 1],
    stray:[.35, 0, 1], weather:[.35, 0, 1], variety:[.5, 0, 1], ties:[0, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let rows = round(s.knobs[0].x);
  let bundles = round(s.knobs[0].y);
  let straw = s.knobs[0].w;
  let n = i32(rows);
  let v = uv.y * rows;
  let home = i32(floor(v));
  let sway = .02 * noise(uv, vec2f(4., 3.), 1u) + .003 * noise(uv, vec2f(23., 9.), 2u);
  let old = noise(uv, vec2f(4., 3.), 3u);
  var h = .02;
  var color = s.colors[0].rgb * .6;
  // Courses overlap downwards. Five depths of straw stand in each, every stalk
  // cut at its own length, so an edge thins out instead of stopping.
  for (var k = 14; k >= 0; k--) {
    let row = home + k / 5 - 1;
    let depth = f32(k % 5);
    let wrap_ = ((row % n) + n) % n;
    let salt = 10u + 6u * u32(wrap_) + 100u * u32(k % 5);
    let x = uv.x + sway + dice(vec2i(wrap_, 5), 4u).x + (depth - 2.) * .01 * (f32(row) - v);
    let bx = x * bundles;
    let many = i32(bundles);
    let bundle = dice(vec2i(((i32(floor(bx)) % many) + many) % many, 1), 5u + u32(wrap_));
    let across = 2. * fract(bx) - 1.;
    // Stalks spread a little as they leave the bundle.
    let sx = (x - .012 * across * (f32(row) + .6 - v)) * bundles * (15. + 3. * depth);
    let all = i32(bundles * (15. + 3. * depth));
    let id = dice(vec2i(((i32(floor(sx)) % all) + all) % all, 2), salt);
    let wisp = dice(vec2i(((i32(floor(sx / 5.)) % all) + all) % all, 3), salt);
    if (id.z < .06 + .04 * depth) { continue; }
    let foot = f32(row) + .1 * depth - .2 + .16 * (bundle.x - .5) + .12 * across * across
      + s.knobs[0].z * (.34 * (id.x - .5) + .3 * (wisp.x - .5));
    let up = v - foot;
    if (up <= 0. || up > 1.75) { continue; }
    let t = 2. * fract(sx) - 1.;
    let stalk = sqrt(max(0., 1. - t * t));
    let full = sqrt(max(0., 1. - .75 * across * across));
    let top = .62 - .045 * (4. - depth) - .36 * saturate(up / 1.5) + .12 * full + straw * (.085 * stalk + .085 * id.y) + .04 * wisp.y;
    if (top <= h) { continue; }
    h = top;
    let tone = saturate(.12 + .45 * id.y + .3 * exp(-up / .4) + .3 * (wisp.z - .5) + .16 * stalk);
    color = mix(s.colors[1].rgb, s.colors[2].rgb, tone);
    color = temper(color, s.knobs[1].z * (1.5 * (id.x - .5) + 1.2 * (bundle.z - .5)));
    color *= .85 + .5 * straw * (id.y - .5) + .2 * wisp.y;
    let grey = s.knobs[1].y * 1.4 * smoothstep(-.35, .4, old + .8 * (wisp.z - .5) + .3 * exp(-up / .3));
    color = mix(color, s.colors[3].rgb * (.66 + .6 * id.y), saturate(grey));
    // The cut ends are pale. Shade gathers under the course above.
    color *= 1. + .3 * smoothstep(.05, .02, up);
    color *= mix(1., .3, smoothstep(.3, 1.2, up)) * (1. - .5 * straw * (1. - stalk)) * (.7 + .3 * full);
  }
  // A few stalks have slipped out of line.
  for (var k = 0; k < 18; k++) {
    let q = uv * vec2f(9., 7.) + 3.7 * f32(k / 9);
    let cell = vec2i(floor(q)) + vec2i(k % 3, (k / 3) % 3) - 1;
    let a = dice(wrapped(cell, vec2i(9, 7)), 60u + u32(k / 9));
    let b = dice(wrapped(cell, vec2i(9, 7)), 62u + u32(k / 9));
    if (b.x > s.knobs[1].x) { continue; }
    let d = turned((q - vec2f(cell) - .5 - .5 * (a.xy - .5)) * vec2f(7. / 9., 1.), .8 * (a.z - .5));
    let t = (d.x + .05 * sin(3. * d.y + TAU * b.z)) / .013;
    if (abs(t) >= 1. || abs(d.y) > .3 + .3 * b.y) { continue; }
    h = max(h + .02, .5) + .03 * sqrt(1. - t * t);
    color = mix(s.colors[1].rgb, s.colors[2].rgb, .3 + .5 * b.z) * (.6 + .3 * sqrt(1. - t * t));
  }
  // Split rods can hold each course down.
  if (s.knobs[1].w > 0.) {
    let y = fract(v + .03 * noise(uv, vec2f(4., rows), 7u) - .62);
    let t = (y - .5) / (.02 + .025 * s.knobs[1].w);
    if (abs(t) < 1.) {
      let bark = noise(uv, vec2f(30., 160.), 8u);
      h = .8 + .1 * sqrt(1. - t * t) + .01 * bark;
      color = mix(s.colors[1].rgb * vec3f(.62, .55, .5), s.colors[3].rgb, .4 + .3 * bark) * (.6 + .5 * sqrt(1. - t * t));
    } else {
      color *= 1. - .5 * bell(abs(t) - 1., .9);
    }
  }
  return Surface(color, h, .84, 1.);
}
`),

// Colours: crack and grime, wall, pale skim, stain.
recipe('plaster', 'Trowelled plaster', {metres:2, relief:.024}, ['#6e5f4d', '#c4af8c', '#e8dabf', '#ab875c'], {
    strokes:[4, 2, 12], sweep:[.7, 0, 1], cracks:[.3, 0, 1], chips:[.2, 0, 1],
    grit:[.4, 0, 1], swell:[.5, 0, 1], stain:[.4, 0, 1], mottle:[.6, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  let slow = fbm(uv, vec2f(2.), 3, 1u);
  let bend = vec2f(noise(uv, vec2f(5.), 2u), noise(uv, vec2f(5.), 3u));
  var h = .42 + .26 * s.knobs[1].y * slow;
  var ridge = 0.;
  var tone = 0.;
  // Sweeps of the trowel: each lays a thin fan of plaster over the last and
  // leaves a soft bead where the blade lifted.
  for (var k = 0; k < 27; k++) {
    let layer = k / 9;
    let n = count + f32(layer);
    let p = (uv + .018 * bend + dice(vec2i(layer, 5), 4u).xy) * n;
    let home = vec2i(floor(p)) + vec2i(k % 3, (k / 3) % 3) - 1;
    let cell = wrapped(home, vec2i(i32(n)));
    let a = dice(cell, 10u + 3u * u32(layer));
    let b = dice(cell, 11u + 3u * u32(layer));
    let d = turned(p - vec2f(home) - .5 - .7 * (a.xy - .5), TAU * a.z);
    // An arc about a point off to one side, as an elbow swings.
    let arm = d - vec2f(0., -1.1);
    let r = length(arm) - 1.1;
    let along = atan2(arm.x, arm.y) * 1.1;
    let wide = .26 + .2 * b.x;
    let long = .5 + .3 * b.y;
    let inside = min(wide - abs(r), (long - abs(along)) * .8);
    if (inside <= 0.) { continue; }
    let cover = smoothstep(0., .1, inside);
    let line = noise(vec2f(r * .4 + a.x, along * .05 + a.y), vec2f(46., 5.), 6u);
    let lift = .1 * (b.z - .4) + .05 * r / wide + .03 * line;
    let bead = bell(inside - .035, .03) * smoothstep(-.2, .5, r / wide + .4 * (b.x - .5));
    h = mix(h, .42 + .26 * s.knobs[1].y * slow + s.knobs[0].y * (lift + .07 * bead), cover);
    tone = mix(tone, .7 * (b.z - .5) + .3 * line, cover);
    ridge = mix(ridge, bead, cover);
  }
  let grit = fbm(uv, vec2f(150.), 2, 20u);
  let pin = spots(uv, vec2f(70.), .16 * s.knobs[1].x, .1, .4, 21u);
  h += s.knobs[1].x * .02 * grit - .06 * smoothstep(0., .8, pin.x);

  // Hairlines follow old joints and vanish into the skim.
  let web = cells(uv + .035 * bend + .006 * vec2f(grit, slow), vec2f(3.), .95, .015, 22u);
  let kept = smoothstep(.0, .3, noise(uv, vec2f(3.), 23u) + .1);
  let crack = s.knobs[0].z * kept * (1. - smoothstep(.002, .012 + 2. * pixel, web.edge));
  h -= .16 * crack;
  let broken = fbm(uv, vec2f(17.), 4, 24u);
  // Pieces have dropped off beside the cracks, never far from one.
  let loose = noise(uv, vec2f(7.), 26u) + .9 * broken - 7. * web.edge - 1.05 + .9 * s.knobs[0].w;
  let gone = smoothstep(.0, .035, loose) * step(.001, s.knobs[0].w);
  h -= gone * (.2 - .08 * broken);

  let cloud = fbm(uv + .05 * bend, vec2f(3.), 5, 27u);
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, saturate(.5 + s.knobs[1].w * (.9 * tone + .8 * cloud) + .3 * ridge));
  color = temper(color, .4 * slow * s.knobs[1].w) * (1. + .05 * grit);
  let wash = s.knobs[1].z * smoothstep(.02, .5, fbm(uv + .02 * bend, vec2f(5., 3.), 5, 28u) + .16);
  color = mix(color, s.colors[3].rgb, .55 * wash);
  color = mix(color, s.colors[3].rgb * (.85 + .5 * broken + .1 * grit), .75 * gone);
  color = mix(color, s.colors[0].rgb, saturate(.8 * crack * (1. - gone) + .4 * smoothstep(0., .8, pin.x)));
  return Surface(color, h, .82 - .1 * ridge + .06 * grit + .08 * gone, 1.);
}
`),

// Colours: gap between loops, yarn, lit yarn, second yarn.
recipe('knit', 'Knitted wool', {metres:.24, relief:.007}, ['#3a1e22', '#a8434a', '#d9807a', '#e7d6bf'], {
    stitches:[16, 6, 40], rows:[20, 6, 50], thick:[.6, 0, 1], twist:[.6, 0, 1],
    fuzz:[.5, 0, 1], uneven:[.4, 0, 1], stripes:[0, 0, 8], fleck:[0, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let n = vec2f(round(s.knobs[0].x), round(s.knobs[0].y));
  let slack = s.knobs[1].y * vec2f(noise(uv, vec2f(5., 7.), 1u), noise(uv, vec2f(5., 7.), 2u));
  let p = uv * n + .22 * slack;
  let home = vec2i(floor(p));
  let aspect = n.x / n.y;
  var h = 0.;
  var color = s.colors[0].rgb;
  // Every loop shows as two plump legs meeting at the foot. A leg tucks under
  // the loop above it at the top.
  for (var k = 0; k < 18; k++) {
    let o = home + vec2i((k / 2) % 3, k / 6) - 1;
    let cell = wrapped(o, vec2i(n));
    let a = dice(cell, 3u);
    let side = f32(k % 2) * 2. - 1.;
    var d = p - vec2f(o) - vec2f(.5, .5);
    d.x -= side * (.235 + .02 * (a.x - .5));
    d.y *= aspect;
    let q = turned(d, side * -.42);
    let long = .72 * max(aspect, .7) + .08;
    let t = q.y / long;
    if (abs(t) >= 1.) { continue; }
    let girth = (.2 + .1 * s.knobs[0].z) * pow(1. - t * t, .38) * (1. - .16 * t) * (1. + .16 * s.knobs[1].y * (a.y - .5));
    let across = q.x / girth;
    if (abs(across) >= 1.) { continue; }
    let body = sqrt(1. - across * across);
    let top = .2 + .55 * body * girth / .3 + .16 * (.35 - t) * .8 + .04 * (a.z - .5);
    if (top <= h) { continue; }
    // Three plies twist round each other, each of many fibres.
    let wind = asin(across) / TAU * 2.;
    let ply = 1.4 * t * side + wind * side;
    let strand = abs(sin(.5 * TAU * (1.5 * ply)));
    let fibre = noise(vec2f(ply * .25 + a.x, t * .1 + a.y), vec2f(60., 7.), 4u);
    h = top + s.knobs[0].w * .09 * (strand - .5) * body + .025 * fibre;
    let band = select(0., step(.5, fract(uv.y * round(s.knobs[1].z) + .0001)), s.knobs[1].z >= .5);
    var yarn = mix(mix(s.colors[1].rgb, s.colors[2].rgb, .25 + .35 * body), s.colors[3].rgb * (.8 + .2 * body), band);
    yarn = mix(yarn, s.colors[3].rgb, .8 * step(a.x * .5 + .5 * fract(ply * 1.5 + a.y), .5 * s.knobs[1].w));
    yarn *= (.68 + .32 * strand) * (.9 + .2 * a.z) * (1. + .22 * fibre);
    color = mix(s.colors[0].rgb, yarn, smoothstep(0., .55, body));
  }
  // Loose fibres soften everything a little.
  let hair = noise(uv + .01 * slack, vec2f(210., 150.), 5u) * fade(210.);
  let wisp = 1. - smoothstep(.0, .09, abs(noise(uv + .02 * slack, vec2f(60., 46.), 6u)));
  let soft = s.knobs[1].x;
  h += soft * (.03 * hair + .035 * wisp);
  color = mix(color, s.colors[2].rgb, soft * (.16 * wisp + .08 * saturate(hair)));
  return Surface(color, h, .95, 1.);
}
`),

// Colours: shaded green, blade, light between the veins, vein.
recipe('leaf-blade', 'Leaf blade', {metres:.16, relief:.009, tiles:false}, ['#1c451b', '#3a7828', '#78ad3e', '#c6d68a'], {
    veins:[9, 3, 20], rise:[.34, 0, .8], blister:[.6, 0, 1], net:[.5, 0, 1],
    mottle:[.4, 0, 1], edge:[.35, 0, 1], spots:[.06, 0, 1], gloss:[.5, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  let blister = s.knobs[0].z;
  let wave = .012 * sin(TAU * (uv.y * 1.3 + .1)) + .006 * noise(uv, vec2f(1., 5.), 1u);
  let x = 2. * (uv.x - .5 - wave * uv.y * (1. - uv.y) * 4.);
  let side = step(0., x);
  let out = abs(x);

  // Side veins leave the midrib in turn and arch towards the tip.
  let climb = s.knobs[0].y * (.8 * out + .55 * out * out) * (.75 + .5 * uv.y);
  let bend = .014 * noise(vec2f(x * .5 + .5, uv.y), vec2f(4., 7.), 2u) * out;
  let phase = (uv.y - climb + bend) * count + .5 * side + 20.;
  let t = fract(phase);
  let vein = min(t, 1. - t);
  let id = dice(vec2i(i32(floor(phase + .5)), i32(side)), 3u);
  let pillow = dice(vec2i(i32(floor(phase)), i32(side)), 13u);
  let rib = .032 + .042 * (1. - uv.y);
  let mid = 1. - smoothstep(rib * .55, rib * 1.3, out);
  let taper = (.08 - .045 * out) * (.85 + .3 * id.x);
  let line = (1. - smoothstep(taper * .35, taper * 1.3, vein)) * (1. - .8 * smoothstep(.55, 1., out));

  // The net between them is drawn along and across the side veins.
  let slope = 2.2 * s.knobs[0].y;
  let q = vec2f(.5 * out + slope * uv.y * .9 + side * .37, phase / count);
  let mesh = cells(q, vec2f(count * 3.), .85, .05, 4u);
  let fine = cells(q, vec2f(count * 9.), .85, .05, 5u);
  let net = 1. - smoothstep(.0, .1, mesh.edge);
  let thin = (1. - smoothstep(.0, .12, fine.edge)) * fade(count * 9.);

  // Soft pillows, tied down by every vein.
  let puff = pow(saturate(2. * vein), .6) * smoothstep(0., .2, out) * (1. - .4 * smoothstep(.7, 1., out));
  let quilt = puff * (.87 + .13 * smoothstep(0., .42, mesh.edge));
  var h = .3 + .44 * blister * quilt * (.8 + .4 * pillow.x) + .06 * noise(uv, vec2f(3., 4.), 6u);
  h -= s.knobs[0].w * (.02 * net + .012 * thin);
  h = mix(h, .3 + .1 * (1. - smoothstep(0., taper, vein)), .7 * line);
  // The midrib is a round cord lying in a shallow valley.
  h -= .16 * bell(out, rib * 3.2);
  let cord = out / (rib * 1.35);
  h = mix(h, .3 + .42 * sqrt(saturate(1. - cord * cord)), mid);

  let cloud = fbm(uv, vec2f(3., 4.), 4, 7u);
  let glow = saturate(.14 + .6 * quilt + .16 * (pillow.y - .5) + .5 * s.knobs[1].x * cloud);
  var color = mix(s.colors[0].rgb, s.colors[1].rgb, smoothstep(0., .45, glow));
  color = mix(color, s.colors[2].rgb, .78 * smoothstep(.36, 1., glow));
  color = temper(color, 1.2 * s.knobs[1].x * (noise(uv, vec2f(4., 3.), 12u) + .5 * (pillow.z - .5)));
  let warm = s.knobs[1].y * smoothstep(.62, 1.02, out + .12 * noise(uv, vec2f(5., 9.), 8u));
  color = mix(color, mix(s.colors[2].rgb, s.colors[3].rgb, .35), .7 * warm);
  color = mix(color, s.colors[3].rgb, s.knobs[0].w * (.2 * net + .12 * thin) * smoothstep(0., .2, vein));
  color = mix(color, s.colors[3].rgb, .74 * line);
  color = mix(color, s.colors[3].rgb * 1.04, .9 * mid);
  let spot = spots(uv + .006 * cloud, vec2f(11.), s.knobs[1].z, .05, .22, 9u);
  let ring = smoothstep(-.35, .05, spot.x) * (1. - smoothstep(.1, .5, spot.x));
  color = mix(color, s.colors[3].rgb * vec3f(.95, .72, .4), .5 * ring);
  color = mix(color, s.colors[0].rgb * vec3f(3., 1.1, .5), .75 * smoothstep(.1, .45, spot.x));
  let rough = .64 - .32 * s.knobs[1].w + .12 * (1. - quilt) + .05 * net + .1 * mid;
  return Surface(color, h, rough, 1.);
}
`),

// Colours: mouth, tissue, pale rim, tentacle tips.
recipe('coral', 'Coral polyps', {metres:.5, relief:.028}, ['#a3485a', '#e08372', '#f6bfa0', '#fff0d6'], {
    cups:[7, 3, 16], rim:[.5, 0, 1], tentacles:[.6, 0, 1], arms:[11, 7, 18],
    depth:[.5, 0, 1], grain:[.5, 0, 1], variety:[.5, 0, 1], swell:[.5, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  let bend = vec2f(noise(uv, vec2f(6.), 1u), noise(uv, vec2f(6.), 2u));
  let cup = cells(uv + .01 * bend, vec2f(count), .68, .1, 3u);
  // 0 in the mouth of a polyp, 1 on the border with its neighbour
  let r = cup.dist / max(cup.dist + cup.edge, .001);
  let a = atan2(cup.at.y, cup.at.x) / TAU;
  let size = saturate((cup.dist + cup.edge) * 1.7);
  let swell = fbm(uv, vec2f(3.), 2, 4u);
  let bead = cushions(uv, vec2f(count * 11.), .95, .12, 5u);
  let outer = smoothstep(.62, .92, r);

  // The skeleton is a low cup with a round rim and soft ribs down its sides.
  let ribs = 2. * round(s.knobs[0].w);
  let spoke = .5 + .5 * cos(TAU * (ribs * a + cup.id.x));
  let rim = bell(r - .66, .2);
  let bowl = smoothstep(.66, .15, r);
  var h = .26 + .16 * s.knobs[1].w * swell + .26 * s.knobs[0].y * rim - .2 * s.knobs[1].x * bowl;
  h += .05 * spoke * bell(r - .74, .16) + .06 * s.knobs[1].y * bead.x * outer - .1 * smoothstep(.85, 1., r);

  let vary = s.knobs[1].z;
  var color = mix(s.colors[1].rgb, s.colors[2].rgb, saturate(.5 * rim + .24 * spoke * rim + .5 * (bead.x - .45) * s.knobs[1].y * outer));
  color = mix(color, s.colors[0].rgb, saturate(.62 * bowl + .55 * smoothstep(.86, 1., r)));
  color = temper(color, vary * (1.3 * (cup.id.y - .5) + .8 * swell)) * (1. + .3 * vary * (cup.id.z - .5));
  var rough = .6 + .1 * bead.x * outer;

  // Two rings of soft arms open like a flower. A shy polyp keeps them short.
  let bold = s.knobs[0].z * (.62 + .6 * cup.id.z);
  for (var k = 1; k >= 0; k--) {
    let arms = round(s.knobs[0].w) + 2. * f32(k);
    let turn = a * arms + cup.id.x * 7. + .5 * f32(k);
    let index = i32(floor(turn));
    let all = i32(arms);
    let b = dice(vec2i(((index % all) + all) % all, i32(cup.id.y * 4096.)), 30u + u32(k));
    let tip = min(.92, (.36 + .5 * bold * (.8 + .35 * b.x)) * select(.62, 1., k == 1));
    let from_ = .16 + .08 * f32(k);
    let side = (fract(turn) - .5 + .3 * (b.y - .5) * r) / arms * TAU * r;
    let girth = (.062 + .012 * f32(k)) * (1.15 - .3 * r / tip);
    let near_ = clamp(r, from_, max(tip - girth, from_));
    let d = length(vec2f(side, r - near_)) / girth;
    let along = saturate((r - from_) / max(tip - from_, .01));
    if (d >= 1. || bold <= 0.) { continue; }
    let round_ = sqrt(1. - d * d);
    let top = .34 + .1 * f32(1 - k) + (.2 + .1 * size) * sin(.25 * TAU * (.35 + along)) + .15 * round_ * size;
    if (top <= h) { continue; }
    h = top;
    color = mix(s.colors[2].rgb, s.colors[3].rgb, smoothstep(.25, .9, along)) * (.74 + .3 * round_);
    color = mix(color, s.colors[1].rgb, .6 * smoothstep(.4, .0, along));
    color = temper(color, vary * .8 * (cup.id.y - .5));
    rough = .46;
  }
  return Surface(color, h, rough, 1.);
}
`),

// Colours: trough, sand, pale sand, shell.
recipe('seabed', 'Sea bed', {metres:1.4, relief:.045}, ['#86775c', '#bfae88', '#e2d6b6', '#efdccb'], {
    ripples:[7, 2, 20], waver:[.5, 0, 1], shells:[.4, 0, 1], size:[.5, 0, 1],
    grit:[.5, 0, 1], pebbles:[.35, 0, 1], mounds:[.4, 0, 1], tint:[.5, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  let slow = noise(uv, vec2f(2.), 1u);
  let drift = vec2f(noise(uv, vec2f(3.), 2u), noise(uv, vec2f(3.), 3u));
  let sway = noise(uv, vec2f(7., 5.), 4u);
  // Water moves both ways here, so ripples are round, even and short lived.
  let flow = bands(uv, count, 3., 5u);
  let phase = flow.x + s.knobs[0].y * (1.1 * slow + .5 * drift.x + .28 * sway);
  let crest = mix(.4, .5 + .5 * cos(TAU * phase), flow.y);
  let force = smoothstep(-.6, .35, noise(uv, vec2f(5., 4.), 6u) + .2 * slow);
  let wave = crest * (.6 + .4 * crest) * force;
  let mound = cushions(uv + .04 * drift, vec2f(4.), .95, .22, 7u);
  let dust = fbm(uv, vec2f(110.), 3, 8u);
  let speck = noise(uv, vec2f(250.), 9u) * fade(250.);
  var h = .12 + .34 * wave + .24 * s.knobs[1].z * mound.x + .012 * dust + .008 * speck;
  let light = saturate(.1 + .7 * wave + .3 * s.knobs[1].z * (mound.x - .3) + .12 * slow);
  var color = mix(s.colors[0].rgb, s.colors[1].rgb, smoothstep(-.1, .42, light));
  color = mix(color, s.colors[2].rgb, .9 * smoothstep(.35, .95, light));
  color = temper(color, .5 * slow + .3 * drift.x) * (1. + .1 * dust + .14 * speck);
  var rough = .9;

  // Crushed shell lies thick in the troughs.
  let crumb = spots(uv, vec2f(150.), .8, .2, .55, 10u);
  let bits = smoothstep(0., .3, crumb.x) * step(crumb.y, s.knobs[1].x * (.12 + .75 * smoothstep(.5, .05, wave))) * fade(150.);
  color = mix(color, mix(s.colors[3].rgb, s.colors[0].rgb * .6, step(.72, crumb.z)), .8 * bits);
  h += .02 * bits;

  // Pebbles first, then fans of shell with ribs and growth rings.
  let stone = spots(uv + .003 * vec2f(dust, sway), vec2f(17.), .45 * s.knobs[1].y, .06, .28, 11u);
  if (stone.x > 0.) {
    let dome = pow(stone.x * (2. - stone.x), .55);
    let top = .2 + .2 * dome + .15 * wave;
    if (top > h) {
      h = top;
      color = mix(s.colors[0].rgb * .7, s.colors[3].rgb * .8, stone.z * stone.z) * (.7 + .35 * dome) * (1. + .2 * dust);
      color = temper(color, 1.6 * (stone.w - .5));
      rough = .6;
    }
  }
  for (var k = 0; k < 18; k++) {
    let layer = k / 9;
    let n = select(11., 5., layer == 1);
    let q = (uv + .37 * f32(layer)) * n;
    let home = vec2i(floor(q)) + vec2i(k % 3, (k / 3) % 3) - 1;
    let cell = wrapped(home, vec2i(i32(n)));
    let a = dice(cell, 20u + 3u * u32(layer));
    let b = dice(cell, 21u + 3u * u32(layer));
    let c = dice(cell, 22u + 3u * u32(layer));
    if (b.x > s.knobs[0].z * .75) { continue; }
    let size = (.12 + .2 * s.knobs[0].w) * (.65 + .6 * b.y) * select(1., .8, layer == 1);
    let d = turned(q - vec2f(home) - .5 - .6 * (a.xy - .5), TAU * a.z) / size + vec2f(0., .55);
    let r = length(d);
    let angle = atan2(d.x, d.y);
    // The hinge is at the origin. Ribs scallop the outer lip.
    let ribs = 11. + floor(6. * c.x);
    let rib = .5 + .5 * cos(ribs * angle);
    let lip = (1.28 - .3 * pow(abs(angle) / 1.25, 2.5)) * (1. + .035 * rib);
    let inside = min(lip - r, (1.28 - abs(angle)) * r);
    // Broken ones have lost a piece.
    let snap_ = select(9., dot(d, turned(vec2f(1., 0.), TAU * c.y)) + .25 + .5 * c.z, b.z < .4);
    let e = min(inside, snap_);
    if (e <= 0.) { continue; }
    let u = r / lip;
    let growth = .5 + .5 * cos(TAU * 5.5 * pow(u, 1.4));
    let dome = sin(.5 * TAU * saturate(.12 + .8 * u)) * (1. - .296 * angle * angle);
    let top = .24 + .15 * wave + .5 * size * dome * shoulder(e, .12) + .05 * rib * smoothstep(.1, .5, u) * shoulder(e, .2);
    if (top <= h - .02) { continue; }
    h = max(h, top + .012 * growth);
    let blush = s.colors[3].rgb * mix(vec3f(.86, .45, .33), vec3f(.62, .5, .5), step(.75, c.x));
    var shell = mix(s.colors[3].rgb, s.colors[2].rgb, .5 * growth);
    shell = mix(shell, blush, saturate(s.knobs[1].w * 1.6 * step(.4, c.x) * (.35 + .55 * growth) * smoothstep(.05, .8, u)));
    color = shell * (.7 + .32 * rib * smoothstep(.1, .5, u)) * (.8 + .25 * dome);
    color *= .7 + .3 * smoothstep(0., .1, e);
    rough = .42;
  }
  return Surface(color, h, rough - .1 * bits, 1.);
}
`),

// Colours: undercoat, coat, lit tips, marking.
recipe('fleece', 'Short soft coat', {metres:.5, relief:.016}, ['#80603f', '#b9956a', '#ead6b4', '#8a5f3d'], {
    locks:[12, 6, 24], length:[.5, 0, 1], sweep:[.5, 0, 1], strands:[.6, 0, 1],
    clump:[.5, 0, 1], soft:[.5, 0, 1], variety:[.5, 0, 1], marking:[0, 0, 1],
}, /* wgsl */ `
fn surface(uv: vec2f, s: Spec) -> Surface {
  let count = round(s.knobs[0].x);
  // The coat lies downwards and swirls slowly.
  let swirl = vec2f(noise(uv, vec2f(2.), 1u), noise(uv, vec2f(3.), 2u));
  let ripple = vec2f(noise(uv, vec2f(9.), 3u), noise(uv, vec2f(9.), 4u));
  let p = uv + s.knobs[0].z * (vec2f(.12, .04) * swirl + .012 * ripple);
  let field = fbm(uv, vec2f(3.), 3, 5u);

  // Broad pointed locks lie over each other and melt together. They give the
  // coat its soft folds and draw the hairs towards their tips.
  let blur = .05 + .08 * s.knobs[1].y;
  var total = exp(.1 / blur);
  var fold = vec4f(.1, .2, 0., .5) * total;
  for (var k = 0; k < 40; k++) {
    let layer = k / 20;
    let grid = vec2f(count + 3. * f32(layer), round(count * .7) + 2. * f32(layer));
    let q = p * grid + vec2f(.5, .37) * f32(layer);
    let home = vec2i(floor(q)) + vec2i(k % 4 - 1, (k / 4) % 5 - 1) - vec2i(i32(fract(q.x) < .5), 0);
    let cell = wrapped(home, vec2i(grid));
    let a = dice(cell, 10u + 4u * u32(layer));
    let b = dice(cell, 11u + 4u * u32(layer));
    // d.y runs down the lock from root to tip
    var d = q - vec2f(home) - vec2f(.5 + .8 * (a.x - .5), .6 + .8 * (a.y - .5));
    d = turned(vec2f(d.x, -d.y), .6 * (b.x - .5));
    let t = d.y / (1.3 + 1. * s.knobs[0].y + .4 * (b.y - .5));
    if (t <= 0. || t >= 1.) { continue; }
    let girth = .75 * smoothstep(-.2, .3, t) * pow(1. - t, .7) + .02;
    let x = (d.x - .5 * (b.z - .5) * t * t) / girth;
    if (abs(x) >= 1.) { continue; }
    let body = (1. - x * x) * (1. - x * x);
    let top = .1 + .1 * f32(layer) + .5 * t * (1.3 - .55 * t) * (.3 + .7 * body) + .08 * a.z;
    let w = exp(top / blur) * body * smoothstep(0., .15, t);
    total += w;
    fold += w * vec4f(top, .15 + .6 * t + .25 * body, -x * t * girth / grid.x, a.z);
  }
  fold /= total;

  // Hairs: lanes of fine tapered strokes, each starting at its own place.
  let q = p + vec2f(s.knobs[1].x * .7 * fold.z, 0.);
  var lift = 0.;
  var gleam = 0.;
  for (var k = 0; k < 6; k++) {
    let lanes = round(count * (6.5 + 1.7 * f32(k)));
    let many = i32(lanes);
    let wave = .16 * noise(q, vec2f(count * 1.5, count), 20u + u32(k)) / count;
    let x = (q.x + wave) * lanes;
    let lane = ((i32(floor(x)) % many) + many) % many;
    let id = dice(vec2i(lane, 3), 30u + u32(k));
    let run = round(count * (1.15 - .5 * s.knobs[0].y));
    let y = -q.y * run + id.x;
    let piece = ((i32(floor(y)) % i32(run)) + i32(run)) % i32(run);
    let a = dice(vec2i(lane, piece), 40u + u32(k));
    let t = fract(y);
    let girth = pow(1. - t, .5) * smoothstep(-.05, .1, t) * (.6 + .4 * a.x);
    let across = abs(2. * fract(x) - 1.) / max(girth, .02);
    let hair = saturate(1. - across * across);
    let top = hair * (.35 + .65 * t) * (.5 + .5 * a.y);
    if (top > lift) {
      lift = top;
      gleam = .25 + .6 * t + .5 * (a.z - .5);
    }
  }
  let strands = s.knobs[0].w;
  let h = .06 + .62 * fold.x + strands * .17 * lift;
  let light = saturate(.02 + .62 * fold.y + strands * (.5 * lift * gleam + .16 * (lift - .5)) + .3 * s.knobs[1].z * field + .12);
  var color = mix(s.colors[0].rgb, s.colors[1].rgb, smoothstep(.05, .5, light));
  color = mix(color, s.colors[2].rgb, smoothstep(.38, .95, light));
  color = temper(color, s.knobs[1].z * (.6 * (fold.w - .5) + .7 * swirl.x));
  let edge = fbm(uv, vec2f(2.), 3, 8u) + .1 * (lift - .5) + .55 * (s.knobs[1].w - .6);
  color = mix(color, s.colors[3].rgb * (.5 + .8 * light), smoothstep(-.05, .1, edge) * step(.001, s.knobs[1].w));
  return Surface(color, h, .88 - .06 * lift, 1.);
}
`),

])
