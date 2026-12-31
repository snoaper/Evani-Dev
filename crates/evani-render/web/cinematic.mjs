// Evani.Dev • external-surface HDR resolve. One instance per view. All passes
// stay on the caller's device and command encoder. The look still owns the
// final scene-linear to display-linear transform through slot_tonemap.
const triangle = /* wgsl */ `
struct Lens {
  // near, far, tan(fovY / 2), aspect
  projection: vec4f,
  // exposure, bloom threshold, bloom intensity, contact strength
  light: vec4f,
  // local contrast, grain, optical falloff, scatter strength
  optics: vec4f,
  // UV of a distant light source, projected depth validity, frame seed
  source: vec4f,
}
struct Screen {
  @builtin(position) position: vec4f,
  @location(0) uv: vec2f,
}
@vertex fn evaniScreen(@builtin(vertex_index) id: u32) -> Screen {
  let p = vec2f(select(-1., 3., id == 1u), select(-1., 3., id == 2u));
  return Screen(vec4f(p, 0., 1.), p * vec2f(.5, -.5) + .5);
}
const lum = vec3f(.2126, .7152, .0722);
`

// A second uniform holds the parts of the picture an art director moves from
// one scene to the next. Changing them never rebuilds a pipeline.
const toneBlock = /* wgsl */ `
struct Tone {
  // radiance of the distant light path, reach in picture heights
  beam: vec4f,
  // falloff, start and end of the source as a fraction of far, contact radius
  field: vec4f,
  // free parameters for the host's slot functions
  look: array<vec4f, 4>,
  // surface grain that contact shading looks past, in metres
  extra: vec4f,
}
`

// Project view-space radii into the true lens. Select the closer derivative
// on each axis so a silhouette never borrows a normal from the background.
// The field stores occlusion, log view depth and distant-light visibility.
function obscurance(samples) {
    const tex = samples === 1 ? 'texture_depth_2d' : 'texture_depth_multisampled_2d'
    const read = samples === 1 ? 'textureLoad(depth, p, 0)' : `
      min(min(textureLoad(depth, p, 0), textureLoad(depth, p, 1)),
          min(textureLoad(depth, p, 2), textureLoad(depth, p, 3)))`
    return triangle + toneBlock + /* wgsl */ `
@group(0) @binding(0) var depth: ${tex};
@group(0) @binding(1) var<uniform> lens: Lens;
@group(0) @binding(2) var<uniform> tone: Tone;

fn viewPoint(pixel: vec2i, size: vec2i) -> vec3f {
  let p = clamp(pixel, vec2i(0), size - 1);
  let z = ${read};
  let near = lens.projection.x;
  let far = lens.projection.y;
  let dist = near * far / (near + (1. - z) * (far - near));
  let ndc = (vec2f(p) + .5) / vec2f(size) * 2. - 1.;
  return vec3f(ndc * lens.projection.z * vec2f(lens.projection.w, -1.), -1.) * dist;
}
fn shorter(a: vec3f, b: vec3f) -> vec3f {
  return select(b, a, dot(a, a) < dot(b, b));
}
@fragment fn field(in: Screen) -> @location(0) vec4f {
  let size = vec2i(textureDimensions(depth));
  let p = vec2i(in.position.xy);
  let c = viewPoint(p, size);
  let dist = -c.z;
  let logZ = log2(1. + dist);
  let vis = smoothstep(tone.field.y, tone.field.z, dist / lens.projection.y);
  let fade = 1. - smoothstep(42., 120., dist);
  if (fade == 0. || lens.light.w == 0. || min(size.x, size.y) < 3) {
    return vec4f(0., logZ, vis, 1.);
  }
  let metres = 2. * dist * lens.projection.z / f32(size.y);
  var dx = shorter(viewPoint(p + vec2i(1,0), size) - c, c - viewPoint(p - vec2i(1,0), size));
  var dy = shorter(viewPoint(p + vec2i(0,1), size) - c, c - viewPoint(p - vec2i(0,1), size));
  // Fur and grass are rough in depth. Measure their slope across the grain,
  // or every strand would shade the gap beside it.
  let grain = tone.extra.x;
  let span = i32(clamp(round(grain / metres), 1., 8.));
  if (span > 1) {
    dx = shorter(viewPoint(p + vec2i(span,0), size) - c, c - viewPoint(p - vec2i(span,0), size));
    dy = shorter(viewPoint(p + vec2i(0,span), size) - c, c - viewPoint(p - vec2i(0,span), size));
  }
  let crossN = cross(dy, dx);
  let n = crossN * inverseSqrt(max(1e-20, dot(crossN, crossN)));
  let radius = clamp(.36 + .025 * dist, .36, 1.45) * tone.field.w;
  let reach = clamp(radius / metres, 2., 90.);
  // Static, interleaved gradient noise. Rotating this in time without
  // history rejection would make silhouettes sparkle when the view stops.
  let phase = 6.2831853 * fract(52.982 * fract(dot(vec2f(p), vec2f(.06711056,.00583715))));
  var occ = 0.;
  for (var i = 0u; i < 20u; i++) {
    let t = (f32(i) + .5) / 20.;
    let a = 2.3999632 * f32(i) + phase;
    let delta = vec2i(round(vec2f(cos(a), sin(a)) * (1.25 + reach * t * t)));
    let diff = viewPoint(p + delta, size) - c;
    let d2 = max(1e-8, dot(diff, diff));
    let cosine = (dot(n, diff) - max(max(.0025, .28 * metres), grain)) * inverseSqrt(d2);
    let falloff = max(0., 1. - d2 / (radius * radius));
    occ += max(0., cosine - .065) * falloff * falloff;
  }
  return vec4f(min(.74, occ * .136) * fade, logZ, vis, 1.);
}
`
}

