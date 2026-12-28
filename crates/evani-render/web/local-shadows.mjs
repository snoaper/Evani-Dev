// Evani.dev · finite lights for moving close-ups. The light grid retains
// every emitter. A fixed number of perspective depth layers resolves only
// the nearby shadows. Fade a marginal shadow as it approaches a rank tie.
export const localShadowLimit = 4
export const localShadowFloats = 4 + localShadowLimit * 24
const bounded = t => Math.max(0, Math.min(1,t))
const smooth = t => (t = bounded(t), t*t*(3-2*t))
const dot = (a,b) => a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
const sub = (a,b) => [a[0]-b[0],a[1]-b[1],a[2]-b[2]]
const scale = (v,s) => [v[0]*s,v[1]*s,v[2]*s]
const cross = (a,b) => [a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
const unit = v => scale(v,1/Math.max(1e-10,Math.hypot(...v)))

export function selectLocalShadows(grid, subject, {extent = 3.4, threshold = .009} = {}) {
    if (!(grid instanceof Float32Array) || grid.length<8 || grid.length%4 ||
        grid[7] && (grid[6] + grid[7]*4)*4 !== grid.length) throw new TypeError('Expected an Evani local light grid')
    if (subject?.length !== 3 || ![...subject].every(Number.isFinite) ||
        !(threshold>0 && extent>0 && Number.isFinite(extent+threshold))) throw new TypeError('Invalid light selection')
    const [x,z,step,w,h,offset] = grid
    const i = Math.floor((subject[0]-x)*step), j = Math.floor((subject[2]-z)*step)
    if (i<0 || j<0 || i>=w || j>=h) return []
    const range = (2 + i + j*w)*4
    const selected = []
    for (let k=grid[range];k<grid[range+1];k++) {
        const address = grid[offset*4+k], a = 4*address
        const at = grid.subarray(a,a+3), axis = grid.subarray(a+4,a+7)
        const radius = grid[a+7], reach2 = grid[a+3], half = grid[a+11]
        // The closest point is continuous even when the subject walks past
        // the end of a marquee. An average over its two actual endpoints
        // determines energy, so one long canopy cannot crowd out every bulb.
        const v = sub(at,subject)
        const proj = half>1e-4 ? dot(v,axis)/half : 0
        const shift = half>1e-4 ? Math.max(-1,Math.min(1,proj/half)) : 0
        const origin = sub(at,scale(axis,shift))
        const away = sub(subject,origin), d = Math.hypot(...away)
        if (d*d >= reach2 || d < .18+radius) continue
        const radial = 1-d*d/reach2
        const h2 = Math.max(0,dot(v,v)-proj*proj)+radius*radius
        const r = Math.sqrt(h2)
        const attenuation = half>1e-4 ?
            Math.atan2(2*half*r,h2+proj*proj-half*half)/(2*half*r) : 1/h2
        const forward = unit(away)
        const side = grid[a+15] ? smooth(dot(forward,grid.subarray(a+12,a+15))/.46) : 1
        const power = dot(grid.subarray(a+8,a+11),[.272,.64,.088])
        const score = power*attenuation*radial*radial*side*smooth((d-.18-radius)/.42)
        if (score<=threshold) continue
        const tangent = Math.max(.31,Math.min(2.24,extent/d))
        const near = Math.max(.055,Math.min(radius*.62,.195))
        const far = Math.min(d+extent*1.6,Math.sqrt(reach2)+extent)
        const effective = Math.sqrt(radius*radius+Math.min(.115,half*half*.0625))
        selected.push({address,origin,forward,near,far,tangent,radius:effective,score})
    }
    selected.sort((a,b) => b.score-a.score || a.address-b.address)
    const cut = selected[localShadowLimit]?.score ?? threshold
    return selected.slice(0,localShadowLimit).map(light => ({
        ...light, weight:smooth((light.score-cut)/(.012+.29*cut)),
    })).filter(light=>light.weight>0)
}

// Column-major clip matrix acts on p - origin, with +W along the ray,
// texture Y flipped when sampling and conventional WebGPU [0,1] depth.
export function localShadowProjection({forward:f,near,far,tangent}) {
    const up = Math.abs(f[1])>.98 ? [0,0,1] : [0,1,0]
    const r = unit(cross(f,up)), u = cross(r,f), z = far/(far-near)
    return [
        r[0]/tangent,u[0]/tangent,z*f[0],f[0],
        r[1]/tangent,u[1]/tangent,z*f[1],f[1],
        r[2]/tangent,u[2]/tangent,z*f[2],f[2],
        0,0,-near*z,0,
    ]
}

export function packLocalShadows(lights, out = new Float32Array(localShadowFloats)) {
    if (!Array.isArray(lights) || lights.length>localShadowLimit || !(out instanceof Float32Array) ||
        out.length!==localShadowFloats) throw new RangeError('Invalid shadow frame')
    out.fill(0)
    lights.forEach((lamp,i)=>{
        const start = 4+24*i
        out[i] = lamp.address
        out.set(localShadowProjection(lamp),start)
        out.set(lamp.origin,start+16)
        out.set([lamp.tangent,lamp.near,lamp.far,lamp.radius,lamp.weight],start+19)
    })
    return out
}

// 'depth' and 'compare' refer to the host's depth array and comparison
// sampler. Unselected sources, missing layers and pixels outside the cone
// receive the ordinary unoccluded Evani illumination.
export function localShadowWGSL(group,binding,{depth='shadows',compare='shadowSampler',firstLayer=0}={}) {
    if (![group,binding,firstLayer].every(n=>Number.isInteger(n)&&n>=0&&n<=65535) ||
        ![depth,compare].every(s=>typeof s==='string' && /^[a-zA-Z][a-zA-Z0-9_]*$/.test(s)))
        throw new RangeError('Invalid local shadow binding')
    return /* wgsl */ `
struct EvaniLocalCone {
    clip: mat4x4f,
    source: vec4f,
    shape: vec4f,
}
struct EvaniLocalFrame {
    address: vec4f,
    cones: array<EvaniLocalCone,4>,
}
@group(${group}) @binding(${binding}) var<uniform> evaniShadowFrame: EvaniLocalFrame;
fn evaniLocalVisibility(address:u32, p:vec3f, n:vec3f) -> f32 {
    let matchId = evaniShadowFrame.address == vec4f(f32(address));
    if (!any(matchId) || address==0u) {return 1.;}
    let i = dot(select(vec4u(0u),vec4u(0u,1u,2u,3u),matchId),vec4u(1u));
    let layer = i+${firstLayer}u;
    if(layer>=textureNumLayers(${depth})){return 1.;}
    let lamp = evaniShadowFrame.cones[i];
    let delta = p-lamp.source.xyz;
    let d = length(delta);
    let near = lamp.shape.x;
    let far = lamp.shape.y;
    if (d<=near) {return 1.;}
    let axis = lamp.clip*vec4f(delta,1.);
    if(axis.w<=near || axis.w>=far) {return 1.;}
    let dimensions = vec2i(textureDimensions(${depth}));
    let texel = 1./f32(dimensions.x);
    let footprint = axis.w*2.*lamp.source.w*texel;
    let normal = select(n,-n,dot(n,delta)>0.);
    let cosine = clamp(-dot(normal,delta)/d,0.,1.);
    let bias = .00033+footprint*(.37+1.08*(1.-cosine));
    let q = delta+(normal-.17*delta/d)*bias;
    let clip = lamp.clip*vec4f(q,1.);
    if (clip.w<=near) {return 1.;}
    let coord = clip.xyz/clip.w;
    let uv = coord.xy*vec2f(.5,-.5)+.5;
    let edge = max(abs(coord.x),abs(coord.y));
    if (edge>=.99) {return 1.;}
    let weight = lamp.shape.w*(1.-smoothstep(.76,.99,edge))*(1.-smoothstep(.76*far,far,clip.w));
    let scale = near*far/(far-near);
    // The comparison depth of a plane is linear in projected UV. Move
    // the receiver along that plane at each tap, including at glancing
    // angles. A constant depth reference creates stripes on turned cloth.
    let basis = (lamp.clip*vec4f(normal,0.)).xy*lamp.source.w;
    let slope = basis*vec2f(1.,-1.)*(2.*scale*lamp.source.w/max(.18*d,-dot(normal,q)));
    let receiverDepth = coord.z;
    let rot = mat2x2f(-.7373689,.6754903,-.6754903,-.7373689);
    var dir = vec2f(.752406,.6587);
    var spread = 0.;
    var count = 0.;
    // Estimate separation from several blockers before filtering. A
    // lamp behind the hair produces a soft shadow on the shoulder, with
    // a much narrower edge where the same lock touches the neck.
    for(var k=0;k<7;k++){
        let offset = dir*(texel*(.77+f32(k)*1.31));
        let pixel = clamp(vec2i((uv+offset)*vec2f(dimensions)),vec2i(0),dimensions-1);
        let z = textureLoad(${depth},pixel,i32(layer),0);
        let center = (vec2f(pixel)+.5)*texel-uv;
        let separation = (receiverDepth+dot(center,slope)-z)*clip.w/scale;
        if (separation>.0001) {
            spread+=min(.49,separation);
            count+=1.;
        }
        dir=rot*dir;
    }
    let radius = clamp(lamp.shape.z*spread/max(1.,count)/(2.*lamp.source.w*clip.w),texel*1.21,.021);
    var result = textureSampleCompareLevel(${depth},${compare},uv,i32(layer),receiverDepth);
    for(var k=0;k<12;k++){
        let offset = dir*(radius*sqrt((f32(k)+.59)/12.));
        result+=textureSampleCompareLevel(${depth},${compare},uv+offset,i32(layer),receiverDepth+dot(offset,slope));
        dir=rot*dir;
    }
    return mix(1.,clamp(result/13.,0.,1.),weight);
}
`
}
