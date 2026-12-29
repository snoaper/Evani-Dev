// The shapes of smoke, spray and flame, worked out once while a battle loads.
// Every layer is a small cloud seen from the front with the light it receives
// from six sides, so the same picture serves the sun, a searchlight or a fire.
struct Cloud{
    form:vec4f,     // radius, width of the edge, billow, turbulence
    grain:vec4f,    // noise frequency, vertical stretch, extinction, family
    seed:vec4f
}
const GRID=64u;
const STEPS=80;
@group(0) @binding(0) var<uniform> cloud:Cloud;
@group(0) @binding(1) var field:texture_3d<f32>;
@group(0) @binding(2) var tile:sampler;
@group(0) @binding(3) var<storage,read_write> depth:array<vec2f>;   // three axes of GRID cubed
@group(0) @binding(4) var acrossOut:texture_storage_3d<rgba16float,write>;
@group(0) @binding(5) var alongOut:texture_storage_3d<rgba16float,write>;
@group(0) @binding(6) var across:texture_3d<f32>;
@group(0) @binding(7) var along:texture_3d<f32>;
@group(0) @binding(8) var smoothly:sampler;
@group(0) @binding(9) var lightOut:texture_storage_2d<rgba8unorm,write>;
@group(0) @binding(10) var bodyOut:texture_storage_2d<rgba8unorm,write>;
@group(0) @binding(11) var lightIn:texture_2d<f32>;
@group(0) @binding(12) var bodyIn:texture_2d<f32>;
@group(0) @binding(13) var fieldOut:texture_storage_3d<rgba8unorm,write>;

fn scramble(a:vec3u)->vec3u{
    var v=a*1664525u+1013904223u;
    v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
    v^=v>>vec3u(16u);
    v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
    return v;
}
fn lattice(p:vec3i,period:i32,salt:u32)->vec3f{
    let q=vec3u(((p%period)+period)%period);
    return vec3f(scramble(q+vec3u(salt,salt*7u,salt*13u)))/4294967295.;
}
fn gradientNoise(uv:vec3f,period:i32,salt:u32)->f32{
    let p=uv*f32(period);
    let cell=vec3i(floor(p));
    let f=fract(p);
    let s=f*f*f*(f*(f*6.-15.)+10.);
    var sum=0.;
    for(var c=0;c<8;c++){
        let q=vec3i(c&1,(c>>1u)&1,c>>2u);
        let g=normalize(lattice(cell+q,period,salt)*2.-1.+vec3f(1e-4));
        let w=mix(1.-s,s,vec3f(q));
        sum+=dot(g,f-vec3f(q))*w.x*w.y*w.z;
    }
    return sum;
}
// High at the middle of each cell and creased between them, like a billow.
fn cells(uv:vec3f,period:i32,salt:u32)->f32{
    let p=uv*f32(period);
    let cell=vec3i(floor(p));
    let f=fract(p);
    var near=2.;
    for(var i=0;i<27;i++){
        let q=vec3i(i%3,(i/3)%3,i/9)-1;
        let d=vec3f(q)+lattice(cell+q,period,salt)-f;
        near=min(near,dot(d,d));
    }
    return clamp(1.-sqrt(near),0.,1.);
}
@compute @workgroup_size(4,4,4) fn seedField(@builtin(global_invocation_id) id:vec3u){
    let uv=(vec3f(id)+.5)/vec3f(textureDimensions(fieldOut));
    let turbulence=.62*gradientNoise(uv,4,3u)+.3*gradientNoise(uv,8,11u)+.16*gradientNoise(uv,16,29u);
    textureStore(fieldOut,id,vec4f(.5+turbulence,cells(uv,4,41u),cells(uv,8,53u),cells(uv,16,71u)));
}

