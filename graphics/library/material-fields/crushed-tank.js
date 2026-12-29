// Bend only the struck actor's chassis. Its neighbours and the next
// round still share the unmodified stock geometry. A broken turret
// socket slips sideways as the middle of the hull folds between tracks.
export function crushedTank(model){
 const hull=model.children.find(m=>m.isMesh)
 const turret=model.turret,home=turret.position.clone(),tilt=turret.rotation.clone()
 const mount=model.elevation?.clone()
 const original=hull.geometry,bent=original.clone()
 const src=original.attributes.position,dst=bent.attributes.position
 const side=Math.sin(turret.rotation.y)<0?-1:1
 let done=false
 hull.geometry=bent
 function settle(age){
   if(done)return
   const f=Math.min(1,age/.151),load=f*(2-f)
   for(let i=0;i<dst.count;i++){
     const x=src.getX(i),y=src.getY(i),z=src.getZ(i)
     const fold=Math.max(0,1-Math.abs(z-.23*x)*.28)
     const crease=(.37+.39*fold)*load
     dst.setXYZ(i,x*(1+.11*crease),y*(1-crease)+(.21-.52*fold)*load,z*(1+.16*crease))
   }
   dst.needsUpdate=true
   turret.position.set(home.x+side*.79*load,home.y-1.42*load,home.z+.36*load)
   turret.rotation.set(tilt.x-.12*load,tilt.y+side*.51*load,tilt.z-side*.37*load,'YXZ')
   if(model.elevation)model.elevation.x=-.14*load
   if(f===1){
     done=true
     bent.computeVertexNormals();bent.computeBoundingSphere()
   }
 }
 function restore(){
   hull.geometry=original;bent.dispose()
   turret.position.copy(home);turret.rotation.copy(tilt)
   if(mount)model.elevation.copy(mount)
 }
 return {settle,restore}
}
