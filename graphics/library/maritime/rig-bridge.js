// Searchlight head, stand and glass. Yaw is in radians and z marks the deck.
import {iron,steel,glass} from './rig-linework.js'
export function searchPod(b,x,y,z,yaw=0,r=.44) {
  const point = t => [x+r*t*Math.cos(yaw),y+r*t*Math.sin(yaw),z+1.85*r]
  b.rod([x,y,z],point(0),r*.42,steel,r*.23,8)
  b.rod(point(-.9),point(.75),r*.69,iron,r,14)
  b.rod(point(.75),point(.8),r*.92,glass,r*.92,14)
}
