export function inDistanceBand(layer,bounds,slot){
  const d2=layer.eye.distanceToSquared(bounds.center)
  const far=layer.limit+bounds.radius
  if(d2>=far*far)return false
  if(slot!==0||layer.start<=bounds.radius)return true
  const near=layer.start-bounds.radius
  return d2>=near*near
}