fn density(p:vec3f)->f32{
    let q=p*vec3f(1.,1./cloud.grain.y,1.)*cloud.grain.x*.25+cloud.seed.xyz;
    let a=textureSampleLevel(field,tile,q,0.);
    let b=textureSampleLevel(field,tile,q.yzx*2.71+a.r*.07,0.);
    let billow=.58*(a.g-.46)+.29*(a.b-.46)+.13*(a.a-.46)+.13*(b.g-.46)+.07*(b.b-.46);
    let storm=(a.r-.5)+.46*(b.r-.5);
    let ragged=billow*cloud.form.z+storm*cloud.form.w;
    let kind=cloud.grain.w;
    if(kind<.5){
        // A rolling ball of smoke. The base is flatter than the crown.
        let r=length(p*vec3f(1.,select(1.14,1.,p.y>0.),1.));
        return smoothstep(0.,cloud.form.y,cloud.form.x-r+ragged);
    }
    if(kind<1.5){
        // Torn haze. Holes run right through it.
        let r=length(p);
        let holes=smoothstep(.36,.66,a.r+.42*(b.r-.5)+.2*(b.g-.5));
        return smoothstep(0.,cloud.form.y,cloud.form.x-r+ragged)*holes;
    }
    if(kind<2.5){
        // A column of thrown water: narrow foot, spikes at the head.
        let h=p.y*.5+.5;
        let wide=mix(.2,cloud.form.x,smoothstep(.05,.8,h));
        let crown=smoothstep(.97,.52,h+.55*(a.g-.5)+.3*(b.g-.5));
        return smoothstep(0.,cloud.form.y,wide-length(p.xz)+ragged*(.35+h))*crown*smoothstep(.0,.05,h);
    }
    // Tongues of flame that part towards the tip.
    let h=p.y*.5+.5;
    let wide=cloud.form.x*(1.-.72*h*h)*smoothstep(-.08,.16,h);
    return smoothstep(0.,cloud.form.y,wide-length(p.xz)+ragged*(.3+1.25*h))*smoothstep(1.,.78,h);
}
fn slot(axis:u32,line:vec2u,n:u32)->u32{return n+GRID*(line.x+GRID*(line.y+GRID*axis));}
@compute @workgroup_size(8,8) fn sweep(@builtin(global_invocation_id) id:vec3u){
    var mass:array<f32,64>;
    var total=0.;
    let line=(vec2f(id.xy)+.5)*(2./f32(GRID))-1.;
    for(var n=0u;n<GRID;n++){
        let t=(f32(n)+.5)*(2./f32(GRID))-1.;
        var p=vec3f(t,line);
        if(id.z==1u){p=vec3f(line.x,t,line.y);}
        if(id.z==2u){p=vec3f(line,t);}
        mass[n]=density(p)*(2./f32(GRID));
        total+=mass[n];
    }
    var behind=0.;
    for(var n=0u;n<GRID;n++){
        behind+=mass[n]*.5;
        depth[slot(id.z,id.xy,n)]=vec2f(total-behind,behind);
        behind+=mass[n]*.5;
    }
}
// One bounce and a broad glow for the light that scatters many times.
fn reaches(d:vec2f)->vec2f{return .64*exp(-d*cloud.grain.z)+.36*exp(-d*cloud.grain.z*.2);}
@compute @workgroup_size(4,4,4) fn gather(@builtin(global_invocation_id) id:vec3u){
    let x=reaches(depth[slot(0u,id.yz,id.x)]);
    let y=reaches(depth[slot(1u,id.xz,id.y)]);
    let z=reaches(depth[slot(2u,id.xy,id.z)]);
    textureStore(acrossOut,id,vec4f(x.x,y.x,x.y,y.y));
    textureStore(alongOut,id,vec4f(z,0.,0.));
}
@compute @workgroup_size(8,8) fn flatten(@builtin(global_invocation_id) id:vec3u){
    let size=vec2f(textureDimensions(lightOut));
    let uv=(vec2f(id.xy)+.5)/size;
    let xy=vec2f(uv.x*2.-1.,1.-uv.y*2.);
    var clear=1.;
    var light=vec4f(0.);
    var ends=vec2f(0.);
    var relief=0.;
    for(var i=0;i<STEPS;i++){
        let z=1.-(f32(i)+.5)*(2./f32(STEPS));
        let mass=density(vec3f(xy,z));
        if(mass<.002){continue;}
        let caught=clear*(1.-exp(-mass*cloud.grain.z*1.35*(2./f32(STEPS))));
        let at=vec3f(xy,z)*.5+.5;
        light+=caught*textureSampleLevel(across,smoothly,at,0.);
        ends+=caught*textureSampleLevel(along,smoothly,at,0.).xy;
        relief+=caught*(z*.5+.5);
        clear-=caught;
    }
    let alpha=1.-clear;
    let even=1./max(alpha,.003);
    let rim=smoothstep(.0,.02,alpha);
    textureStore(lightOut,id.xy,mix(vec4f(.8),light*even,rim));
    textureStore(bodyOut,id.xy,vec4f(mix(vec2f(.8),ends*even,rim),alpha,mix(.5,relief*even,rim)));
}
// Weigh colour by coverage so the empty border never bleeds into the rim.
@compute @workgroup_size(8,8) fn shrink(@builtin(global_invocation_id) id:vec3u){
    if(any(id.xy>=textureDimensions(lightOut))){return;}
    var light=vec4f(0.);
    var body=vec4f(0.);
    var sum=0.;
    for(var i=0u;i<4u;i++){
        let at=vec2i(id.xy*2u+vec2u(i&1u,i>>1u));
        let b=textureLoad(bodyIn,at,0);
        let w=b.z+.004;
        light+=w*textureLoad(lightIn,at,0);
        body+=vec4f(w*b.xy,b.z,w*b.w);
        sum+=w;
    }
    textureStore(lightOut,id.xy,light/sum);
    textureStore(bodyOut,id.xy,vec4f(body.xy/sum,body.z*.25,body.w/sum));
}