// A normalized 13-tap low pass avoids the beating of a single bilinear
// fetch when bright subpixel lights move between pyramid cells.
const pyramid = triangle + /* wgsl */ `
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var linearClamp: sampler;
@group(0) @binding(2) var<uniform> lens: Lens;
@group(0) @binding(3) var parent: texture_2d<f32>;
fn tap(uv: vec2f, step: vec2f, x: f32, y: f32) -> vec3f {
  return textureSampleLevel(image, linearClamp, uv + step * vec2f(x,y), 0.).rgb;
}
fn lowPass(uv: vec2f) -> vec3f {
  let d = 1. / vec2f(textureDimensions(image));
  let inner = tap(uv,d,-1.,-1.) + tap(uv,d,1.,-1.) + tap(uv,d,-1.,1.) + tap(uv,d,1.,1.);
  let edges = tap(uv,d,-2.,0.) + tap(uv,d,2.,0.) + tap(uv,d,0.,-2.) + tap(uv,d,0.,2.);
  let corners = tap(uv,d,-2.,-2.) + tap(uv,d,2.,-2.) + tap(uv,d,-2.,2.) + tap(uv,d,2.,2.);
  return (inner + tap(uv,d,0.,0.)) * .125 + edges * .0625 + corners * .03125;
}
@fragment fn prefilter(in: Screen) -> @location(0) vec4f {
  let c = max(lowPass(in.uv), vec3f(0.)) * lens.light.x;
  let peak = max(c.r, max(c.g, c.b));
  let threshold = lens.light.y;
  let knee = max(.0001, threshold * .62);
  let soft = clamp(peak - threshold + knee, 0., 2. * knee);
  let bright = max(soft * soft / (4. * knee), peak - threshold);
  // Cap isolated hot pixels without clipping the hue of a saturated sign.
  return vec4f(c * (bright / max(.0001,peak)) / (1. + .026 * bright), 1.);
}
@fragment fn shrink(in: Screen) -> @location(0) vec4f {
  return vec4f(lowPass(in.uv), 1.);
}
@fragment fn expand(in: Screen) -> @location(0) vec4f {
  let d = .95 / vec2f(textureDimensions(image));
  let uv = in.uv;
  let edges = tap(uv,d,-1.,0.) + tap(uv,d,1.,0.) + tap(uv,d,0.,-1.) + tap(uv,d,0.,1.);
  let outer = tap(uv,d,-1.,-1.) + tap(uv,d,1.,-1.) + tap(uv,d,-1.,1.) + tap(uv,d,1.,1.);
  let soft = (4. * tap(uv,d,0.,0.) + 2. * edges + outer) * .0625;
  let local = textureSampleLevel(parent, linearClamp, uv, 0.).rgb;
  return vec4f(mix(local, soft, .69), 1.);
}
`

