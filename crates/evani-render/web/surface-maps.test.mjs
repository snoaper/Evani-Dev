import test from 'node:test'
import assert from 'node:assert/strict'
import {surfaceMaps, surfaceRecipes, surfaceLayer} from './surface-maps.mjs'

const custom = 'fn surface(uv: vec2f, s: Spec) -> Surface { return Surface(s.colors[1].rgb, .5, .6, 1.); }'

// A device that counts what the bake asks of it.
function bench(t, {full = false} = {}) {
    globalThis.GPUBufferUsage = {UNIFORM:64, COPY_DST:8}
    globalThis.GPUTextureUsage = {RENDER_ATTACHMENT:16, TEXTURE_BINDING:4, COPY_SRC:1}
    t.after(() => {delete globalThis.GPUBufferUsage; delete globalThis.GPUTextureUsage})
    const log = {modules:0, pipelines:0, textures:[], buffers:[], passes:[], submits:0, waits:0, scopes:[]}
    const texture = info => {
        const [width, height, depthOrArrayLayers] = info.size
        const made = {...info, width, height, depthOrArrayLayers, destroyed:0,
            createView:view => ({texture:made, ...view}), destroy() { ++made.destroyed }}
        return made
    }
    const device = {
        limits:{maxTextureDimension2D:8192, maxTextureArrayLayers:256},
        createShaderModule({code}) {
            ++log.modules
            const lines = code.split('\n')
            const at = lines.findIndex(line => line.includes('mistake'))
            const messages = at < 0 ? [] : [{type:'error', lineNum:at + 1, linePos:3, message:'unresolved value'}]
            return {getCompilationInfo:async () => ({messages})}
        },
        async createRenderPipelineAsync({label, fragment}) {
            ++log.pipelines
            return {label, entry:fragment.entryPoint, getBindGroupLayout:() => ({})}
        },
        createTexture(info) { const made = texture(info); log.textures.push(made); return made },
        createBuffer(info) { const made = {...info, destroyed:0, destroy() { ++made.destroyed }}; log.buffers.push(made); return made },
        createSampler:info => info,
        createBindGroup:info => info,
        createCommandEncoder:() => ({
            beginRenderPass({colorAttachments}) {
                const pass = {views:colorAttachments.map(a => a.view)}
                log.passes.push(pass)
                return {setPipeline(p) { pass.entry = p.entry }, setBindGroup(i, group) { pass.group = group },
                    draw(n) { assert.equal(n, 3) }, end() {}}
            },
            finish:() => ({}),
        }),
        pushErrorScope(filter) { log.scopes.push(filter) },
        async popErrorScope() { return log.scopes.pop() === 'out-of-memory' && full ? {message:'full'} : null },
        queue:{writeBuffer(buffer, offset, data) { buffer.data = data }, submit() { ++log.submits },
            async onSubmittedWorkDone() { ++log.waits }},
    }
    return {device, log, texture}
}
const usage = 4 | 16
const pair = (texture, size, layers, mipLevelCount) => ({
    albedo:texture({format:'rgba8unorm-srgb', size:[size, size, layers], mipLevelCount, usage}),
    relief:texture({format:'rgba8unorm', size:[size, size, layers], mipLevelCount, usage}),
})

test('the catalogue holds complete recipes with distinct names and usable defaults', () => {
    const ids = ['bark-corded', 'bark-plated', 'bark-smooth', 'bark-peeling', 'moss', 'turf', 'forest-floor', 'soil',
        'sand-ripples', 'snow', 'ice', 'boulder', 'strata', 'cobbles', 'pebbles', 'cut-stone', 'planks', 'shingles',
        'thatch', 'plaster', 'knit', 'leaf-blade', 'coral', 'seabed', 'fleece']
    assert.deepEqual(surfaceRecipes.map(r => r.id), ids)
    assert.deepEqual(surfaceRecipes.filter(r => !r.tiles).map(r => r.id), ['leaf-blade'])
    assert.equal(new Set(surfaceRecipes.map(r => r.title)).size, ids.length)
    for (const {id, metres, relief, colors, knobs, wgsl} of surfaceRecipes) {
        assert.ok(metres > 0 && relief > 0 && relief < metres, id)
        assert.ok(colors.length === 4 && colors.flat().every(c => c >= 0 && c <= 1), id)
        assert.ok(knobs.length > 0 && knobs.length <= 8, id)
        assert.equal(new Set(knobs.map(k => k.name)).size, knobs.length, id)
        for (const {name, value, min, max} of knobs) assert.ok(min < max && value >= min && value <= max, id + ' ' + name)
        assert.match(wgsl, /fn surface\(uv: vec2f, s: Spec\) -> Surface/, id)
        // Each knob is read, so none of them is a dead control.
        knobs.forEach((knob, i) => assert.ok(wgsl.includes('s.knobs[' + (i >> 2) + '].' + 'xyzw'[i & 3]), id + ' ' + knob.name))
        // WGSL leaves pow of a negative number undefined, so squares are products.
        assert.doesNotMatch(wgsl, /\bpow\([^\n]*, 2\.\)/, id)
    }
})

