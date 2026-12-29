import test from 'node:test'
import assert from 'node:assert/strict'
import {MatrixFrames} from './matrix-frames.mjs'
import {Object3D,InstancedMesh} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'

function setup(){
 const calls=[],poses=[],released=[]
 const root=new Object3D(),group=new Object3D(),mesh=new InstancedMesh(new BoxGeometry(),{},4)
 mesh.sampleMatrices=true
 group.add(mesh)
 root.add(group)
 const streams={displayMatrices(a,b){poses.push([a,b])},clearMatrices(){poses.length=0}}
 const surface={streams,flush(){calls.push('flush')}}
 const motion={
  ready:async()=>true,
  warm(m,n){calls.push(['warm',m,n]);return true},
  begin(t){calls.push(t);return true},
  mix(m,a,b,serial,n,previous){calls.push({m,a:a?.slice(),b:b.slice(),serial,n,previous});return m},
  end(){calls.push('end')},release(m){released.push(m)},dispose(){calls.push('dispose')}
 }
 const frames=new MatrixFrames(surface,motion)
 return {frames,root,group,mesh,motion,calls,poses,released}
}
function move(mesh,x){
 mesh.instanceMatrix.array[12]=x
 mesh.instanceMatrix.needsUpdate=true
}

test('the first dispatch is prepared offscreen and one pair serves repeated display views',async()=>{
 const {frames,root,mesh,calls,poses,released}=setup()
 await frames.prepare(root)
 assert.deepEqual(calls[0],['warm',mesh,4])
 assert.equal(calls[2].previous,0)
 assert.equal(calls.at(-1),'flush')
 assert.equal(poses.length,0)
 frames.capture()
 move(mesh,1)
 frames.apply(.25)
 const first=calls.at(-2)
 assert.equal(first.a[12],0)
 assert.equal(first.b[12],1)
 assert.equal(poses[0][0],mesh.instanceMatrix)
 frames.restore()
 assert.equal(poses.length,0)
 frames.apply(.75)
 assert.equal(calls.at(-2).serial,first.serial)
 assert.equal(mesh.instanceMatrix.array[12],1)
 frames.restore()
 frames.capture()
 move(mesh,2)
 mesh.count=3
 frames.apply(.5)
 const next=calls.at(-2)
 assert.equal(next.serial,first.serial+1)
 assert.equal(next.a[12],1)
 assert.equal(next.b[12],2)
 assert.equal(next.n,3)
 assert.equal(next.previous,4)
 frames.restore()
 frames.capture()
 move(mesh,3)
 mesh.count=4
 frames.apply(.5)
 assert.equal(calls.at(-2).previous,3)
 frames.dispose()
 assert.deepEqual(released,[mesh])
 assert.equal(calls.at(-1),'dispose')
 assert.equal(poses.length,0)
})

test('matrix history expires on hidden subtrees, dropped frames, external edits and source changes',async()=>{
 const {frames,root,mesh,group,calls,poses}=setup()
 await frames.prepare(root)
 function tick(x) {frames.capture();move(mesh,x)}
 function display(){
  frames.apply(.5)
  assert.equal(poses.length,1)
  frames.restore()
  return calls.at(-2).serial
 }
 tick(1)
 let serial=display()
 tick(2)
 tick(3)
 assert.ok(display()>serial+1)
 group.visible=false
 tick(4)
 group.visible=true
 frames.apply(.75)
 assert.equal(poses.length,0)
 serial=calls.filter(c=>c?.serial).at(-1).serial
 tick(5)
 let next=display()
 assert.ok(next>serial+1)
 move(mesh,6)
 tick(7)
 serial=display()
 assert.ok(serial>next+1)
 mesh.instanceMatrix.array=mesh.instanceMatrix.array.slice()
 tick(8)
 assert.ok(display()>serial+1)
 group.remove(mesh)
 tick(9)
 frames.apply(.5)
 assert.equal(poses.length,0)
})

test('static, unmarked and visibility-compacted matrices never dispatch',async()=>{
 const {frames,root,mesh,calls,poses}=setup()
 mesh.sampleMatrices=false
 await frames.prepare(root)
 mesh.sampleMatrices=true
 mesh.gpuInstances=true
 await frames.prepare(root)
 assert.equal(calls.length,0)
 mesh.gpuInstances=false
 await frames.prepare(root)
 frames.capture()
 frames.apply(.5)
 assert.equal(poses.length,0)
})

test('new scene preparation cancels an outstanding compile and errors still close the compute pass',async()=>{
 const {frames,root,mesh,motion,calls}=setup()
 let resolve
 motion.ready=()=>new Promise(done=>{resolve=done})
 const work=frames.prepare(root)
 await frames.prepare(new Object3D())
 resolve(true)
 await work
 assert.equal(calls.length,0)
 motion.ready=async()=>true
 await frames.prepare(root)
 frames.capture()
 move(mesh,4)
 motion.mix=()=>{throw Error('device lost')}
 assert.throws(()=>frames.apply(.25),/device lost/)
 assert.equal(calls.at(-1),'end')
})