const film = triangle + toneBlock + /* wgsl */ `
@group(0) @binding(0) var hdr: texture_2d<f32>;
@group(0) @binding(1) var linearClamp: sampler;
@group(0) @binding(2) var<uniform> lens: Lens;
@group(0) @binding(3) var bloom: texture_2d<f32>;
@group(0) @binding(4) var contact: texture_2d<f32>;
@group(0) @binding(5) var<uniform> tone: Tone;

fn fieldAt(uv: vec2f) -> vec3f {
  return textureSampleLevel(contact, linearClamp, uv, 0.).rgb;
}
fn radiance(uv: vec2f) -> vec3f {
  return max(vec3f(0.), textureSampleLevel(hdr, linearClamp, uv, 0.).rgb);
}
fn rayLight(uv: vec2f, seed: f32) -> vec3f {
  if (lens.source.z == 0. || lens.optics.w == 0.) { return vec3f(0.); }
  let axis = lens.source.xy - uv;
  let radius = length(axis * vec2f(lens.projection.w, 1.));
  let reach = tone.beam.w;
  if (radius > reach) { return vec3f(0.); }
  // Integrate visibility along the projected light path. Opaque walls and
  // silhouettes block the glow even when a lamp in front is very bright.
  var sky = 0.;
  for (var i = 0u; i < 24u; i++) {
    let t = (f32(i) + seed) / 24.;
    sky += fieldAt(uv + axis * t).z * (.5 + t);
  }
  let illumination = sky / 24. * exp(-tone.field.x * radius) * (1. - smoothstep(reach * .6538462, reach, radius));
  return tone.beam.rgb * (illumination * lens.optics.w);
}
@fragment fn resolve(in: Screen) -> @location(0) vec4f {
  let uv = in.uv;
  let d = 1. / vec2f(textureDimensions(hdr));
  let raw = radiance(uv);
  let center = fieldAt(uv);
  var occlusion = center.x * 2.;
  var total = 2.;
  var surround = vec3f(0.);
  for (var i = 0; i < 9; i++) {
    if (i == 4) { continue; }
    let o = vec2f(f32(i % 3 - 1), f32(i / 3 - 1));
    let f = fieldAt(uv + d * o);
    let w = exp2(-100. * abs(f.y - center.y));
    occlusion += f.x * w;
    total += w;
    surround += radiance(uv + d * o);
  }
  // A bounded unsharp mask stays neutral on both sides of an HDR edge.
  let bound = .26 * raw + .004;
  let detail = clamp(raw - surround * .125, -bound, bound);
  let source = max(vec3f(0.), raw + detail * lens.optics.x);
  let emissive = smoothstep(.55, 1.8, dot(source, lum));
  let shade = 1. - occlusion / total * lens.light.w * (1. - emissive);
  let halo = textureSampleLevel(bloom, linearClamp, uv, 0.).rgb;
  let hash = fract(52.982 * fract(dot(in.position.xy + lens.source.w, vec2f(.06711056, .00583715))));
  let ray = (uv - .5) * vec2f(lens.projection.w, 1.);
  let radius2 = dot(ray, ray) / (.25 * (1. + lens.projection.w * lens.projection.w));
  let attenuation = 1. / (1. + lens.optics.z * radius2);
  let light = source * (lens.light.x * shade) + halo * lens.light.z + rayLight(uv, hash);
  let mapped = slot_tonemap(light * attenuation);
  let grain = (hash - .5) * lens.optics.y * sqrt(max(.005, dot(mapped, lum)));
  return vec4f(clamp(mapped + grain, vec3f(0.), vec3f(1.)), 1.);
}
`

