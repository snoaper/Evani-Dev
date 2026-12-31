// Evani.Dev • tileable surface maps for hosts that own their WebGPU device.
// A recipe paints colour, height and roughness. The bake derives normals and
// occlusion from the height at a real scale and fills every mip level.
import {surfaceBook, surfaceHelpers} from './surface-recipes.mjs'

const albedoFormat = 'rgba8unorm-srgb', reliefFormat = 'rgba8unorm'
const stride = 256

const cover = /* wgsl */ `
@vertex fn cover(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(select(-1., 3., i == 1u), select(-1., 3., i == 2u), 0., 1.);
}
`

// Two samples across and two down for every texel of the finished map.
const painter = cover + /* wgsl */ `
struct Painted {
  @location(0) paint: vec4f,
  @location(1) height: vec4f,
  @location(2) open: vec4f,
}
@group(0) @binding(0) var<uniform> layerSpec: Spec;
@fragment fn paintSurface(@builtin(position) at: vec4f) -> Painted {
  seed = layerSpec.seed;
  pixel = layerSpec.pixel;
  let s = surface(at.xy * layerSpec.pixel, layerSpec);
  return Painted(vec4f(saturate(s.color), saturate(s.rough)),
      vec4f(saturate(s.height)), vec4f(saturate(s.open)));
}
`

// Averaging unit normals shortens them. Return that spread to the highlight
// as extra variance so a distant surface keeps its sheen and never sparkles.
const spread = /* wgsl */ `
fn broaden(variance: f32, mean: vec3f) -> f32 {
  let l2 = clamp(dot(mean, mean), .0001, 1.);
  let lost = (1. - l2) / (sqrt(l2) * (3. - l2));
  return pow(clamp(variance + 2. * lost, 0., 1.), .25);
}
struct Texel {
  @location(0) albedo: vec4f,
  @location(1) relief: vec4f,
}
`

// The height at half the sample rate, with mips, answers the wide lookups.
const reduce = cover + /* wgsl */ `
@group(0) @binding(0) var source: texture_2d<f32>;
@fragment fn halve(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let p = vec2i(at.xy) * 2;
  return .25 * (textureLoad(source, p, 0) + textureLoad(source, p + vec2i(1, 0), 0)
    + textureLoad(source, p + vec2i(0, 1), 0) + textureLoad(source, p + vec2i(1, 1), 0));
}
`

const settle = surfaceHelpers + cover + spread + /* wgsl */ `
@group(0) @binding(0) var<uniform> layerSpec: Spec;
@group(0) @binding(1) var paint: texture_2d<f32>;
@group(0) @binding(2) var height: texture_2d<f32>;
@group(0) @binding(3) var open: texture_2d<f32>;
@group(0) @binding(4) var bulk: texture_2d<f32>;
@group(0) @binding(5) var edge: sampler;

fn heightAt(p: vec2i) -> f32 {
  let n = vec2i(textureDimensions(height));
  let q = select(clamp(p, vec2i(0), n - 1), ((p % n) + n) % n, layerSpec.tiles == 1u);
  return textureLoad(height, q, 0).r;
}

// Cosine weighted sky left between two horizons in one vertical slice.
fn arc(horizon: f32, tilt: f32) -> f32 {
  return .25 * (cos(tilt) - cos(2. * horizon - tilt) + 2. * horizon * sin(tilt));
}

fn occlusion(uv: vec2f, n: vec3f) -> f32 {
  let texel = 2. * layerSpec.pixel;
  let scale = layerSpec.relief / layerSpec.metres;
  let home = textureSampleLevel(bulk, edge, uv, 0.).r;
  // Twelve rings from the next texel out to an eighth of the tile.
  let growth = pow(max(1.2, .125 / (1.5 * texel)), 1. / 11.);
  var sky = 0.;
  for (var i = 0; i < 8; i++) {
    let a = (f32(i) + .25) * TAU / 16.;
    let dir = vec2f(cos(a), sin(a));
    var ahead = 0.;
    var behind = 0.;
    var r = 1.5 * texel;
    for (var k = 0; k < 12; k++) {
      // about as wide as the gap to the next ring
      let lod = max(0., log2(r / texel) - 2.5);
      let rise = vec2f(textureSampleLevel(bulk, edge, uv + dir * r, lod).r,
                       textureSampleLevel(bulk, edge, uv - dir * r, lod).r) - home;
      ahead = max(ahead, rise.x * scale / r);
      behind = max(behind, rise.y * scale / r);
      r *= growth;
    }
    let side = vec2f(dot(n.xy, dir), n.z);
    let tilt = atan2(side.x, side.y);
    let front = min(.25 * TAU - atan(ahead), tilt + .25 * TAU);
    let back = max(atan(behind) - .25 * TAU, tilt - .25 * TAU);
    sky += length(side) * (arc(front, tilt) + arc(back, tilt));
  }
  return saturate(sky / 8.);
}

@fragment fn settleSurface(@builtin(position) at: vec4f) -> Texel {
  let p = vec2i(at.xy) * 2;
  var h: array<f32, 16>;
  for (var k = 0; k < 16; k++) { h[k] = heightAt(p + vec2i(k % 4, k / 4) - 1); }
  let steep = layerSpec.relief / (2. * layerSpec.metres * layerSpec.pixel);
  var color = vec3f(0.);
  var variance = 0.;
  var gap = 0.;
  var bulge = 0.;
  var n = vec3f(0.);
  for (var j = 1; j < 3; j++) {
    for (var i = 1; i < 3; i++) {
      let k = j * 4 + i;
      let q = p + vec2i(i, j) - 1;
      // A cliff in the height field stops short of a grazing normal.
      var slope = vec2f(h[k - 1] - h[k + 1], h[k - 4] - h[k + 4]) * steep;
      slope *= inverseSqrt(1. + dot(slope, slope) / 16.);
      n += .25 * normalize(vec3f(slope, 1.));
      let c = textureLoad(paint, q, 0);
      color += .25 * c.rgb;
      variance += .25 * c.a * c.a * c.a * c.a;
      gap += .25 * textureLoad(open, q, 0).r;
      bulge += .25 * h[k];
    }
  }
  let facing = normalize(n);
  let sky = gap * occlusion(at.xy * 2. * layerSpec.pixel, facing);
  // Half a step of stable noise keeps broad curves free of banding.
  let dither = (dice(vec2i(at.xy), 9001u).xy - .5) / 255.;
  return Texel(vec4f(color, bulge),
      vec4f(facing.xy * .5 + .5 + dither, broaden(variance, n), sky));
}
`

