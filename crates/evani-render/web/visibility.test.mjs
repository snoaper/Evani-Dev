import assert from 'node:assert/strict'
import test from 'node:test'
import {createVisibility, frustumPlanes} from './visibility.mjs'

const identity = [1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1]
const planes = frustumPlanes(identity)
const input = n => new Float32Array(4*n).fill(1)

async function setup(t, max = 1 << 27) {
    const saved = new Map()
    for (const [k,v] of Object.entries({
        GPUShaderStage:{COMPUTE:4},
        GPUBufferUsage:{COPY_DST:1,COPY_SRC:2,STORAGE:4,UNIFORM:8,INDIRECT:16,VERTEX:32},
    })) {
        saved.set(k,Object.getOwnPropertyDescriptor(globalThis,k))
        Object.defineProperty(globalThis,k,{value:v,configurable:true})
    }
    t.after(()=>{
        for (const [k,v] of saved) {
            if (v) Object.defineProperty(globalThis,k,v)
            else delete globalThis[k]
        }
    })
    const buffers=[], writes=[], pipelines=[], calls=[], draws=[], clears=[]
    const device = {
        limits:{maxComputeWorkgroupsPerDimension:65535,maxStorageBufferBindingSize:max,maxBufferSize:max},
        createShaderModule:({code})=>({code}),
        createPipelineLayout:({bindGroupLayouts})=>bindGroupLayouts,
        createBindGroupLayout:({entries})=>entries,
        createBindGroup:({entries})=>entries.map(e=>e.resource.buffer),
        async createComputePipelineAsync({compute}) {
            pipelines.push(compute.entryPoint)
            assert(compute.module.code.includes('fn '+compute.entryPoint+'('))
            return compute.entryPoint
        },
        createBuffer({label,size,usage}) {
            assert(size>0 && size%4===0)
            const item={label,size,usage,raw:new ArrayBuffer(size),released:0,destroy(){this.released++}}
            buffers.push(item)
            return item
        },
        queue:{
            writeBuffer(buffer, offset, src, start=0, size=src.length-start) {
                assert.equal(buffer.released,0)
                assert.ok(buffer.usage & GPUBufferUsage.COPY_DST)
                const bytes=src.subarray(start,start+size)
                const view=new Uint8Array(bytes.buffer,bytes.byteOffset,bytes.byteLength)
                new Uint8Array(buffer.raw).set(view,offset)
                writes.push([buffer.label,offset,view.byteLength])
            },
        },
        createRenderBundleEncoder(){
            return {drawIndexedIndirect:(b,n)=>draws.push([b,n]),finish:()=>({})}
        },
    }
    const encoder={
        clearBuffer:(...args)=>clears.push(args),
        beginComputePass(){
            let name,group
            return {
                setBindGroup(i,g){assert.equal(i,0);group=g},
                setPipeline(p){name=p},
                dispatchWorkgroups(n){assert.equal(group.length,5);calls.push([name,n])},
                end(){},
            }
        },
    }
    const engine=await createVisibility(device)
    t.after(engine.dispose)
    return {engine,encoder,buffers,writes,pipelines,calls,draws,clears}
}

test('clip equations respect depth convention and a translated camera',()=>{
    assert.deepEqual([...planes],[
        1,0,0,1, -1,0,0,1, 0,1,0,1, 0,-1,0,1, 0,0,1,0, 0,0,-1,1,
    ])
    const moved=identity.slice()
    moved[12]=-38
    const output=new Float32Array(24)
    assert.equal(frustumPlanes(moved,output,true),output)
    assert.equal(output[3],-37)
    assert.equal(output[7],39)
    assert.equal(output[19],1)
    assert.throws(()=>frustumPlanes(identity.slice(0,12)))
})