// For an object at depth z the signed blur radius is
// R = H f² (1 - F/z) / (2 S N (F-f)), in image pixels. H is the
// frame height, S the sensor height, N the f-number, F the focus
// distance and f the focal length. Negative circles are in front.
export function thinLens(height, {near, far, fovY, focus}) {
    if (focus == null) return null
    const {distance, fStop = 2.8, sensorHeight = .024, maxRadius = 22} = focus
    if (![height,near,far,fovY,distance,fStop,sensorHeight,maxRadius].every(Number.isFinite) ||
        !(height >= 1 && near > 0 && near < far && fovY > 0 && fovY < Math.PI &&
          distance >= near && distance <= far && fStop > 0 && sensorHeight > 0 &&
          maxRadius > 0 && maxRadius <= 32)) throw new RangeError('Invalid focus parameters')
    const f = sensorHeight / (2 * Math.tan(fovY * .5))
    if (f >= distance) throw new RangeError('Focus distance must exceed focal length')
    const radius = height * f * f / (2 * sensorHeight * fStop * (distance - f))
    const data = new Float32Array([distance, radius, maxRadius, f])
    if (!data.every(value => value > 0 && Number.isFinite(value)))
        throw new RangeError('Lens calibration cannot be represented')
    return data
}

// Reuse the resolved depth field. A foreground disc can extend well beyond
// a silhouette, including onto a perfectly focused background. Compute one
// conservative support radius for each 8x8 tile before gathering any colour.
const focusShader = triangle + /* wgsl */ `
@group(0) @binding(0) var fieldMap: texture_2d<f32>;
@group(0) @binding(1) var<uniform> aperture: vec4f;
@group(0) @binding(2) var sharp: texture_2d<f32>;
@group(0) @binding(3) var coverage: texture_2d<f32>;

fn signedRadius(at: vec2i) -> f32 {
  let distance = max(.00001, exp2(textureLoad(fieldMap, at, 0).y) - 1.);
  return clamp(aperture.y * (1. - aperture.x / distance), -aperture.z, aperture.z);
}

@fragment fn apertureTiles(in: Screen) -> @location(0) vec4f {
  let start = vec2i(in.position.xy) * 8;
  let end = min(start + 8, vec2i(textureDimensions(fieldMap)));
  var radius = 0.;
  for (var y = start.y; y < end.y; y++) {
    for (var x = start.x; x < end.x; x++) {
      radius = max(radius, -signedRadius(vec2i(x, y)));
    }
  }
  return vec4f(radius, 0., 0., 1.);
}

fn nearSupport(pixel: vec2i) -> f32 {
  let extent = i32(ceil(aperture.z + 1.));
  let lo = max(pixel - extent, vec2i(0)) / 8;
  let hi = min((pixel + extent) / 8, vec2i(textureDimensions(coverage)) - 1);
  var radius = 0.;
  for (var y = lo.y; y <= hi.y; y++) {
    for (var x = lo.x; x <= hi.x; x++) {
      let tile = vec2i(x, y);
      let r = textureLoad(coverage, tile, 0).x;
      let offset = vec2f(pixel - clamp(pixel, tile * 8, tile * 8 + 7));
      if (dot(offset, offset) <= (r + .85) * (r + .85)) { radius = max(radius, r); }
    }
  }
  return radius;
}

// Equal-area spiral on a circular entrance pupil. Weight each source by
// the reciprocal area of its projected circle. Nearest fetches pair each
// radiance sample with its own depth even along subpixel hair and wires.
struct LightDisc {
  lit: vec4f,
  revealed: vec4f,
}

fn gatherDisc(pixel: vec2i, limit: vec2i, radius: f32, signOfLayer: f32) -> LightDisc {
  let taps = u32(clamp(ceil(22. + 7. * radius), 24., 160.));
  let invCount = 1. / f32(taps);
  let phase = 6.2831853 * fract(52.982 * fract(dot(vec2f(pixel), vec2f(.06711056,.00583715))));
  let turn = mat2x2f(-.73736888, .67549029, -.67549029, -.73736888);
  var direction = vec2f(cos(phase), sin(phase));
  var sum = vec4f(0.);
  var back = vec4f(0.);
  for (var i = 0u; i < taps; i++) {
    let span = sqrt((f32(i) + .5) * invCount) * radius;
    let delta = vec2i(round(direction * span));
    direction = turn * direction;
    let sampleAt = clamp(pixel + delta, vec2i(0), limit);
    let disc = signedRadius(sampleAt) * signOfLayer;
    if (disc <= .43) {
      // See part of the surface behind a soft foreground edge through
      // the uncovered portion of the pupil, even on its inner side.
      if (signOfLayer < 0.) {
        back += vec4f(max(vec3f(0.), textureLoad(sharp, sampleAt, 0).rgb), 1.) * invCount;
      }
      continue;
    }
    let edge = 1. - smoothstep(disc - .75, disc + .75, length(vec2f(delta)));
    let density = radius * radius / max(1., disc * disc);
    let weight = edge * min(density, f32(taps) * .22) * invCount;
    sum += vec4f(max(vec3f(0.), textureLoad(sharp, sampleAt, 0).rgb), 1.) * weight;
  }
  return LightDisc(sum, back);
}

@fragment fn defocus(in: Screen) -> @location(0) vec4f {
  let pixel = vec2i(in.position.xy);
  let limit = vec2i(textureDimensions(sharp)) - 1;
  let center = signedRadius(pixel);
  let nearBlur = nearSupport(pixel);
  let original = textureLoad(sharp, pixel, 0);
  var color = original.rgb;
  if (center > .5) {
    let distant = gatherDisc(pixel, limit, center, 1.).lit;
    if (distant.w > .00001) {
      color = mix(color, distant.rgb / distant.w, smoothstep(.5, 1.42, center));
    }
  }
  if (nearBlur > .5) {
    let layer = gatherDisc(pixel, limit, nearBlur, -1.);
    let front = layer.lit;
    if (front.w > .00001) {
      // An opaque in-focus pixel has no intrinsic blur, yet may sit
      // behind a partial foreground disc. Preserve that partial coverage.
      let local = smoothstep(.5, 1.42, -center);
      let frontColor = front.rgb / front.w;
      let exposed = layer.revealed;
      let full = (front.rgb + exposed.rgb) / (front.w + exposed.w);
      let inside = mix(original.rgb, full, local);
      let outside = mix(color, frontColor, min(1., front.w) * smoothstep(.5, 1.42, nearBlur));
      color = mix(outside, inside, smoothstep(.3, .95, -center));
    }
  }
  return vec4f(min(vec3f(65504.), color), original.a);
}
`