const shrink = cover + spread + /* wgsl */ `
@group(0) @binding(0) var albedo: texture_2d<f32>;
@group(0) @binding(1) var relief: texture_2d<f32>;
@fragment fn shrinkSurface(@builtin(position) at: vec4f) -> Texel {
  let p = vec2i(at.xy) * 2;
  var color = vec4f(0.);
  var n = vec3f(0.);
  var variance = 0.;
  var sky = 0.;
  for (var k = 0; k < 4; k++) {
    let q = p + vec2i(k & 1, k >> 1);
    color += .25 * textureLoad(albedo, q, 0);
    let r = textureLoad(relief, q, 0);
    let xy = r.xy * 2. - 1.;
    n += .25 * vec3f(xy, sqrt(max(0., 1. - dot(xy, xy))));
    variance += .25 * r.z * r.z * r.z * r.z;
    sky += .25 * r.w;
  }
  return Texel(color, vec4f(normalize(n).xy * .5 + .5, broaden(variance, n), sky));
}
`

// The catalogue, in reading order. wgsl is the source of the recipe and a
// good start for a layer of your own.
export const surfaceRecipes = surfaceBook

const plain = {
    id:null, title:'Custom surface', tiles:true, metres:1, relief:.02, knobs:[],
    colors:[[.05,.05,.05], [.2,.2,.2], [.45,.45,.45], [.7,.7,.7]],
}
const finite = n => typeof n === 'number' && Number.isFinite(n)

function levers(names, given) {
    const values = Array.from({length:8}, (_, i) => names[i]?.value ?? 0)
    if (given == null) return values
    const entries = Array.isArray(given) || ArrayBuffer.isView(given)
        ? Array.from(given, (value, i) => [i, value])
        : Object.entries(given).map(([name, value]) => {
            const i = names.findIndex(knob => knob.name === name)
            if (i < 0) throw new RangeError('Unknown surface knob: ' + name)
            return [i, value]
        })
    if (entries.length > 8) throw new RangeError('A surface has at most 8 knobs')
    for (const [i, value] of entries) {
        if (value == null) continue
        if (!finite(value)) throw new RangeError('Invalid surface knob: ' + (names[i]?.name ?? i))
        const {min = -Infinity, max = Infinity} = names[i] ?? {}
        values[i] = Math.min(max, Math.max(min, value))
    }
    return values
}

