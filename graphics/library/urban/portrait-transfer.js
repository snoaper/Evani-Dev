import * as T from 'three'

// Only scalar casting and costume data go to the tailor. A moving person's
// route contains functions, neighbours and a reference back to that person.
export function portraitSubject(person){
  const subject={}
  for(const [key,value] of Object.entries(person)){
    if(value==null||['number','string','boolean'].includes(typeof value))subject[key]=value
  }
  return subject
}

// Keep the indexed geometry, expression state and joints in their original
// typed arrays. Transfer each backing store once, including any shared views.
export function portraitPacket(model){
  const {geometry,normal,binding,style,expression}=model
  const attributes={}
  for(const [key,{array,itemSize,normalized,usage}] of Object.entries(geometry.attributes))
    attributes[key]={array,itemSize,normalized,usage}
  const packet={attributes,index:geometry.index.array,normal,binding,style,expression}
  const buffers=new Set(),seen=new Set()
  function collect(value){
    if(!value||typeof value!=='object'||seen.has(value))return
    if(ArrayBuffer.isView(value)){ buffers.add(value.buffer);return }
    seen.add(value)
    for(const part of Object.values(value))collect(part)
  }
  collect(packet)
  return {packet,transfer:[...buffers]}
}

export function restorePortrait({attributes,index,normal,binding,style,expression}){
  const geometry=new T.BufferGeometry()
  for(const [key,{array,itemSize,normalized,usage}] of Object.entries(attributes))
    geometry.setAttribute(key,new T.BufferAttribute(array,itemSize,normalized).setUsage(usage))
  geometry.setIndex(new T.BufferAttribute(index,1))
  geometry.boundingSphere=new T.Sphere(new T.Vector3(0,1,0),1.28)
  return {level:0,geometry,normal,binding,style,expression,rest:attributes.rest.array}
}