export function cinematicPyramid(width, height, levels = 6) {
    for (const n of [width, height, levels]) {
        if (!Number.isSafeInteger(n) || n < 1) throw new RangeError('Invalid resolve dimensions')
    }
    if (levels > 10) throw new RangeError('Expected 1 to 10 bloom levels')
    const steps = []
    for (let i = 0; i < levels; ++i) {
        width = Math.ceil(width / 2)
        height = Math.ceil(height / 2)
        steps.push([width, height])
        if (width === 1 && height === 1) break
    }
    return steps
}

// fovY is vertical field of view in radians. sunUV uses top-left texture
// coordinates. Pass null for interiors, occluded or behind-camera sources.
export function cinematicUniforms(width, height, {
    near, far, fovY, exposure = 1, threshold = .9, bloom = .22, contact = .86,
    clarity = .16, grain = .006, vignette = .17, scatter = .13, sunUV = null, seed = 0,
}) {
    if (!(near > 0 && far > near && fovY > 0 && fovY < Math.PI && width > 0 && height > 0))
        throw new RangeError('Invalid perspective camera')
    const active = sunUV !== null && sunUV[0] >= 0 && sunUV[0] <= 1 && sunUV[1] >= 0 && sunUV[1] <= 1
    const data = new Float32Array([near, far, Math.tan(fovY / 2), width / height,
        exposure, threshold, bloom, contact, clarity, grain, vignette, scatter,
        active ? sunUV[0] : 0, active ? sunUV[1] : 0, Number(active), seed])
    if (!data.every(Number.isFinite) || data.slice(4, 12).some(x => x < 0) || contact > 1)
        throw new RangeError('Invalid lens parameters')
    return data
}