test('a layer fills in recipe defaults and keeps knobs within their range', () => {
    const moss = surfaceRecipes.find(r => r.id === 'moss')
    const usual = surfaceLayer('moss')
    assert.deepEqual(usual.colors, moss.colors)
    assert.notEqual(usual.colors[0], moss.colors[0], 'changing a layer leaves the catalogue alone')
    assert.deepEqual(usual.knobs, [...moss.knobs.map(k => k.value), 0])
    assert.deepEqual([usual.seed, usual.metres, usual.relief, usual.tiles], [1, moss.metres, moss.relief, true])
    const named = surfaceLayer('moss', {seed:7, knobs:{clumps:500, fresh:-1}, colors:[null, [.1,.2,.3]]})
    assert.deepEqual([named.knobs[0], named.knobs[4], named.seed], [9, 0, 7])
    assert.deepEqual(named.colors.slice(0, 2), [moss.colors[0], [.1,.2,.3]])
    const listed = surfaceLayer({recipe:'moss', knobs:new Float32Array([3, .5])}, {relief:.02})
    assert.deepEqual([...listed.knobs.slice(0, 3), listed.relief], [3, .5, moss.knobs[2].value, .02])
    assert.equal(surfaceLayer({recipe:'moss', knobs:[null, .25]}).knobs[0], moss.knobs[0].value)
    assert.deepEqual(surfaceLayer(usual), usual, 'a complete layer passes through unchanged')
    assert.equal(surfaceLayer(usual, {knobs:{clumps:6}}).knobs[0], 6)
    const own = surfaceLayer({wgsl:custom, knobs:[-4, 900], tiles:false})
    assert.deepEqual([own.recipe, own.knobs[0], own.knobs[1], own.tiles], [null, -4, 900, false])
    const edited = surfaceLayer({recipe:'moss', wgsl:custom, knobs:{clumps:5}})
    assert.deepEqual([edited.recipe, edited.wgsl, edited.knobs[0]], ['moss', custom, 5])
    for (const bad of ['mos', {}, {recipe:'moss', knobs:{clump:1}}, {recipe:'moss', knobs:[NaN]},
        {recipe:'moss', knobs:Array(9).fill(0)}, {recipe:'moss', colors:[[0,0]]}, {recipe:'moss', colors:[[0,0,2]]},
        {recipe:'moss', colors:Array(5).fill([0,0,0])}, {recipe:'moss', seed:-1}, {recipe:'moss', seed:.5},
        {recipe:'moss', seed:2 ** 32}, {recipe:'moss', metres:0}, {recipe:'moss', relief:-1}, {recipe:'moss', relief:Infinity}])
        assert.throws(() => surfaceLayer(bad), RangeError)
    for (const wgsl of ['', 'fn colour() {}', 7]) assert.throws(() => surfaceLayer({wgsl}), TypeError)
})

test('a bake owns the textures it makes, fills every mip level and frees its scratch space', async t => {
    const {device, log} = bench(t)
    const maps = await surfaceMaps(device, {size:64, layers:[{recipe:'moss', seed:9, knobs:{clumps:5}}, 'soil', {wgsl:custom}]})
    const {albedo, relief} = maps
    assert.deepEqual([albedo.format, relief.format], ['rgba8unorm-srgb', 'rgba8unorm'])
    for (const map of [albedo, relief]) {
        assert.deepEqual([map.width, map.height, map.depthOrArrayLayers, map.mipLevelCount], [64, 64, 3, 7])
        assert.equal(map.usage & usage, usage)
        assert.equal(map.destroyed, 0)
    }
    assert.equal(maps.size, 64)
    assert.deepEqual(maps.layers.map(l => l.recipe), ['moss', 'soil', null])
    assert.ok(log.textures.filter(m => m !== albedo && m !== relief).every(m => m.destroyed === 1))
    assert.ok(log.buffers.every(b => b.destroyed === 1))
    assert.deepEqual([log.submits, log.waits, log.scopes.length], [3, 2, 0])

    // Every layer and level is written once, from the level above it.
    const written = log.passes.filter(p => p.views[0].texture === albedo)
    assert.deepEqual(written.map(p => [p.views[0].baseArrayLayer, p.views[0].baseMipLevel]),
        [0,1,2].flatMap(layer => [0,1,2,3,4,5,6].map(level => [layer, level])))
    for (const {views, entry, group} of written) {
        assert.deepEqual([views[1].texture, views[1].baseArrayLayer, views[1].baseMipLevel],
            [relief, views[0].baseArrayLayer, views[0].baseMipLevel])
        if (views[0].baseMipLevel === 0) assert.equal(entry, 'settleSurface')
        else assert.deepEqual(group.entries.map(e => [e.resource.texture, e.resource.baseMipLevel]),
            [[albedo, views[0].baseMipLevel - 1], [relief, views[0].baseMipLevel - 1]])
    }
    const numbers = new Float32Array(log.buffers[0].data), whole = new Uint32Array(log.buffers[0].data)
    assert.deepEqual([numbers[16], whole[24], numbers[27], whole[28]], [5, 9, 1 / 128, 1])
    assert.equal(numbers[64 + 25], Math.fround(maps.layers[1].metres), 'each layer has its own 256-byte block')
    maps.dispose()
    maps.dispose()
    assert.deepEqual([albedo.destroyed, relief.destroyed], [1, 1])
})

