// Standing fires. A layer of the city lists its fires here and the air renderer
// draws flame, smoke and embers for them. Plain data without imports, so the
// layers stay usable in tests, in the film and in the standalone scenes.
export const hearths=new Set()

// owner: the group the fire belongs to. A fire goes out with its group.
// size: flame height in metres. fuel: 0 dry wood, 1 oil and rubber.
// power: 1 burning, 0 only smouldering. smoke: thickness of the plume.
export function hearth(owner,spec){
 const h={x:0,y:0,z:0,size:1,fuel:0,power:1,smoke:1,rise:9,phase:0,seen:false,...spec,owner}
 hearths.add(h)
 return h
}

export function burning(h){
 if(!h.owner)return true
 let o=h.owner,shown=true
 while(o){shown&&=o.visible;if(!o.parent)break;o=o.parent}
 if(o.isScene){h.seen=true;return shown}
 // The group has left the world for good.
 if(h.seen)hearths.delete(h)
 return false
}
