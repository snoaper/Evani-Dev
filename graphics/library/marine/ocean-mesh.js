// A camera-centred disc of sea in four belts, each cut into sectors. Only the
// belts and sectors inside the view are drawn, so the mesh can stay fine out
// to 600 m where a bow wave is still several pixels high.
const SPOKES=896,SECTORS=32,WIDE=SPOKES/SECTORS;
const BELTS=[14,70,420,Infinity];
export function seaMesh(){
  const radii=[];
  for(let r=.078;r<44000;r+=.078+r*(r>620?.031:.0095))radii.push(r);
  const v=new Float32Array(2+radii.length*SPOKES*2);
  radii.forEach((r,ring)=>{
    for(let k=0;k<SPOKES;k++){
      const a=k*2*Math.PI/SPOKES,n=2+(ring*SPOKES+k)*2;
      v[n]=r*Math.cos(a);v[n+1]=r*Math.sin(a);
    }
  });
  const indices=new Uint32Array(3*SPOKES+(radii.length-1)*SPOKES*6),belts=[];
  let at=0,ring=0;
  for(const outer of BELTS){
    const start=ring,first=at;
    while(ring<radii.length&&radii[ring]<outer)ring++;
    for(let s=0;s<SECTORS;s++)for(let j=start;j<ring;j++)for(let k=s*WIDE;k<(s+1)*WIDE;k++){
      const i=1+j*SPOKES+k,next=1+j*SPOKES+(k+1)%SPOKES;
      if(j===0){indices[at++]=0;indices[at++]=i;indices[at++]=next}
      else{
        indices[at++]=i-SPOKES;indices[at++]=i;indices[at++]=next;
        indices[at++]=i-SPOKES;indices[at++]=next;indices[at++]=next-SPOKES;
      }
    }
    belts.push({first,sector:(at-first)/SECTORS,inner:start?radii[start-1]:0,outer:radii[ring-1]});
  }
  return {v,i:indices,belts};
}
const TURN=2*Math.PI;
// Sectors of one belt in view, as [first, count] with wrap-around. The margin
// covers waves that carry a vertex sideways into the picture.
export function visibleSectors(belt,view,out){
  const {azimuth,spread,nearest,around}=view;
  out[0]=0;out[1]=SECTORS;
  if(belt.outer<nearest){out[1]=0;return out}
  if(around)return out;
  const reach=Math.max(belt.inner,nearest,1),wide=spread+Math.atan(view.sway/reach)+TURN/SECTORS;
  if(wide>=Math.PI)return out;
  const from=Math.floor((azimuth-wide)/TURN*SECTORS),to=Math.ceil((azimuth+wide)/TURN*SECTORS);
  out[0]=(from%SECTORS+SECTORS)%SECTORS;out[1]=Math.min(SECTORS,to-from);
  return out;
}
export function seaView(view,eye,look,half,aspect,sway=14){
  const flat=Math.hypot(look.x,look.y),side=half*aspect;
  view.azimuth=Math.atan2(look.y,look.x);
  view.sway=sway;view.spread=0;view.around=false;
  // Straight up and straight down lie on the centre line of the picture.
  if(Math.abs(look.z)>.02&&flat<half*Math.abs(look.z)*1.05)view.around=true;
  for(const y of [-half,half]){
    const ahead=flat-y*look.z;
    if(ahead<=.001)view.around=true;
    else view.spread=Math.max(view.spread,Math.atan(side/ahead));
  }
  // The lowest ray meets the sea first. Leave room for the highest crests.
  const down=-look.z+half*flat,ahead=flat+half*look.z,height=eye.z-sway;
  view.nearest=height>0&&!view.around?down>.0001?Math.max(0,height*ahead/down-sway):1e9:0;
  return view;
}
export function makeSea(buf){
  const mesh=seaMesh(),view={},range=[0,0];
  const vertices=buf(mesh.v,GPUBufferUsage.VERTEX,'Open ocean'),order=buf(mesh.i,GPUBufferUsage.INDEX,'Open ocean');
  return {draw(pass,camera,half,aspect){
    seaView(view,camera.eye,camera.look,half,aspect);
    pass.setVertexBuffer(0,vertices);pass.setIndexBuffer(order,'uint32');
    for(const belt of mesh.belts){
      visibleSectors(belt,view,range);
      const [from,count]=range,tail=Math.min(count,SECTORS-from);
      if(tail>0)pass.drawIndexed(tail*belt.sector,1,belt.first+from*belt.sector);
      if(count>tail)pass.drawIndexed((count-tail)*belt.sector,1,belt.first);
    }
  }};
}
