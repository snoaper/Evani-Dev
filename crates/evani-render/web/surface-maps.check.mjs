import {surfaceMaps, surfaceRecipes} from './surface-maps.mjs'

// Optional browser check. A host may supply an existing WebGPU device. Known
// shapes come first and must match the numbers worked out by hand. Then every
// recipe is baked at its usual settings and at both ends of its knobs. Each
// tile must meet itself without a seam and keep to arithmetic every card shares.
export async function checkSurfaceMaps(device) {
    const own = !device
    if (own) {
        const adapter = await navigator.gpu?.requestAdapter()
        if (!adapter) throw Error('WebGPU unavailable')
        device = await adapter.requestDevice()
    }
    async function read(texture, layer = 0, level = 0) {
        const n = texture.width >> level, bytesPerRow = Math.ceil(n / 64) * 256
        const buffer = device.createBuffer({size:bytesPerRow * n, usage:GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ})
        const encoder = device.createCommandEncoder()
        encoder.copyTextureToBuffer({texture, mipLevel:level, origin:[0, 0, layer]}, {buffer, bytesPerRow}, [n, n])
        device.queue.submit([encoder.finish()])
        await buffer.mapAsync(GPUMapMode.READ)
        const bytes = new Uint8Array(buffer.getMappedRange()), pixels = new Uint8Array(n * n * 4)
        for (let y = 0; y < n; y++) pixels.set(bytes.subarray(y * bytesPerRow, y * bytesPerRow + n * 4), y * n * 4)
        buffer.destroy()
        return {n, pixels, at:(x, y) => [...pixels.subarray((y * n + x) * 4, (y * n + x) * 4 + 4)]}
    }
    function expect(what, found, wanted, slack = 1.01) {
        if (!found.every((x, i) => Math.abs(x - wanted[i]) <= slack))
            throw Error(what + ': expected ' + wanted.map(x => +x.toFixed(1)) + ', found ' + found)
    }
    // The step across the seam next to the largest step anywhere inside the tile.
    function seam({n, pixels}) {
        const step = (level, i) => {
            let sum = 0
            for (let k = 0; k < n; k++) {
                const a = level ? i * n + k : k * n + i, b = level ? (i + 1) % n * n + k : k * n + (i + 1) % n
                for (let c = 0; c < 4; c++) sum += Math.abs(pixels[a * 4 + c] - pixels[b * 4 + c])
            }
            return sum
        }
        return [0, 1].map(level => +(step(level, n - 1) /
            Math.max(n, ...Array.from({length:n - 1}, (_, i) => step(level, i)))).toFixed(2))
    }
    const encode = c => 255 * (c <= .0031308 ? c * 12.92 : 1.055 * c ** (1 / 2.4) - .055)
    const surface = body => 'fn surface(uv: vec2f, s: Spec) -> Surface { return Surface(' + body + '); }'
    // A power or root of a negative number is undefined in WGSL. One card hides
    // the slip and the next draws a hole. These stand in for the built-in
    // functions and paint every slip white on black.
    const strict = wgsl => wgsl.replace(/\bfn\s+surface\b/, 'fn painted') + /* wgsl */ `
var<private> slips: f32;
fn slip(yes: bool) { if (yes) { slips = 1.; } }
fn pow(x: f32, y: f32) -> f32 { slip(x < 0.); return exp2(y * log2(abs(x))); }
fn sqrt(x: f32) -> f32 { slip(x < 0.); return x * inverseSqrt(max(abs(x), 1e-30)); }
fn log(x: f32) -> f32 { slip(x <= 0.); return log2(abs(x)) / log2(exp(1.)); }
fn asin(x: f32) -> f32 { slip(abs(x) > 1.); return atan2(x, sqrt(max(0., 1. - x * x))); }
fn surface(uv: vec2f, s: Spec) -> Surface {
  let p = painted(uv, s);
  let sum = p.height + p.rough + p.open + dot(p.color, vec3f(1.));
  slip((bitcast<u32>(sum) & 0x7f800000u) == 0x7f800000u);
  return Surface(vec3f(slips), p.height, p.rough, p.open);
}
`
    const size = 128, open = []
    const bake = async (layers, options) => {
        const maps = await surfaceMaps(device, {size, layers, ...options})
        open.push(maps)
        return maps
    }
    device.pushErrorScope('validation')
    let fault
    try {
        const shape = {metres:1, relief:.1}
        const shapes = await bake([
            {...shape, colors:[[.2, .4, .6]], wgsl:surface('s.colors[0].rgb, .25, .5, .5')},
            {...shape, wgsl:surface('vec3f(.5), .5 + .25 * sin(TAU * uv.x), .5, 1.')},
            {...shape, wgsl:surface('vec3f(.5), .5 + .25 * sin(TAU * uv.y), .5, 1.')},
            {...shape, relief:.01, wgsl:surface('vec3f(step(.5, fract(uv.x * 64.))), .5 + .5 * sin(TAU * 16. * uv.x), .2, 1.')},
            {...shape, wgsl:surface('vec3f(.5), step(.03, abs(uv.x - .5)), .5, 1.')},
            {...shape, wgsl:surface('vec3f(.5), uv.x, .5, 1.')},
        ])
        const [flat, across, upward] = [await read(shapes.relief, 0), await read(shapes.relief, 1), await read(shapes.relief, 2)]
        expect('Flat colour and height', (await read(shapes.albedo, 0)).at(40, 90), [...[.2, .4, .6].map(encode), 63.75])
        expect('Flat relief', flat.at(40, 90), [127.5, 127.5, 127.5, 127.5], 1.6)
        // A normal leans away from rising ground, along u in x and along v in y.
        for (let i = 0; i < size; i += 5) {
            const slope = .1 * .25 * 2 * Math.PI * Math.cos(2 * Math.PI * (i + .5) / size)
            const lean = 127.5 - 127.5 * slope / Math.hypot(1, slope)
            expect('Normal along u', across.at(i, 31).slice(0, 2), [lean, 127.5], 1.6)
            expect('Normal along v', upward.at(31, i).slice(0, 2), [127.5, lean], 1.6)
        }
        // Fine stripes settle at the mean in linear light. Their lost normals
        // turn into roughness while the average surface stays level.
        const top = Math.log2(size)
        for (let level = 1; level <= top; level++)
            expect('Mean colour at level ' + level, (await read(shapes.albedo, 3, level)).at(0, 0).slice(0, 3), Array(3).fill(encode(.5)), 2)
        const tip = (await read(shapes.relief, 3, top)).at(0, 0), near = (await read(shapes.relief, 3)).at(8, 8)
        expect('Mean normal', tip.slice(0, 2), [127.5, 127.5], 2)
        if (!(near[2] < 80 && tip[2] > 128)) throw Error('Lost normals must become roughness: ' + [near[2], tip[2]])
        // The floor of a trench sees the sky between its walls, and all of it
        // along the trench where the walls are more than an eighth of a tile
        // away. Rings at fixed distances let a little more light in.
        const trench = await read(shapes.relief, 4), sky = [trench.at(64, 20)[3] / 255, trench.at(4, 20)[3] / 255]
        let gap = 0
        for (let i = 0; i < 360; i++) {
            const wall = .03 / Math.abs(Math.cos(Math.PI * (i + .5) / 360))
            gap += (wall > .125 ? 1 : wall ** 2 / (wall ** 2 + .1 ** 2)) / 360
        }
        if (sky[0] < gap - .02 || sky[0] > gap + .1 || sky[1] < .97) throw Error('Unexpected occlusion: ' + [...sky, gap])
        if (seam(await read(shapes.albedo, 5))[0] < 8) throw Error('The seam test must notice a ramp')
        const slips = async (maps, layer) => (await read(maps.albedo, layer)).pixels.some((x, i) => x && i % 4 < 3)
        const trap = await bake(['uv.x - .5', 'uv.x'].map(x => ({wgsl:strict(surface('vec3f(1.), pow(' + x + ', 2.), .5, 1.'))})))
        if (!await slips(trap, 0) || await slips(trap, 1)) throw Error('The arithmetic test must notice a power of a negative number')

        const results = surfaceRecipes.map(({id}) => ({id}))
        const settings = {usual:() => undefined, least:r => r.knobs.map(k => k.min), most:r => r.knobs.map(k => k.max)}
        for (const [name, pick] of Object.entries(settings)) {
            const layers = surfaceRecipes.map(r => ({recipe:r.id, seed:5, knobs:pick(r)}))
            const maps = await bake(layers)
            const proof = await bake(layers.map((layer, i) => ({...layer, wgsl:strict(surfaceRecipes[i].wgsl)})))
            for (const [i, {id, tiles}] of surfaceRecipes.entries()) {
                const pictures = [await read(maps.albedo, i), await read(maps.relief, i)]
                const worst = Math.max(...pictures.flatMap(seam))
                if (tiles && worst > 1.2) throw Error(id + ' has a seam at its ' + name + ' settings: ' + worst)
                if (await slips(proof, i)) throw Error(id + ' uses arithmetic WGSL leaves undefined at its ' + name + ' settings')
                const {pixels} = pictures[1]
                let sum = 0
                for (let k = 0; k < pixels.length; k += 4) {
                    const x = pixels[k] / 127.5 - 1, y = pixels[k + 1] / 127.5 - 1
                    if (x * x + y * y > 1.01) throw Error(id + ' holds a broken normal')
                    sum += pixels[k + 3]
                }
                results[i][name] = {seam:worst, sky:+(sum / pixels.length * 4 / 255).toFixed(2)}
            }
            maps.dispose()
            proof.dispose()
        }

        // One seed is one picture. A host's textures outlive the bake.
        const host = (format, layers) => device.createTexture({size:[size, size, layers], format, mipLevelCount:3,
            usage:GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_SRC})
        const albedo = host('rgba8unorm-srgb', 4), relief = host('rgba8unorm', 4)
        open.push({dispose() { albedo.destroy(); relief.destroy() }})
        const kept = await bake([{recipe:'boulder', seed:3}, {recipe:'boulder', seed:3}, {recipe:'boulder', seed:4}], {albedo, relief})
        kept.dispose()
        const [first, again, other] = [await read(relief, 0), await read(relief, 1), await read(relief, 2)]
        if (!first.pixels.every((x, i) => x === again.pixels[i])) throw Error('The same layer must bake the same picture')
        if (first.pixels.every((x, i) => x === other.pixels[i])) throw Error('A new seed must change the picture')

        const message = await bake([{title:'Trial', wgsl:'// one\nfn surface(uv: vec2f, s: Spec) -> Surface { return nothing; }'}])
            .then(() => 'no error', error => error.message)
        if (!/Trial\n2:\d+ /.test(message)) throw Error('A faulty recipe must name its line: ' + message)
        return {sky:[...sky, gap], roughness:[near[2], tip[2]], recipes:results}
    } catch (error) {
        fault = error
        throw error
    } finally {
        for (const maps of open) maps.dispose()
        const validation = await device.popErrorScope()
        if (own) device.destroy()
        if (validation && !fault) throw Error(validation.message)
    }
}