// Complete a layer: take a recipe id or a layer, fill in what it leaves out
// and limit every knob to its range. Knobs may be a list or named values.
// Colours are linear. An empty place keeps the colour of the recipe. With
// both recipe and wgsl, your source runs with the knobs of that recipe.
export function surfaceLayer(layer, changes) {
    const given = {...(typeof layer === 'string' ? {recipe:layer} : layer), ...changes}
    const book = surfaceBook.find(r => r.id === given.recipe) ?? (given.wgsl === undefined ? null : plain)
    if (!book) throw new RangeError('Unknown surface recipe: ' + given.recipe)
    const {wgsl = book.wgsl, title = book.title, seed = 1, metres = book.metres,
        relief = book.relief, tiles = book.tiles} = given
    if (typeof wgsl !== 'string' || !/\bfn\s+surface\s*\(/.test(wgsl))
        throw new TypeError('A custom surface needs fn surface(uv: vec2f, s: Spec) -> Surface')
    if (!Number.isSafeInteger(seed) || seed < 0 || seed > 0xffffffff)
        throw new RangeError('Expected a whole seed from 0 to 4294967295')
    if (!finite(metres) || !finite(relief) || !(metres > 0) || relief < 0)
        throw new RangeError('Expected a positive tile size and relief in metres')
    const paint = given.colors ?? []
    if (paint.length > 4) throw new RangeError('A surface has 4 colours')
    const colors = book.colors.map((usual, i) => {
        const color = paint[i] == null ? [...usual] : Array.from(paint[i])
        if (color.length !== 3 || !color.every(c => finite(c) && c >= 0 && c <= 1))
            throw new RangeError('Expected linear red, green and blue from 0 to 1')
        return color
    })
    return {recipe:book.id, title, wgsl, seed, colors, knobs:levers(book.knobs, given.knobs),
        metres, relief, tiles:!!tiles}
}

function describe(layer, pixel, buffer, offset) {
    const numbers = new Float32Array(buffer, offset, 32), whole = new Uint32Array(buffer, offset, 32)
    layer.colors.forEach((color, i) => numbers.set(color, i * 4))
    numbers.set(layer.knobs, 16)
    whole[24] = layer.seed
    numbers.set([layer.metres, layer.relief, pixel], 25)
    whole[28] = Number(layer.tiles)
}

function inspect(texture, format, size, count) {
    const need = GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING
    if (texture.format !== format) throw new TypeError('Expected a surface texture in ' + format)
    if (texture.width !== size || texture.height !== size || texture.depthOrArrayLayers < count ||
            (texture.dimension ?? '2d') !== '2d' || (texture.sampleCount ?? 1) !== 1)
        throw new RangeError('The surface texture must be ' + size + ' texels square with ' + count + ' layers')
    if ((texture.usage & need) !== need)
        throw new TypeError('A surface texture needs RENDER_ATTACHMENT and TEXTURE_BINDING usage')
}

// Programs belong to a device. A second bake on it compiles only new recipes.
const workshops = new WeakMap()
const preamble = surfaceHelpers.split('\n').length - 1
function workshop(device) {
    let shop = workshops.get(device)
    if (shop) return shop
    const recipes = new Map()
    async function build(label, code, entryPoint, formats, before = 0) {
        // The scope keeps a faulty recipe from also reaching the host as a stray error.
        device.pushErrorScope('validation')
        const module = device.createShaderModule({label, code})
        const [{messages}] = await Promise.all([module.getCompilationInfo(), device.popErrorScope()])
        const errors = messages.filter(m => m.type === 'error')
        if (errors.length)
            throw Error(label + '\n' + errors.map(m => m.lineNum - before + ':' + m.linePos + ' ' + m.message).join('\n'))
        return device.createRenderPipelineAsync({
            label, layout:'auto', vertex:{module, entryPoint:'cover'},
            fragment:{module, entryPoint, targets:formats.map(format => ({format}))},
        })
    }
    // A failed build must not poison a later attempt.
    function once(map, key, make) {
        if (!map.has(key)) {
            const made = make()
            map.set(key, made)
            made.catch(() => map.delete(key))
        }
        return map.get(key)
    }
    const bench = new Map()
    shop = {
        // Faults are reported by the lines of the recipe itself.
        recipe:({wgsl, title}) => once(recipes, wgsl, () => build('Evani surface: ' + title,
            surfaceHelpers + wgsl + painter, 'paintSurface', [albedoFormat, 'r32float', 'r8unorm'], preamble)),
        tools:() => once(bench, 'tools', () => Promise.all([
            build('Evani surface bulk', reduce, 'halve', ['r16float']),
            build('Evani surface relief', settle, 'settleSurface', [albedoFormat, reliefFormat]),
            build('Evani surface mips', shrink, 'shrinkSurface', [albedoFormat, reliefFormat]),
        ])),
    }
    workshops.set(device, shop)
    return shop
}

// Bake one array layer per entry. Pass albedo or relief to fill textures the
// host owns. The promise settles once every layer has been submitted.
export async function surfaceMaps(device, {size = 1024, layers, albedo, relief} = {}) {
    const largest = Math.min(4096, (device.limits?.maxTextureDimension2D ?? 8192) / 2)
    if (!Number.isSafeInteger(size) || size < 16 || size > largest || (size & (size - 1)))
        throw new RangeError('Expected a power of two from 16 to ' + largest + ' for the surface size')
    if (!Array.isArray(layers) || !layers.length || layers.length > (device.limits?.maxTextureArrayLayers ?? 256))
        throw new RangeError('Expected a list of surface layers')
    const list = layers.map(layer => surfaceLayer(layer))
    if (albedo) inspect(albedo, albedoFormat, size, list.length)
    if (relief) inspect(relief, reliefFormat, size, list.length)
    const full = Math.log2(size) + 1
    const levels = albedo?.mipLevelCount ?? relief?.mipLevelCount ?? full
    if ((relief?.mipLevelCount ?? levels) !== levels)
        throw new RangeError('Both surface textures need the same mip levels')
    const shop = workshop(device)
    const [[halve, finish, shorten], ...paints] = await Promise.all([shop.tools(), ...list.map(shop.recipe)])

    const own = [], scratch = []
    const flags = GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING
    function texture(keep, label, format, width, depth = 1, mipLevelCount = 1, usage = flags) {
        const made = device.createTexture({label, format, size:[width, width, depth], mipLevelCount, usage})
        keep.push(made)
        return made
    }
    const clear = view => ({view, loadOp:'clear', storeOp:'store'})
    const slice = (map, layer, level) => map.createView({dimension:'2d', baseArrayLayer:layer, arrayLayerCount:1,
        baseMipLevel:level, mipLevelCount:1})
    const bind = (pipeline, ...resources) => device.createBindGroup({layout:pipeline.getBindGroupLayout(0),
        entries:resources.map((resource, binding) => ({binding, resource}))})
    function draw(encoder, pipeline, group, ...views) {
        const pass = encoder.beginRenderPass({label:pipeline.label, colorAttachments:views.map(clear)})
        pass.setPipeline(pipeline)
        pass.setBindGroup(0, group)
        pass.draw(3)
        pass.end()
    }
    let specs
    try {
        // The scope closes before the first await, so it never spans host work.
        device.pushErrorScope('out-of-memory')
        const copy = flags | GPUTextureUsage.COPY_SRC
        albedo ??= texture(own, 'Evani surface albedo', albedoFormat, size, list.length, levels, copy)
        relief ??= texture(own, 'Evani surface relief', reliefFormat, size, list.length, levels, copy)
        const samples = [albedoFormat, 'r32float', 'r8unorm'].map(format =>
            texture(scratch, 'Evani surface samples', format, size * 2))
        const bulk = texture(scratch, 'Evani surface bulk', 'r16float', size, 1, full)
        if (await device.popErrorScope()) throw Error('Not enough graphics memory for the surface maps')
        const [paint, height, open] = samples.map(t => t.createView())
        const bulkLevels = Array.from({length:full}, (_, level) => slice(bulk, 0, level))
        const bulkGroups = bulkLevels.map((_, level) => bind(halve, level ? bulkLevels[level - 1] : height))
        const bulkView = bulk.createView()
        const [wrap, clamp] = ['repeat', 'clamp-to-edge'].map(addressMode => device.createSampler({
            addressModeU:addressMode, addressModeV:addressMode,
            magFilter:'linear', minFilter:'linear', mipmapFilter:'linear'}))
        const data = new ArrayBuffer(stride * list.length)
        list.forEach((layer, i) => describe(layer, .5 / size, data, i * stride))
        specs = device.createBuffer({label:'Evani surface layers', size:data.byteLength,
            usage:GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST})
        device.queue.writeBuffer(specs, 0, data)
        for (const [i, layer] of list.entries()) {
            // One submission per layer leaves room for the host's own frames.
            if (i) await device.queue.onSubmittedWorkDone()
            const encoder = device.createCommandEncoder({label:layer.title})
            const spec = {buffer:specs, offset:i * stride, size:128}
            draw(encoder, paints[i], bind(paints[i], spec), paint, height, open)
            bulkLevels.forEach((view, level) => draw(encoder, halve, bulkGroups[level], view))
            const views = Array.from({length:levels}, (_, level) => [slice(albedo, i, level), slice(relief, i, level)])
            draw(encoder, finish, bind(finish, spec, paint, height, open, bulkView, layer.tiles ? wrap : clamp), ...views[0])
            for (let level = 1; level < levels; level++)
                draw(encoder, shorten, bind(shorten, ...views[level - 1]), ...views[level])
            device.queue.submit([encoder.finish()])
        }
    } catch (error) {
        own.forEach(t => t.destroy())
        throw error
    } finally {
        scratch.forEach(t => t.destroy())
        specs?.destroy()
    }
    return {albedo, relief, size, layers:list, dispose() { own.splice(0).forEach(t => t.destroy()) }}
}
