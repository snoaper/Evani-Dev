import assert from 'node:assert/strict'
import test from 'node:test'
import {specializeCoverage} from './coverage.mjs'

function strip(Type=Uint16Array) {
  const array=new Type([0,1,2, 1,3,2, 4,5,6, 2,3,4, 5,7,6])
  const geometry={attributes:{position:{count:8}},index:{array,count:array.length},
    groups:[],addGroup(...p){this.groups.push(p)},drawRange:{start:0,count:Infinity}}
  return {isMesh:true,geometry,material:{id:3}}
}
const solid={id:4}

test('whole strips change material without touching their geometry',()=>{
  for(const inside of [true,false]){
    const m=strip(),original=m.material,copy=structuredClone(m.geometry.index)
    assert.equal(specializeCoverage(m,solid,()=>inside),inside?5:0)
    assert.equal(m.material,inside?solid:original)
    assert.deepEqual(m.geometry.index,copy)
    assert.deepEqual(m.geometry.groups,[])
  }
})
for(const Type of [Uint16Array,Uint32Array])test('mixed coverage retains a margin and stable winding for '+Type.name,()=>{
  const m=strip(Type),g=m.geometry,old=m.material,ids=g.index.array
  assert.equal(specializeCoverage(m,solid,i=>i!==0),2)
  assert.deepEqual(m.material,[solid,old])
  assert.equal(g.index.array,ids)
  assert.deepEqual(ids,new Type([4,5,6, 5,7,6, 0,1,2, 1,3,2, 2,3,4]))
  assert.deepEqual(g.groups,[[0,6,0],[6,9,1]])
  assert.equal(g.index.needsUpdate,true)
  assert.equal(specializeCoverage(m,solid,()=>true),0)
})
test('leave partial draws, existing groups, deformation and blending alone',()=>{
  for(const change of [m=>m.geometry.drawRange.count=3,m=>m.geometry.drawRange.start=3,
      m=>m.geometry.addGroup(0,6,0),m=>m.geometry.morphAttributes={position:[{}]},
      m=>m.material.transparent=true,m=>m.isSkinnedMesh=true,m=>m.isBatchedMesh=true]){
    const m=strip(),old=m.material
    change(m)
    assert.equal(specializeCoverage(m,solid,()=>true),0)
    assert.equal(m.material,old)
  }
})