// The light path and the host's own look parameters. sunColor is linear RGB.
// sunReach is a radius in picture heights. sunDepth gives the view distances,
// as fractions of far, between which a surface turns into the light source.
// A painted backdrop can sit well inside the far plane and still let light by.
// contactRadius scales the contact shading for miniature or giant worlds.
// contactGrain is the depth of fur, grass or gravel, in metres. Contact shading
// looks past anything that fine. 0 measures every pixel.
// look carries up to 16 numbers, read by a slot function as tone.look[0..3].
export function cinematicTone({
    sunColor = [1, .75, .46], sunReach = .78, sunFalloff = 8, sunDepth = [.62, .97],
    contactRadius = 1, contactGrain = 0, look = [],
} = {}) {
    if (sunColor.length !== 3 || sunDepth.length !== 2 || look.length > 16)
        throw new RangeError('Invalid tone parameters')
    const data = new Float32Array(28)
    data.set([...sunColor, sunReach, sunFalloff, ...sunDepth, contactRadius])
    data.set(look, 8)
    data[24] = contactGrain
    if (!data.every(Number.isFinite) || data.slice(0, 8).some(x => x < 0) || contactGrain < 0 ||
        !(sunReach > 0 && sunDepth[1] > sunDepth[0] && contactRadius > 0))
        throw new RangeError('Invalid tone parameters')
    return data
}

