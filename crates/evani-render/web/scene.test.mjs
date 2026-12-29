import test from 'node:test'
import assert from 'node:assert/strict'
import {scenePipeline,sortDepth,ViewQueue,viewQueues,submit} from './scene.mjs'
import {framePair} from './frame-pair.mjs'

const identity=()=>[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]
const eye={isCamera:true,layers:{mask:1}}

test('moving neighbours, abrupt cuts and equal keys keep both draw orders stable',()=>{
    const q=new ViewQueue(),solid={id:1},blend={id:2,transparent:true}
    const obj=Array.from({length:288},(_,i)=>({id:i%31,renderOrder:0}))
    const front=(a,b)=>a.z-b.z||a.id-b.id,back=(a,b)=>b.z-a.z||a.id-b.id
    for(let frame=0;frame<48;frame++){
        q.begin()
        for(let i=0;i<obj.length;i++){
            let z=Math.floor(i/4)
            if(frame===24)z=-z
            else if(frame===25)z=0
            else if(i%37===frame%37)z+=frame%7+1
            const swapped=frame===35&&i>=280
            q.push(obj[i],null,((i%2===0)!==swapped)?solid:blend,0,z,i)
        }
        const opaque=q.opaque.slice().sort(front),transparent=q.transparent.slice().sort(back)
        q.sort()
        assert.deepEqual(q.opaque.map(r=>r.group),opaque.map(r=>r.group))
        assert.deepEqual(q.transparent.map(r=>r.group),transparent.map(r=>r.group))
        q.end()
    }
})

test('interrupted comparison cannot drop a draw from the next view',()=>{
    const q=new ViewQueue(),m={id:1},trap={get id(){throw Error('interrupted')}}
    for(let frame=0;frame<3;frame++){
        q.begin()
        for(let i=0;i<128;i++)q.push({id:i,renderOrder:0},null,frame===1&&i===25?trap:m,0,i===15&&frame===1?1:i,i)
        if(frame===1)assert.throws(()=>q.sort(),/interrupted/)
        else{
            q.sort()
            assert.deepEqual(q.opaque.map(r=>r.id),Array.from({length:128},(_,i)=>i))
        }
        q.end()
    }
})

