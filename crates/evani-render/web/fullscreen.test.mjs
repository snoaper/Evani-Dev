import test from 'node:test'
import assert from 'node:assert/strict'
import {fullscreen,fullscreenInPass} from './fullscreen.mjs'

function fixture(){
 const events=[]
 const target={viewport:{x:0,y:0,z:93,w:57},name:'film'}
 const mesh={geometry:{},material:{isShaderMaterial:true}}
 const camera={},world={name:'effects'}
 const encoder={beginRenderPass(desc){
  events.push(['pass',desc.label,desc.colorAttachments[0].loadOp])
  return {setViewport(...v){events.push(['viewport',...v])},end(){events.push(['end'])}}
 }}
 const surface={
  current:{pass:null},face:2,mip:1,target,autoClear:true,
  info:{render:{frame:5}},evani:{stats:{passes:0,visibleDraws:0}},
  clearColor:{r:0,g:0,b:0},clearAlpha:1,commands:()=>encoder,
  abort(){events.push(['abort'])},
  maps:{
   target(t,mip){assert.equal(t,target);events.push(['target',mip]);return {w:120,h:80}},
   attachments(rt,face,loadOp){events.push(['attach',face]);return [{loadOp}]},
   finish(enc,rt,face){assert.equal(enc,encoder);events.push(['finish',face])}
  },
  screen(){return {screen:true,w:200,h:100,colors:[{view:{}}]}},
  renderBufferDirect(eye,scene,g,m,o,group){
   assert.equal(eye,camera);assert.equal(scene,world);assert.equal(g,mesh.geometry)
   assert.equal(m,mesh.material);assert.equal(o,mesh);assert.equal(group,null)
   assert.equal(this.current.drawNumber,this.info.render.frame)
   assert(this.current.pass)
   events.push(['draw',this.current.screen,this.current.width,this.current.height])
  }
 }
 return {events,r:surface,mesh,draw:()=>fullscreen(surface,mesh,world,camera),
  seed:()=>fullscreenInPass(surface,mesh,world,camera)}
}

test('a fullscreen source uses the active target, level and layer, then restores its parent',()=>{
 const {events,r,draw}=fixture()
 const prior=r.current
 draw()
 assert.equal(r.current,prior)
 assert.deepEqual(events,[
  ['target',1],['attach',2],['pass','effects','clear'],['viewport',0,0,93,57,0,1],
  ['draw',false,120,80],['end'],['finish',2]
 ])
 events.length=0
 r.target=null;r.autoClear=false;r.viewport=[5,4,87,75]
 draw()
 assert.equal(r.current,prior)
 assert.deepEqual(events,[['pass','effects','load'],['viewport',5,21,87,75,0,1],['draw',true,200,100],['end']])
 assert.equal(r.info.render.frame,7)
 assert.deepEqual(r.evani.stats,{passes:2,visibleDraws:2})
})

test('an aborted fullscreen draw closes the pass and leaves no state on the reused view',()=>{
 const {events,r,draw}=fixture(),prior=r.current,original=r.renderBufferDirect
 r.renderBufferDirect=()=>{throw Error('shader failed')}
 assert.throws(draw,/shader failed/)
 assert.equal(r.current,prior)
 assert.deepEqual(events.slice(-2),[['end'],['abort']])
 r.renderBufferDirect=original
 draw()
 assert.deepEqual(events.at(-1),['finish',2])
})

test('fullscreen draws ignore lost surfaces and reject lighting or an active render pass',()=>{
 const {events,r,mesh,draw}=fixture()
 r.lost=true;draw();r.lost=false;r.disposed=true;draw();r.disposed=false
 mesh.material.lights=true;assert.throws(draw,/unlit/)
 mesh.material.lights=false;r.current.pass={}
 assert.throws(draw,/active scene pass/)
 assert.deepEqual(events,[])
})

test('a scene seed draws in the existing pass without ending or resolving it',()=>{
 const {events,r,seed}=fixture()
 assert.throws(seed,/active scene/)
 const prior=r.current
 Object.assign(prior,{pass:{end(){throw Error('closed scene pass')}},target:r.target,
  destination:{w:64,h:48},drawNumber:r.info.render.frame,streams:[]})
 seed()
 assert.equal(r.current,prior)
 assert.deepEqual(events,[['draw',false,64,48]])
 assert.equal(r.info.render.frame,5)
 assert.deepEqual(r.evani.stats,{passes:0,visibleDraws:1})
 r.renderBufferDirect=()=>{throw Error('shader failed')}
 assert.throws(seed,/shader failed/)
 assert.equal(r.current,prior)
 assert.equal(events.length,1)
 prior.bound={}
 assert.throws(seed,/active scene/)
})
