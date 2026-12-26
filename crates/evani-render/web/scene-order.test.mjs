import test from 'node:test'
import assert from 'node:assert/strict'
import {ViewQueue} from './scene.mjs'

// Independent stable sorts on the current rows, with traversal order as
// the implicit last key. The integer group records each draw's identity.
const opaque=(a,b)=>a.groupOrder-b.groupOrder||a.renderOrder-b.renderOrder||
  a.material.id-b.material.id||a.materialVariant-b.materialVariant||a.z-b.z||a.id-b.id
const blend=(a,b)=>a.groupOrder-b.groupOrder||a.renderOrder-b.renderOrder||b.z-a.z||a.id-b.id
const ids=rows=>rows.map(row=>row.group)
function verify(q,solid=opaque,glass=blend){
  const expected=[q.opaque,q.transparent,q.transmissive].map((rows,i)=>
    ids(rows.slice().sort(i===0?solid:glass)))
  if(solid===opaque&&glass===blend)q.sort()
  else q.sort(solid,glass)
  assert.deepEqual([ids(q.opaque),ids(q.transparent),ids(q.transmissive)],expected)
  q.end()
}

test('sliding visibility keeps equal keys in traversal order across hash collisions and material changes',()=>{
  const q=new ViewQueue()
  const materials=Array.from({length:6},(_,id)=>({id,transparent:id>=3}))
  const nodes=Array.from({length:1024},(_,i)=>({
    id:i%97===0?i-1:i%89===0?i-1+0x100000000:i,
    renderOrder:i%13===0?1:0,isInstancedMesh:i%19===0,isSkinnedMesh:i%31===0,
  }))
  for(let frame=0;frame<38;frame++){
    q.begin()
    // Both fixed-size sliding windows and moving frustum edges. Alternate
    // visibility, material lane, camera direction and transient sort hooks.
    const count=frame<8?870:frame===29?127:900-frame%7
    for(let i=frame*2;i<frame*2+count;i++){
      const obj=nodes[i],mat=materials[(i+(frame===12?3:0))%6]
      const z=frame===18?0:Math.floor(i/7)*(frame===16?-1:1)
      const order=i%29===0?1:0
      q.push(obj,null,mat,order,z,2*i)
      if(i%53===0)q.push(obj,null,mat,order,z,2*i+1)
    }
    if(frame===7)q.unshift(nodes[2],null,materials[0],0,1,-1)
    if(frame===22)verify(q,blend,opaque)
    else verify(q)
  }
  q.begin()
  q.end()
  assert.ok(q.pool.every(row=>!row.object&&!row.geometry&&!row.material))
})

test('a changing camera reuses nearby order without relying on compact, unique object IDs',()=>{
  const q=new ViewQueue(),mat={id:1}
  const objs=Array.from({length:590},(_,id)=>({id,renderOrder:0}))
  for(let frame=0;frame<10;frame++){
    q.begin()
    for(let i=0;i<512+(frame%3);i++){
      const obj=objs[i+frame]
      obj.id=frame===3?17:frame===4?i*65536:(i+frame)*17-8000
      obj.renderOrder=frame===5?i%4:0
      q.push(obj,null,mat,0,(i+frame)%17,i)
    }
    verify(q)
  }
})

test('a failed comparison during a merge leaves every row available on the next frame',()=>{
  const q=new ViewQueue(),mat={id:1}
  let reads=0
  const trap={get id(){if(++reads===24)throw Error('interrupted merge');return 2}}
  const nodes=Array.from({length:401},(_,id)=>({id,renderOrder:0}))
  for(let frame=0;frame<4;frame++){
    q.begin()
    for(let i=0;i<(frame===0?400:401);i++){
      q.push(nodes[i],null,frame===1&&i===400?trap:mat,0,i%31,i)
    }
    if(frame===1){
      assert.throws(()=>q.sort(),/interrupted merge/)
      assert.deepEqual(ids(q.opaque),nodes.map(node=>node.id))
      verify(q)
    }else verify(q)
  }
})

test('one newly visible object does not require sorting all surviving meshes again',()=>{
  const q=new ViewQueue()
  let reads=0
  const paints=Array.from({length:7},(_,id)=>({get id(){reads++;return id}}))
  const objects=Array.from({length:2049},(_,id)=>({id,renderOrder:0}))
  let first
  for(let frame=0;frame<2;frame++){
    q.begin()
    for(const obj of objects){
      if(frame===0&&obj.id===55)continue
      q.push(obj,null,paints[obj.id%7],0,(obj.id*349)%1009,obj.id)
    }
    const expected=ids(q.opaque.slice().sort(opaque))
    reads=0
    q.sort()
    assert.deepEqual(ids(q.opaque),expected)
    if(frame===0)first=reads
    else assert.ok(reads<first/2,`initial ${first} material reads, next ${reads}`)
    q.end()
  }
})