const geometry={boundingSphere:{center:{x:1,y:2,z:3}}}
function shape(id,fields={}){
    return {isMesh:true,visible:true,id,layers:{mask:1},renderOrder:0,geometry,
        material:{visible:true,id,allowOverride:true},matrixWorld:{elements:identity()},
        children:[],...fields}
}
function device(){
    const queues=viewQueues(),drawn=[],passes=[]
    const d={
        lost:()=>false,createView:()=>({}),
        begin(v,world,camera,level){
            const lights={state:{shadowsArray:[]},pushLight:l=>passes.push(l.id),
                pushShadow:l=>lights.state.shadowsArray.push(l)}
            Object.assign(v,{active:true,queue:queues.get(world,level),lights,sorted:true,
                clip:identity(),geometry:{update:o=>o.geometry},shadows:true})
        },
        background(){},light(){},transmit(){},clear(){},bind(){},unbind(){},
        depth(){for(const mask of [1,3])pipeline.shadow(mask,{},n=>passes.push(n.id))},
        draw(n,world,camera,g,m){drawn.push([n.id,m.id])},
        resolve(){},end(v){v.active=false}
    }
    const pipeline=scenePipeline(d)
    return {d,pipeline,queues,drawn,passes}
}
test('a lighting lookup can read both shadows before the main colour pass',()=>{
    const {pipeline,d,drawn,passes}=device()
    const light=shape(8,{isMesh:false,isLight:true,castShadow:true})
    const root=shape(7,{isMesh:false,children:[shape(1,{castShadow:true}),light]})
    const aux=shape(3)
    const order=[]
    d.light=v=>order.push('light '+v.camera.name)
    d.clear=v=>order.push('colour '+v.camera.name)
    const main={...eye,name:'world'}
    pipeline.render(root,main,undefined,()=>{
        assert.deepEqual(passes,[8,1,1])
        assert.deepEqual(drawn,[])
        pipeline.render(aux,{...eye,name:'lookup'})
    })
    assert.deepEqual(order,['light lookup','colour lookup','light world','colour world'])
    assert.deepEqual(drawn,[[3,3],[1,1]])
    assert.equal(pipeline.stats.shadowViews,2)
    assert.throws(()=>pipeline.render(root,main,undefined,()=>{throw Error('interrupted')}),/interrupted/)
    pipeline.render(root,main)
    assert.deepEqual(drawn,[[3,3],[1,1],[1,1]])
    assert.throws(()=>pipeline.shadow(1,{},()=>{}),/outside/)
})
test('one visible tree walk serves both eyes and both shadow cascades',()=>{
    const {pipeline,drawn,passes}=device()
    const offscreen=shape(2,{castShadow:true,frustumCulled:true,intersectsFrustum:f=>!!f})
    const hidden=shape(3,{visible:false,children:[shape(4,{castShadow:true})]})
    const shadowOnly=shape(5,{castShadow:true,layers:{mask:2}})
    const light=shape(6,{isMesh:false,isLight:true,castShadow:true})
    const root=shape(7,{isMesh:false,children:[shape(1,{castShadow:true}),offscreen,hidden,shadowOnly,light]})
    pipeline.render(root,{...eye,isArrayCamera:true,cameras:[eye,eye]})
    assert.deepEqual(passes,[6,1,2,1,2,5])
    assert.deepEqual(drawn,[[1,1],[1,1]])
    assert.equal(pipeline.stats.shadowViews,2)
})
test('clip-space order, material grouping and selective override',()=>{
    const queue=new ViewQueue()
    const mesh=shape(1)
    mesh.matrixWorld.elements[14]=-7
    assert.equal(sortDepth(mesh,geometry,identity()),-4)
    for(const z of [-5,1,3])queue.push(mesh,geometry,{id:z,transparent:true},0,z,null)
    const m={id:81,allowOverride:true}
    queue.push(mesh,geometry,m,0,2,null)
    queue.push(mesh,geometry,{id:5,transmission:1},0,7,null)
    queue.sort()
    assert.deepEqual(queue.transparent.map(r=>r.z),[3,1,-5])
    assert.equal(queue.transmissive.length,1)
    const seen=[]
    submit(queue.opaque,{overrideMaterial:{id:15}},eye,(_n,_w,_e,_g,mat)=>seen.push(mat.id))
    assert.deepEqual(seen,[15])
    queue.begin();queue.end()
    assert(queue.pool.every(r=>!r.object&&!r.geometry&&!r.material))
})
test('failed and nested frames release scratch without corrupting the parent',()=>{
    const {d,pipeline,queues}=device()
    const parent=shape(1),child=shape(2)
    const order=[]
    d.draw=n=>{
        if(n===parent)pipeline.render(child,eye)
        order.push(n.id)
        if(n===child)throw Error('interrupted')
    }
    assert.throws(()=>pipeline.render(parent,eye),/interrupted/)
    d.draw=n=>order.push(n.id)
    pipeline.render(parent,eye)
    assert.deepEqual(order,[2,1])
    assert.equal(queues.get(parent,0).opaque.length,1)
    d.lost=()=>true
    pipeline.render(parent,eye)
    assert.deepEqual(order,[2,1])
})
test('resident colour and depth inputs reuse both history slots until resize',t=>{
    const old=globalThis.GPUTextureUsage
    globalThis.GPUTextureUsage={COPY_DST:2,TEXTURE_BINDING:4,RENDER_ATTACHMENT:16}
    t.after(()=>{globalThis.GPUTextureUsage=old})
    let copies=0,destroyed=0,allocated=0,groups=0
    const gpu={limits:{maxTextureDimension2D:4096},
      createTexture(){allocated++;return {createView:()=>({}),destroy(){destroyed++}}},
      queue:{copyExternalImageToTexture(){copies++}}}
    const pair=framePair(gpu),pipeline={},group=()=>++groups
    pair.resize(800,600)
    for(let i=0;i<10;i++){
        pair.resize(800,600)
        pair.copy(i%2,{width:800,height:600})
        pair.bind(pipeline,i%2,group)
    }
    assert.deepEqual([allocated,copies,groups,destroyed],[2,10,2,0])
    assert.throws(()=>pair.copy(0,{width:799,height:600}),/Resize/)
    assert.throws(()=>pair.resize(8000,4000),RangeError)
    pair.resize(1920,1080)
    assert.equal(pair.bind(pipeline,0,group),3)
    pair.release();pair.release()
    assert.deepEqual([allocated,destroyed],[4,4])
})
test('ordered layers share one view and preserve each layer’s solid and blend order',()=>{
    const {d,pipeline}=device()
    const cam={isCamera:true,layers:{mask:7}}
    const both=shape(8,{layers:{mask:6},material:{id:99,transparent:true}})
    const other=shape(7,{layers:{mask:4}})
    const first=shape(9,{layers:{mask:2}})
    const root=shape(1,{children:[other,both,first]})
    const frames=[],seen=[]
    d.draw=(n,w,c)=>seen.push([c.layers.mask,n.id])
    for(const action of ['begin','background','clear','bind','unbind','resolve','end']){
        const call=d[action]
        d[action]=(...args)=>{frames.push([action,cam.layers.mask]);return call(...args)}
    }
    pipeline.render(root,cam,[2,4])
    assert.deepEqual(frames,[['begin',2],['background',2],['clear',2],['bind',2],['unbind',4],['resolve',4],['end',4]])
    assert.deepEqual(seen,[[2,9],[2,8],[4,7],[4,8]])
    assert.equal(cam.layers.mask,7)
    assert.equal(pipeline.stats.passes,1)
    d.draw=()=>{throw Error('interrupted')}
    assert.throws(()=>pipeline.render(root,cam,[2,4]),/interrupted/)
    assert.equal(cam.layers.mask,7)
    assert.throws(()=>pipeline.render(root,cam,[]),/ordered masks/)
    assert.throws(()=>pipeline.render(root,{...cam,isArrayCamera:true},[1,2]),/single camera/)
})
