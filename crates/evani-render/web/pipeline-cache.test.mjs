import test from 'node:test'
import assert from 'node:assert/strict'
import {Programs,blend} from './programs.mjs'
import {Replay} from './replay.mjs'
import {Material,CustomBlending,NormalBlending} from './surfaces.mjs'
import {Matrix4} from './math.mjs'

const target={signature:'world',formats:['rgba16float'],depth:true,samples:1}
function fixture(){
 let serial=0
 const device={
  createBindGroupLayout:()=>({}),createBindGroup:()=>({}),createBuffer:()=>({}),queue:{writeBuffer(){}},
  createRenderPipeline:()=>({id:++serial}),
  createRenderBundleEncoder(){
   const cmd={}
   return {setPipeline(p){cmd.pipeline=p.id},setBindGroup(){},draw(_,n,start){cmd.start=start},finish:()=>cmd}
  }
 }
 const r={device,options:{bundles:true},info:{programs:[],render:{calls:0,triangles:0}},
  streams:{sequence:0,changed:()=>false},arena:{bind:()=>({})}}
 const p=r.programs=new Programs(r,{})
 const m=new Material()
 Object.assign(m,{blending:CustomBlending,blendSrc:204,blendDst:205,blendEquation:100,
  blendSrcAlpha:201,blendDstAlpha:200,blendEquationAlpha:100})
 const program={id:1,label:'animated surface',bindingCache:new WeakMap(),textures:[],sets:[],uniforms:{},
  pack:{fields:[{name:'modelMatrix',type:'mat4',offset:0,stride:16}],bytes:64}}
 const streams={key:'layout',buffers:[],slots:[]}
 const pipeline=(pass=target,inverted=false)=>p.pipeline(program,m,{},streams,pass,inverted)
 return {r,p,m,program,streams,pipeline}
}

test('pipeline hits compare all colour and alpha factors and equations, independent of dynamic constants',()=>{
 const {p,m,pipeline}=fixture()
 const initial=pipeline()
 assert.match(initial.signature,/\/204,205,100,201,200,100\/0\/0$/)
 m.blendAlpha=.25;m.blendColor.setRGB(1,.5,.75)
 assert.equal(pipeline(),initial)
 const changes={blendSrc:201,blendDst:200,blendEquation:101,blendSrcAlpha:204,blendDstAlpha:205,blendEquationAlpha:102}
 for(const [key,value] of Object.entries(changes)){
  const old=m[key]
  m[key]=value
  const alternate=pipeline()
  assert.notEqual(alternate,initial,key)
  assert.deepEqual(alternate.desc.fragment.targets[0].blend,blend(m))
  assert.equal(pipeline(),alternate)
  m[key]=old
  assert.equal(pipeline(),initial)
 }
 assert.equal(p.pipelines.size,7)
 m.blending=NormalBlending
 assert.equal(pipeline().desc.fragment.targets[0].blend,undefined)
 m.blending=CustomBlending
 assert.equal(pipeline(),initial)
})

test('polygon bias, slope, face and target changes preserve exact pipeline identities',()=>{
 const {m,pipeline}=fixture()
 const flat=pipeline()
 m.polygonOffset=true;m.polygonOffsetUnits=1.1;m.polygonOffsetFactor=.125
 const raised=pipeline()
 assert.notEqual(raised,flat)
 assert.equal(raised.desc.depthStencil.depthBias,1)
 assert.equal(raised.desc.depthStencil.depthBiasSlopeScale,.125)
 m.polygonOffsetUnits=1.3
 assert.equal(pipeline(),raised)
 m.polygonOffsetUnits=1.6
 const twice=pipeline()
 assert.equal(twice.desc.depthStencil.depthBias,2)
 m.polygonOffsetFactor=.25
 const steeper=pipeline()
 assert.notEqual(steeper,twice)
 assert.notEqual(pipeline(target,true),steeper)
 assert.equal(pipeline(),steeper)
 const msaa={...target,signature:'coverage',samples:4}
 assert.equal(pipeline(msaa).desc.multisample.count,4)
 assert.equal(pipeline(),steeper)
 m.colorWrite=false
 assert.equal(pipeline().desc.fragment.targets[0].writeMask,0)
 m.colorWrite=true
 assert.equal(pipeline(),steeper)
 m.polygonOffset=false
 assert.equal(pipeline(),flat)
})

test('replay sends only visible commands in order after panning, early sends, material edits and aborts',()=>{
 const {r,m,program,streams,pipeline}=fixture()
 const replay=new Replay(r),events=[]
 const v={eye:{},width:512,depthOnly:true,destination:target,pass:{executeBundles(items){
  events.push(items.map(c=>[c.start,c.pipeline]))
 }}}
 const actors=Array.from({length:96},()=>({matrixWorld:new Matrix4()}))
 const draw=i=>assert(replay.draw(v,actors[i],m,{},program,streams,pipeline(),{start:i,count:3,instances:1}))
 const next=()=>{replay.end(v);replay.flush(true);r.streams.sequence++;replay.begin(v)}
 replay.begin(v)
 const page=v.replay,old=pipeline().pipeline.id
 for(let i=0;i<96;i++){
  if(i===32)page.send(v)
  draw(i)
 }
 next()
 assert.deepEqual(events[0],Array.from({length:32},(_,i)=>[i,old]))
 assert.deepEqual(events[1],Array.from({length:64},(_,i)=>[i+32,old]))
 assert(page.bundles.every(x=>x===null))
 draw(86)
 m.blendDst=200
 const changed=pipeline().pipeline.id
 assert.notEqual(changed,old)
 draw(7);draw(4);next()
 assert.deepEqual(events[2],[[86,old],[7,changed],[4,changed]])
 next()
 assert.equal(events.length,3)
 draw(8);draw(11);replay.flush(false)
 assert(page.bundles.every(x=>x===null))
 r.streams.sequence++;replay.begin(v)
 draw(95);next()
 assert.deepEqual(events[3],[[95,changed]])
 draw(2)
 assert.throws(()=>page.send({pass:{executeBundles(){throw Error('interrupted')}}}),/interrupted/)
 assert(page.bundles.every(x=>x===null))
 replay.flush(false)
})
