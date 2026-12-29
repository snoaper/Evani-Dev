// Local frame: facade runs along X, +Y up, +Z toward the street, distances in metres.
// Recesses have real returns and projecting sills. Material ids index the palette.
// Duplicate with rotations around Y for the four sides of a tower.
export function windowFacade(seed, {
  bays = 12, floors = 18, bayWidth = 3.5, storey = 3.2,
  reveal = .34, occupancy = .33, piers = 3, balconyEvery = 4
} = {}) {
  if (![seed,bays,floors,piers,balconyEvery].every(Number.isInteger) ||
      bays<1 || bays>128 || floors<1 || floors>160 || piers<1 || balconyEvery<0 ||
      ![bayWidth,storey,reveal,occupancy].every(Number.isFinite) ||
      bayWidth<1.8 || storey<2.2 || reveal<.07 || occupancy<0 || occupancy>1)
    throw new RangeError("Invalid facade dimensions or options");
  const palette = [
    {name:'cast stone',rgb:0xd3c3ab,roughness:.81},
    {name:'bronze',rgb:0x675446,roughness:.29},
    {name:'sky glass',rgb:0x567686,roughness:.11},
    {name:'shade glass',rgb:0x334856,roughness:.14},
    {name:'warm glass',rgb:0xf2bc72,roughness:.18,emission:0xf8a74d},
    {name:'balcony',rgb:0xb1aaa2,roughness:.65}
  ];
  const p=[], n=[], uv=[], indices=[], material=[];
  function quad(a,b,c,d,m) {
    const v=p.length/3, [x,y,z]=a;
    const u=[b[0]-x,b[1]-y,b[2]-z], w=[d[0]-x,d[1]-y,d[2]-z];
    const nx=u[1]*w[2]-u[2]*w[1], ny=u[2]*w[0]-u[0]*w[2], nz=u[0]*w[1]-u[1]*w[0];
    const mag=Math.hypot(nx,ny,nz);
    const width=Math.hypot(...u), height=Math.hypot(...w);
    p.push(...a,...b,...c,...d);
    uv.push(0,0,width,0,width,height,0,height);
    for (let i=0;i<4;i++) { n.push(nx/mag,ny/mag,nz/mag); material.push(m); }
    indices.push(v,v+1,v+2,v,v+2,v+3);
  }
  function trim(x0,x1,y0,y1,z0,z1,m) {
    const a=[x0,y0,z1], b=[x1,y0,z1], c=[x1,y1,z1], d=[x0,y1,z1];
    const e=[x0,y0,z0], f=[x1,y0,z0], g=[x1,y1,z0], h=[x0,y1,z0];
    quad(a,b,c,d,m); quad(e,a,d,h,m); quad(b,f,g,c,m);
    quad(d,c,g,h,m); quad(e,f,b,a,m);
  }
  const width=bays*bayWidth;
  let state=seed>>>0;
  const sample=()=>((state=(Math.imul(1103515245,state)+12345)>>>0)/4294967296);
  for (let floor=0; floor<floors; floor++) {
    const y=storey*floor, sill=y+.63, head=y+storey-.35;
    const balcony=balconyEvery>0 && floor>0 && floor%balconyEvery===0;
    for (let bay=0; bay<bays; bay++) {
      const left=bay*bayWidth-width/2, right=left+bayWidth;
      const major=bay%piers===0, a=left+(major?.28:.13), b=right-.09;
      const pane=sample()<occupancy?4:sample()<.58?2:3;
      const column=(a+b)/2;
      trim(left,a,y,y+storey,-reveal,major?.18:.02,0);
      trim(b,right,y,y+storey,-reveal,.01,1);
      trim(a,b,y,sill,-reveal,.04,0);
      trim(a,b,head,y+storey,-reveal,0,0);
      quad([a,sill,-reveal],[b,sill,-reveal],[b,head,-reveal],[a,head,-reveal],pane);
      trim(column-.027,column+.027,sill,head,-reveal,-reveal+.055,1);
      trim(a,b,sill-.06,sill,.04,.13,1);
      if (balcony) {
        trim(left,right,y,y+.16,.04,1.34,5);
        trim(left,right,y+1.15,y+1.21,1.27,1.34,1);
        for (let i=0;i<7;i++) {
          const t=left+(i+.5)*bayWidth/7;
          trim(t-.018,t+.018,y+.16,y+1.15,1.28,1.32,1);
        }
      }
    }
  }
  trim(-width/2,width/2,floors*storey,floors*storey+.33,-reveal,.32,0);
  return {position:new Float32Array(p), normal:new Float32Array(n), uv:new Float32Array(uv),
          index:new Uint32Array(indices), material:new Uint8Array(material), palette};
}
