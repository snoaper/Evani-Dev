// Artistic profiles. Height in cm, width in mm, arch, dry fraction, sRGB, leaves per clump.
// Names are stable keys. Use your game's seed to reproduce a patch without dependencies.
const profiles = {
  pasture: [12,5,.44,.16,0x779343,8],
  mown: [4,3,.17,.02,0x5c8c39,10],
  overgrown: [34,6,.78,.22,0x7c993d,13],
  kentuckyBluegrass: [7,4,.23,.02,0x487957,9],
  perennialRyegrass: [9,4,.26,.03,0x558644,8],
  tallFescue: [20,6,.35,.07,0x507942,10],
  fineFescue: [16,2,.76,.08,0x709254,14],
  creepingBentgrass: [3,2,.22,.03,0x61983d,12],
  bermuda: [5,3,.32,.10,0x72994c,11],
  stAugustine: [10,9,.45,.06,0x698a35,7],
  zoysia: [6,3,.18,.13,0x80a153,12],
  centipede: [8,5,.4,.08,0x92ab45,9],
  bahia: [19,6,.6,.2,0x7b9344,7],
  buffalo: [12,3,.86,.32,0x879361,11],
  seashorePaspalum: [8,4,.38,.06,0x54844c,10],
  switchgrass: [118,11,.37,.12,0x8b9e54,15],
  bigBluestem: [155,12,.36,.25,0x697f61,12],
  littleBluestem: [72,5,.52,.30,0x758d81,14],
  prairieDropseed: [48,3,.98,.09,0x91a64e,26],
  blueGrama: [29,4,.69,.31,0x86955e,14],
  timothy: [77,7,.34,.15,0x80934c,10],
  orchardgrass: [93,9,.63,.08,0x6a9353,12],
  meadowFoxtail: [64,6,.51,.09,0x829f44,10],
  sweetVernal: [39,4,.66,.28,0x8e9b51,11],
  redtop: [82,6,.41,.21,0x869751,13],
  beachgrass: [74,5,.71,.37,0x9eaa68,22],
  saltmeadowCordgrass: [46,4,.93,.16,0x86a056,19],
  tuftedHairgrass: [69,3,.78,.17,0x709749,21],
  reedCanaryGrass: [131,16,.55,.06,0x829e44,11],
  reed: [225,24,.29,.28,0x809145,8],
  desertTuft: [42,4,.88,.73,0xb5ab65,27]
};
export const grassPresets = Object.freeze(Object.keys(profiles));

// Indexed double-sided ribbons with a restrained twist. Positions are Y-up in metres,
// colors are RGB floats in linear space. Use the same time for adjoining plots.
export function grassPatch(preset, seed, {
  size = 1, clumps = 144, segments = 5, x = 0, z = 0, time = 0,
  windX = .1, windZ = .04, ground = () => 0
} = {}) {
  if (!Object.hasOwn(profiles,preset)) throw new RangeError("Unknown grass preset");
  if (!Number.isInteger(seed) || !Number.isInteger(clumps) || clumps < 1 ||
      clumps > 4096 || !Number.isInteger(segments) || segments < 2 || segments > 16 ||
      ![size,x,z,time,windX,windZ].every(Number.isFinite) || size <= 0)
    throw new RangeError("Invalid grass patch options");
  const [cm,mm,bend,dry,hex,leaves] = profiles[preset];
  const n = leaves*clumps, stride = 2*segments+1;
  const position = new Float32Array(n*stride*3), color = new Float32Array(position.length);
  const uv = new Float32Array(n*stride*2), index = new Uint32Array(n*(2*segments-1)*3);
  let s = seed >>> 0, k = 0, j = 0;
  function random() {
    s = (Math.imul(s,22695477)+1) >>> 0;
    return s/4294967296;
  }
  const linear = c => ((c/255+.055)/1.055)**2.4;
  const rgb = h => [16,8,0].map(i => linear((h >>> i)&255));
  const living = rgb(hex), straw = rgb(0xd1b476);
  const side = Math.ceil(Math.sqrt(clumps));
  for (let c=0; c<clumps; c++) {
    const rows = Math.ceil(clumps / side);
    const columns = Math.min(side,clumps-Math.floor(c/side)*side);
    const cx = x + ((c%side+random())/columns-.5)*size;
    const cz = z + ((Math.floor(c/side)+random())/rows-.5)*size;
    const moisture = .5+.26*Math.sin(3*cx-5*cz)+.23*Math.sin(8*cz+11*cx);
    const angle = random()*Math.PI*2;
    const breeze = .68+.32*Math.sin(2.6*time-2*cx-1.3*cz);
    for (let blade=0; blade<leaves; blade++) {
      const a = angle+blade*2.39996323+random()*.32;
      const dx = Math.cos(a), dz = Math.sin(a);
      const r = mm*.002*random(), bx = cx+dx*r, bz = cz+dz*r;
      const by = ground(bx,bz);
      if (!Number.isFinite(by)) throw new RangeError("Ground must return a height in metres");
      const dryLeaf = random() < dry*(1.42-.84*moisture);
      const base = dryLeaf ? straw : living;
      const cut = cm <= 10;
      const length = cm*.01*(cut ? .9+.15*random() : .54+.34*moisture+.48*random());
      const width = mm*.001*(.76+.45*random());
      const arch = bend*(.23+.84*blade/leaves)*(dryLeaf ? 1.38 : 1);
      const twist = (random()-.5)*1.7;
      const tint = .82+.32*random();
      let px=bx, py=by, pz=bz;
      for (let step=0; step<=segments; step++) {
        const t = step/segments;
        if (step) {
          const m = (step-.5)/segments;
          const tilt = arch*(.3+1.87*m);
          const vx = dx*Math.sin(tilt)+m*breeze*windX, vy = Math.cos(tilt);
          const vz = dz*Math.sin(tilt)+m*breeze*windZ;
          const scale = length/(segments*Math.max(.0001,Math.hypot(vx,vy,vz)));
          px += vx*scale; py += vy*scale; pz += vz*scale;
        }
        const yaw = a+twist*t, radius = width*.5*(1-.72*t*t);
        const shade = tint*(.17+.83*Math.sqrt(t));
        if (step) {
          index[j++]=k-2; index[j++]=k-1; index[j++]=k;
          if (step<segments) { index[j++]=k; index[j++]=k-1; index[j++]=k+1; }
        }
        for (const sign of step===segments ? [0] : [-1,1]) {
          position[3*k] = px-sign*radius*Math.sin(yaw);
          position[3*k+1] = py;
          position[3*k+2] = pz+sign*radius*Math.cos(yaw);
          uv[2*k] = .5+.5*sign; uv[2*k+1]=t;
          for (let d=0; d<3; d++) color[3*k+d]=base[d]*shade;
          k++;
        }
      }
    }
  }
  return {position, color, uv, index};
}