test('camera work scales by pages, shares immutable spheres and uploads only dirty ranges',async t=>{
    const {engine,encoder,buffers,writes,calls,pipelines}=await setup(t)
    const batch=engine.batch({bounds:input(65537),indexCount:312,firstIndex:4,baseVertex:-5,margin:.1})
    const main=batch.view(),mirror=batch.view()
    assert.equal(pipelines.length,4)
    assert.equal(buffers.filter(b=>b.label==='Evani bounding spheres').length,1)
    assert.notEqual(main.ids,mirror.ids)
    assert.notEqual(main.args,mirror.args)
    assert(main.ids.usage & GPUBufferUsage.VERTEX)
    assert(main.args.usage & GPUBufferUsage.INDIRECT)
    assert.deepEqual([...new Int32Array(main.args.raw)],[312,0,4,-5,0])
    writes.length=0
    const p=planes.slice()
    p.set([0,2,0,7]);p.set([0,0,0,1],20)
    main.encode(encoder,p)
    mirror.encode(encoder,planes,512)
    assert.deepEqual(calls,[['classify',129],['pageOffsets',1],['scatter',129],['classify',1]])
    assert.deepEqual(writes,[['Evani visibility camera',0,112],['Evani visibility camera',0,112]])
    const camera=buffers.find(b=>b.label==='Evani visibility camera').raw
    assert.deepEqual([...new Float32Array(camera,0,4)],[0,1,0,3.5])
    assert.deepEqual([...new Float32Array(camera,80,4)],[0,0,0,0])
    assert.deepEqual([...new Uint32Array(camera,96,2)],[65537,129])
    assert.equal(new Float32Array(camera)[26],Math.fround(.1))
    batch.update(65535,new Float32Array([10,0,1,8,1,2,3,4]))
    assert.deepEqual(writes.at(-1),['Evani bounding spheres',65535*16,32])
    calls.length=0
    const size=buffers.length
    mirror.encode(encoder,p,513)
    assert.deepEqual(calls,[['classify',2],['pageOffsets',1],['scatter',2]])
    assert.equal(size,buffers.length)
    assert.equal(pipelines.length,4)
})

test('small and empty draws dispatch nothing and correctly reset after compaction',async t=>{
    const {engine,encoder,writes,calls}=await setup(t)
    const view=engine.batch({bounds:input(300),indexCount:24}).view()
    assert.equal(view.encode(encoder,planes,128),false)
    const n=writes.length
    assert.equal(view.encode(encoder,planes,128),false)
    assert.equal(writes.length,n)
    assert.equal(calls.length,0)
    const visible=new Uint32Array(view.ids.raw)
    assert.equal(visible[127],127)
    const args=new Uint32Array(view.args.raw)
    assert.equal(args[1],128)
    assert.equal(view.encode(encoder,planes,129),true)
    visible.fill(921)
    assert.equal(view.encode(encoder,planes,6),false)
    assert.deepEqual([...visible.slice(0,6)],[0,1,2,3,4,5])
    assert.equal(args[1],6)
    view.encode(encoder,planes,0)
    assert.equal(args[1],0)
    assert.equal(view.encode(encoder,null),false)
    assert.equal(args[1],300)
    assert.equal(visible[299],299)
    const empty=engine.batch({bounds:input(0),indexCount:0}).view()
    assert.equal(empty.encode(encoder,planes),false)
    assert.equal(new Uint32Array(empty.args.raw)[1],0)
})

test('direct-only views omit compute resources and upload new IDs once per view',async t=>{
    const {engine,encoder,buffers,writes,calls}=await setup(t)
    const batch=engine.batch({capacity:513,threshold:513,indexCount:36})
    const main=batch.view(),mirror=batch.view()
    assert.equal(buffers.length,5) // shared spheres and two pairs of IDs and args
    writes.length=0
    main.encode(encoder,planes,0)
    assert.equal(writes.length,0)
    for (let i=1;i<=513;i++) main.encode(encoder,planes,i)
    main.encode(encoder,null,0)
    main.encode(encoder,null,513)
    mirror.encode(encoder,null,129)
    const ids=writes.filter(([label])=>label===main.ids.label)
    assert.equal(ids.length,514)
    for(let i=0;i<513;i++) assert.deepEqual(ids[i],[main.ids.label,4*i,4])
    assert.deepEqual(ids[513],[mirror.ids.label,0,129*4])
    assert.equal(calls.length,0)
    for(const [view,n] of [[main,513],[mirror,129]]) {
        assert.equal(new Uint32Array(view.args.raw)[1],n)
        const values=new Uint32Array(view.ids.raw)
        for(let i=0;i<n;i++) assert.equal(values[i],i)
    }
    batch.dispose()
    assert.ok(buffers.every(b=>b.released===1))
})