// Encode once per submitted frame. Inputs stay owned by the caller, including
// the depth attachment (storeOp 'store', TEXTURE_BINDING, 1x or 4x MSAA).
export async function cinematicResolve(device, { format, slots, levels = 6 }) {
    if (!slots || !format) throw new TypeError('An output format and Evani look slots are required')
    cinematicPyramid(1, 1, levels)
    const hdr = 'rgba16float'
    async function compile(label, code) {
        const module = device.createShaderModule({label, code})
        const {messages} = await module.getCompilationInfo()
        const errors = messages.filter(m => m.type === 'error')
        if (errors.length) {
            throw Error(label + '\n' + errors.map(m => m.lineNum + ':' + m.linePos + ' ' + m.message).join('\n'))
        }
        return module
    }
    const [single, multi, optics, blur, final] = await Promise.all([
        compile('Evani contact', obscurance(1)), compile('Evani contact 4x', obscurance(4)),
        compile('Evani thin lens', focusShader),
        compile('Evani optical bloom', pyramid), compile('Evani lens', slots + '\n' + film),
    ])
    function pipe(module, name, to = hdr) {
        return device.createRenderPipelineAsync({
            label:'Evani ' + name, layout:'auto', vertex:{module, entryPoint:'evaniScreen'},
            fragment:{module, entryPoint:name, targets:[{format:to}]},
        })
    }
    const [field, field4, prefilter, shrink, expand, resolve, tilePipeline, gatherPipeline] = await Promise.all([
        pipe(single, 'field'), pipe(multi, 'field'), pipe(blur, 'prefilter'),
        pipe(blur, 'shrink'), pipe(blur, 'expand'), pipe(final, 'resolve', format),
        pipe(optics, 'apertureTiles'), pipe(optics, 'defocus'),
    ])
    const linear = device.createSampler({minFilter:'linear', magFilter:'linear'})
    const lens = device.createBuffer({
        label:'Evani lens parameters', size:64, usage:GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    })
    const focal = device.createBuffer({
        label:'Evani aperture', size:16, usage:GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    })
    const settings = {buffer:lens}
    const palette = device.createBuffer({
        label:'Evani tone parameters', size:112, usage:GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    })
    const mood = {buffer:palette}
    let written = null
    let inputs, disposed = false
    const textures = [], passes = []
    function allocate(size, label) {
        const texture = device.createTexture({size, label, format:hdr,
            usage:GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING})
        textures.push(texture)
        return texture.createView()
    }
    function add(pipeline, output, ...resources) {
        const entries = []
        resources.forEach((resource, binding) => {
            if (resource) entries.push({binding, resource})
        })
        const group = device.createBindGroup({layout:pipeline.getBindGroupLayout(0), entries})
        passes.push({pipeline, group, output})
    }
    function release() {
        for (const t of textures) t.destroy()
        textures.length = passes.length = 0
        inputs = undefined
    }
    function prepare(color, depth, focus) {
        const {width, height} = color
        if (color.sampleCount !== 1 || width !== depth.width || height !== depth.height ||
                ![1,4].includes(depth.sampleCount)) throw new RangeError('Incompatible HDR and depth textures')
        const sizes = cinematicPyramid(width, height, levels)
        release()
        try {
            let scene = color.createView()
            const occlusion = allocate([width, height], 'Evani contact field')
            add(depth.sampleCount === 1 ? field : field4, occlusion, depth.createView(), settings, mood)
            if (focus) {
                const aperture = {buffer:focal}
                const tiles = allocate([Math.ceil(width / 8), Math.ceil(height / 8)], 'Evani near field')
                const image = allocate([width, height], 'Evani focus')
                add(tilePipeline, tiles, occlusion, aperture)
                add(gatherPipeline, image, occlusion, aperture, scene, tiles)
                scene = image
            }
            const down = []
            let previous = scene
            for (const size of sizes) {
                const level = allocate(size, 'Evani bloom down')
                if (previous === scene) add(prefilter, level, previous, linear, settings)
                else add(shrink, level, previous, linear)
                down.push(level)
                previous = level
            }
            for (let i = down.length - 2; i >= 0; --i) {
                const level = allocate(sizes[i], 'Evani bloom up')
                add(expand, level, previous, linear, null, down[i])
                previous = level
            }
            add(resolve, null, scene, linear, settings, previous, occlusion, mood)
            inputs = {color, depth, focus}
        } catch (error) {
            release()
            throw error
        }
    }
    function encode(encoder, {color, depth, output, ...options}) {
        if (disposed) throw Error('Cinematic resolve already disposed')
        if (!color || !depth || !output) throw Error('Expected color, depth and an output view')
        const data = cinematicUniforms(color.width, color.height, options)
        const toneData = cinematicTone(options)
        const focalData = thinLens(color.height, options)
        const focus = !!focalData
        if (inputs?.color !== color || inputs?.depth !== depth || inputs?.focus !== focus)
            prepare(color, depth, focus)
        device.queue.writeBuffer(lens, 0, data)
        if (!written || toneData.some((x, i) => x !== written[i])) {
            device.queue.writeBuffer(palette, 0, toneData)
            written = toneData
        }
        if (focalData) device.queue.writeBuffer(focal, 0, focalData)
        for (const step of passes) {
            const pass = encoder.beginRenderPass({
                label:step.pipeline.label,
                colorAttachments:[{view:step.output ?? output, loadOp:'clear', storeOp:'store'}],
            })
            pass.setPipeline(step.pipeline)
            pass.setBindGroup(0, step.group)
            pass.draw(3)
            pass.end()
        }
        return passes.length
    }
    function dispose() {
        if (disposed) return
        disposed = true
        release()
        lens.destroy()
        focal.destroy()
        palette.destroy()
    }
    return {encode, release, dispose}
}