test('host textures stay with the host and programs are reused on the same device', async t => {
    const {device, log, texture} = bench(t)
    const host = pair(texture, 32, 4, 3)
    const maps = await surfaceMaps(device, {size:32, ...host, layers:['snow']})
    assert.deepEqual([maps.albedo, maps.relief], [host.albedo, host.relief])
    assert.deepEqual(log.passes.filter(p => p.views[0].texture === host.albedo).map(p => p.views[0].baseMipLevel), [0, 1, 2])
    maps.dispose()
    assert.deepEqual([host.albedo.destroyed, host.relief.destroyed], [0, 0])
    assert.deepEqual([log.modules, log.pipelines], [4, 4])
    await surfaceMaps(device, {size:32, ...host, layers:[{recipe:'snow', seed:2}, {recipe:'snow', knobs:[5]}]})
    assert.equal(log.modules, 4, 'a new seed or knob needs no new program')
    // The other map is made to match when the host brings only one.
    const mixed = await surfaceMaps(device, {size:32, albedo:host.albedo, layers:['snow', 'ice']})
    assert.deepEqual([log.modules, mixed.relief.mipLevelCount], [5, 3])
    mixed.dispose()
    assert.deepEqual([host.albedo.destroyed, mixed.relief.destroyed], [0, 1])
    const other = bench(t)
    await surfaceMaps(other.device, {size:32, layers:['snow']})
    assert.equal(other.log.modules, 4, 'programs belong to one device')
})

test('unusable requests fail before any GPU work', async t => {
    const {device, log, texture} = bench(t)
    const good = pair(texture, 32, 1, 6)
    const change = info => texture({...good.albedo, size:[32, 32, 1], ...info})
    const layers = ['moss']
    for (const size of [0, 8, 48, 100.5, NaN, 8192]) await assert.rejects(surfaceMaps(device, {size, layers}), RangeError)
    for (const list of [undefined, [], 'moss', Array(257).fill('moss')])
        await assert.rejects(surfaceMaps(device, {size:32, layers:list}), RangeError)
    await assert.rejects(surfaceMaps(device), RangeError)
    await assert.rejects(surfaceMaps(device, {size:32, layers:['nothing']}), RangeError)
    await assert.rejects(surfaceMaps(device, {size:32, layers, albedo:good.relief}), TypeError)
    await assert.rejects(surfaceMaps(device, {size:32, layers, albedo:change({usage:4})}), TypeError)
    await assert.rejects(surfaceMaps(device, {size:64, layers, ...good}), RangeError)
    await assert.rejects(surfaceMaps(device, {size:32, layers:['moss', 'soil'], ...good}), RangeError)
    await assert.rejects(surfaceMaps(device, {size:32, layers, albedo:change({sampleCount:4})}), RangeError)
    await assert.rejects(surfaceMaps(device, {size:32, layers, ...good, albedo:change({mipLevelCount:2})}), RangeError)
    assert.deepEqual([log.modules, log.textures.length, log.submits], [0, 0, 0])
})

test('a faulty recipe names its own line and can be corrected', async t => {
    const {device, log} = bench(t)
    const faulty = '// first line\n' + custom.replace('.5', 'mistake')
    const bake = wgsl => surfaceMaps(device, {size:16, layers:[{title:'Trial', wgsl}]})
    for (let i = 0; i < 2; i++) await assert.rejects(bake(faulty), /Trial\n2:3 unresolved value/)
    assert.deepEqual([log.textures.length, log.scopes.length], [0, 0])
    const maps = await bake(faulty.replace('mistake', '.5'))
    maps.dispose()
    assert.equal(log.submits, 1)
})

test('running out of graphics memory releases every texture the bake made', async t => {
    const {device, log, texture} = bench(t, {full:true})
    const {albedo} = pair(texture, 32, 1, 6)
    await assert.rejects(surfaceMaps(device, {size:32, albedo, layers:['moss']}), /graphics memory/)
    assert.ok(log.textures.length > 0 && log.textures.every(m => m.destroyed === 1))
    assert.deepEqual([albedo.destroyed, log.submits, log.scopes.length], [0, 0, 0])
})