test('stationary cameras reuse uniforms but still cull changing GPU bounds',async t=>{
    const {engine,encoder,buffers,writes,calls}=await setup(t)
    const view=engine.batch({capacity:1024,indexCount:12}).view()
    const camera=buffers.find(b=>b.label==='Evani visibility camera')
    const p=Array.from(planes)
    writes.length=0
    view.encode(encoder,p,512)
    view.encode(encoder,planes,512)
    view.encode(encoder,p,513)
    assert.deepEqual(writes,[[camera.label,0,112],[camera.label,96,8]])
    assert.deepEqual(calls,[['classify',1],['classify',1],['classify',2],['pageOffsets',1],['scatter',2]])
    assert.deepEqual([...new Uint32Array(camera.raw,96,2)],[513,2])
    p[3]=3
    view.encode(encoder,p,513)
    assert.equal(new Float32Array(camera.raw)[3],3)
    assert.equal(writes.length,3)
    const invalid=p.slice()
    invalid[3]=12
    invalid[20]=NaN
    assert.throws(()=>view.encode(encoder,invalid,513))
    view.encode(encoder,p,512)
    assert.equal(new Float32Array(camera.raw)[3],3)
    assert.deepEqual(writes.slice(2),[[camera.label,0,112],[camera.label,0,112]])
    view.encode(encoder,null,300)
    view.encode(encoder,p,512)
    new Uint32Array(view.ids.raw).fill(995)
    view.encode(encoder,null,200)
    assert.deepEqual(writes.at(-2),[view.ids.label,0,800])
    assert.equal(new Uint32Array(view.ids.raw)[199],199)
})

test('one dispatch and one counter clear for unordered compaction',async t=>{
    const {engine,encoder,clears,calls}=await setup(t)
    const view=engine.batch({bounds:input(4352),indexCount:12,threshold:0,order:'unordered'}).view()
    view.encode(encoder,planes)
    view.encode(encoder,planes,3)
    assert.deepEqual(clears,[[view.args,4,4],[view.args,4,4]])
    assert.deepEqual(calls,[['unordered',9],['unordered',1]])
})

test('GPU-produced bounds have a stable writable allocation with no CPU sphere upload',async t=>{
    const {engine,encoder,writes}=await setup(t)
    const batch=engine.batch({capacity:513,indexCount:9})
    assert.ok(batch.spheres.usage & GPUBufferUsage.STORAGE)
    assert.equal(batch.spheres.size,513*16)
    assert.equal(writes.length,0)
    assert.equal(batch.view().encode(encoder,planes),true)
    assert.equal(writes.some(([name])=>name===batch.spheres.label),false)
    batch.dispose()
    assert.equal(batch.spheres.released,1)
})

test('bundles retain the live indirect buffer, invalidate on demand and retire once',async t=>{
    const {engine,encoder,buffers,draws}=await setup(t)
    const batch=engine.batch({bounds:input(1024),indexCount:24})
    const view=batch.view(),second=batch.view()
    const pass={colorFormats:['bgra8unorm']}
    const bind=(_,v)=>assert.equal(v,view)
    const bundle=view.bundle(pass,bind)
    view.encode(encoder,planes)
    assert.equal(view.bundle(pass,bind),bundle)
    assert.deepEqual(draws,[[view.args,0]])
    view.invalidate()
    assert.notEqual(view.bundle(pass,bind),bundle)
    second.dispose()
    assert.throws(()=>second.encode(encoder,planes),/disposed/)
    assert.equal(view.encode(encoder,planes),true)
    batch.dispose()
    engine.dispose()
    assert(buffers.every(b=>b.released===1))
    assert.throws(()=>view.bundle(pass,bind),/disposed/)
    assert.throws(()=>batch.update(0,input(4)),/disposed/)
    assert.throws(()=>batch.view(),/disposed/)
    assert.throws(()=>engine.batch({bounds:input(12),indexCount:3}),/disposed/)
})

test('invalid input fails before GPU writes',async t=>{
    const {engine,encoder,buffers,writes}=await setup(t,16384)
    const create=(bounds,extra={})=>engine.batch({bounds,indexCount:20,...extra})
    assert.throws(()=>create(input(1025)))
    assert.throws(()=>create(input(100),{order:'fast'}))
    assert.throws(()=>create(input(100),{baseVertex:2**31}))
    assert.throws(()=>create(input(100),{margin:-1}))
    assert.throws(()=>create(new Float32Array([1,1,1,-1])))
    assert.throws(()=>create(new Float32Array([0,0,NaN,1])))
    assert.throws(()=>create(new Float32Array(3)))
    assert.equal(buffers.length,0)
    const batch=create(input(1024)),view=batch.view()
    const n=writes.length
    assert.throws(()=>batch.update(1024,input(1)))
    assert.throws(()=>view.encode(encoder,planes,1025))
    assert.throws(()=>view.encode(encoder,new Float32Array(24).fill(NaN)))
    assert.throws(()=>view.encode(encoder,new Float32Array(23)))
    assert.equal(writes.length,n)
})
