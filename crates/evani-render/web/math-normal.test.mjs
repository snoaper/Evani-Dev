import test from 'node:test'
import assert from 'node:assert/strict'
import {Matrix3,Matrix4} from './math.mjs'

test('normal matrices retain inverse transpose for shear, reflection and nonuniform scales',()=>{
 let seed=421
 const next=()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296-.5)*8
 const result=new Matrix3(),input=new Matrix4()
 for(let n=0;n<1024;n++){
  input.fromArray(Array.from({length:16},next))
  const saved=input.toArray(),linear=new Matrix3().setFromMatrix4(input)
  const inverse=linear.clone().invert()
  assert.equal(result.getNormalMatrix(input),result)
  assert.deepEqual(result.elements,inverse.transpose().elements)
  assert.deepEqual(input.elements,saved)
  // The transformed normals and tangents must keep their dot products.
  const product=linear.transpose().multiply(result).elements
  for(let j=0;j<9;j++)assert.ok(Math.abs(product[j]-(j%4===0?1:0))<1e-10)
 }
})

test('singular matrices clear prior results, including with caller-supplied storage',()=>{
 const zero=new Matrix4().set(1,2,3,7,2,4,6,9,0,0,0,5,0,0,0,1)
 for(const elements of [new Matrix3().elements,new Float32Array(9)]){
  const out=new Matrix3()
  out.elements=elements
  out.getNormalMatrix(new Matrix4())
  assert.equal(out.getNormalMatrix(zero).elements,elements)
  assert.deepEqual([...elements],Array(9).fill(0))
  const rounded=new Matrix4().set(1,1,1,0,1,1+1e-9,1,0,0,0,1,0,0,0,0,1)
  const expected=new Matrix3()
  expected.elements=elements.slice()
  expected.setFromMatrix4(rounded).invert().transpose()
  assert.deepEqual(out.getNormalMatrix(rounded).elements,expected.elements)
 }
})
