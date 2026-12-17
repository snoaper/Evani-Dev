// Cinematic Realism, in metres. Only colour, relief and specular response
// live here. Silhouettes, architecture, animated objects and sky geometry
// are generated in Rust. This module also compiles in the shadow pipeline.
fn vd_hash(p: vec2<f32>) -> f32 {
    let v = fract(vec3<f32>(p.xyx)*vec3<f32>(0.1031,0.1030,0.0973));
    let q = v + dot(v, v.yzx + 33.33);
    return fract((q.x+q.y)*q.z);
}
fn vd_noise(p:vec2<f32>)->f32{
    let id=floor(p);
    let b=fract(p);
    let t=b*b*(3.0-2.0*b);
    return mix(mix(vd_hash(id),vd_hash(id+vec2<f32>(1.0,0.0)),t.x),
               mix(vd_hash(id+vec2<f32>(0.0,1.0)),vd_hash(id+1.0),t.x),t.y);
}
fn vd_octaves(uv:vec2<f32>)->f32{
    let r=mat2x2<f32>(1.61,1.34,-1.34,1.61);
    let a=r*uv+19.2;
    let b=r*a-3.0;
    let c=r*b+11.8;
    return vd_noise(uv)*0.51+vd_noise(a)*0.265+vd_noise(b)*0.14+vd_noise(c)*0.085;
}
// Static spherical daylight. Distances in this cloud profile are kilometres.
// Integrate finite optical depth in a layered noise field. Sunward probes
// darken the underside and let thin edges transmit warmer backlight.
fn vd_lattice(k:vec3<i32>) -> f32 {
    let a=bitcast<vec3<u32>>(k)*vec3<u32>(1597334677u,3812015801u,2798796415u);
    let b=a.x^a.y^a.z;
    let c=(b^(b>>16u))*2246822519u;
    return f32((c^(c>>13u))>>8u)*(1.0/16777216.0);
}
fn vd_moisture(p:vec3<f32>) -> f32 {
    let q=vec3<i32>(floor(p));
    let f=fract(p);
    let w=f*f*(3.0-2.0*f);
    let i=vec3<i32>(1,0,0);
    let j=vec3<i32>(0,1,0);
    let k=vec3<i32>(0,0,1);
    let low=mix(mix(vd_lattice(q),vd_lattice(q+i),w.x),mix(vd_lattice(q+j),vd_lattice(q+j+i),w.x),w.y);
    let top=mix(mix(vd_lattice(q+k),vd_lattice(q+k+i),w.x),mix(vd_lattice(q+k+j),vd_lattice(q+k+j+i),w.x),w.y);
    return mix(low,top,w.z);
}
fn vd_cumulus(p:vec3<f32>,amount:f32) -> f32 {
    let f=(p.y-0.55)/0.76;
    let a=p*vec3<f32>(1.07,1.37,1.07)+vec3<f32>(170.5,3.16,101.75);
    let field=0.58*vd_moisture(a)+0.28*vd_moisture(a*2.64+vec3<f32>(4.4,0.,8.1))
        +0.14*vd_moisture(a*7.9+vec3<f32>(7.,0.,0.));
    let threshold=0.571+0.14*f*f+(1.0-amount)*0.156;
    return smoothstep(threshold,threshold+0.143,field)*smoothstep(0.0,0.125,f)*(1.0-smoothstep(0.722,1.0,f));
}
fn vd_sky(r:vec3<f32>)->vec3<f32>{
    let s=normalize(vec3<f32>(-0.40,0.146,-0.90));
    let h=max(r.y,0.0);
    let dist=length(s-r);
    let forward=exp(-3.3*dist);
    let rayleigh=1.0-exp(-h*7.9);
    let horizon=vec3<f32>(0.883,0.877,0.871);
    let clear=mix(horizon,vec3<f32>(0.075,0.264,0.577),rayleigh)
        +vec3<f32>(0.92,0.528,0.215)*forward;
    var sky=clear;
    let cloud=kit_data[3].x;
    if(h>0.001 && cloud>0.001) {
        let dh=0.76/52.0;
        // Intersect a curved cloud shell. A fixed near-horizontal
        // direction otherwise repeats one sample along every horizon ray.
        let y=sqrt(h*h+0.0059);
        let jitter=0.16+0.68*vd_hash(floor(r.xz*3119.+r.y*1849.));
        let step_len=dh/y;
        var through=1.0;
        var cloud_light=vec3<f32>(0.);
        for (var i=0u;i<52u;i++){
            let height=0.55+dh*(jitter+f32(i));
            let w=height/y;
            let p=vec3<f32>(w*r.x,height,w*r.z);
            let density=vd_cumulus(p,cloud);
            if(density<0.003){continue;}
            let shadow=vd_cumulus(p+0.134*s,cloud)+0.60*vd_cumulus(p+0.29*s,cloud);
            let sun=exp(-1.32*shadow);
            let ambient=vec3<f32>(.090,.136,.227)+vec3<f32>(.247,.273,.32)*(height-.55);
            let direct=vec3<f32>(1.29,1.103,.94)*sun*(.95+.78*forward);
            let extinction=1.0-exp(-density*3.7*step_len);
            let atmo=1.0-exp(-0.027*w);
            cloud_light+=through*extinction*mix(ambient+direct,clear,atmo);
            through*=1.0-extinction;
            if(through<0.014){break;}
        }
        sky=mix(clear,cloud_light+through*clear,smoothstep(0.025,0.147,h));
    }
    let dir=normalize(r.xy-s.xy+vec2<f32>(0.00001));
    let cross_light=abs(dir.x*dir.y);
    let diagonal=abs(dir.x*dir.x-dir.y*dir.y);
    let diffraction=exp(-min(cross_light*1.54,diagonal)*dist*980.0)*exp(-dist*26.0);
    let corona=0.34*exp(-dist*10.0)+0.85*exp(-dist*44.0)+4.65*exp(-dist*187.0);
    let disc=11.4*(1.0-smoothstep(0.0045,0.008,dist));
    return max(vec3<f32>(0.0),sky+(corona+2.35*diffraction)*vec3<f32>(1.18,0.664,0.215)*kit_data[3].y+disc*vec3<f32>(1.,0.836,0.63));
}
fn vd_sample(uv:vec2<f32>,lod:f32)->vec4<f32>{
    return textureSampleLevel(kit_macro,kit_wrap,uv,0u,lod);
}
fn vd_channel(v:vec4<f32>,material:u32)->f32{
    if(material==2u || material==4u){return (v.g-0.389)*1.62;}
    if(material==6u || material==7u){return (v.b-0.351)*1.27;}
    if(material==0u || material==1u){return (v.a-0.46)*1.93;}
    return (v.r-0.296)*4.41;
}
// Filter the height signal in the same footprint as the albedo, then
// perturb in the projection basis. The four channels are independent
// CC0 scanned surfaces. A second rotated frequency breaks tiling.
// Three projected height fields in world metres. Blend their gradients
// before applying the normal, including on oblique and vertical limestone.
fn vd_stone_axis(uv:vec2<f32>,lod:f32)->vec3<f32>{
    let d=min(0.06,exp2(lod)*0.0009765625);
    let g=vd_sample(uv,lod).r;
    let u=vd_sample(uv+vec2<f32>(d,0.),lod).r;
    let v=vd_sample(uv+vec2<f32>(0.,d),lod).r;
    return vec3<f32>((g-0.296)*4.41,(u-g)*3.54,(v-g)*3.54);
}
// Value and analytic gradient of a folded joint. The partials stay
// in the two geological axes, independent of screen-space derivatives.
fn vd_joint(uv:vec2<f32>)->vec3<f32>{
    let id=floor(uv);
    let r=fract(uv);
    let w=r*r*(3.-2.*r);
    let a=vd_hash(id);
    let b=vd_hash(id+vec2<f32>(1.,0.));
    let c=vd_hash(id+vec2<f32>(0.,1.));
    let d=vd_hash(id+1.);
    let e=d-b-c+a;
    let h=a+(b-a)*w.x+(c-a+e*w.x)*w.y-.48;
    let grad=6.*r*(1.-r)*(vec2<f32>(b-a,c-a)+e*w.yx);
    return vec3<f32>(grad*clamp(h*31.,-1.,1.),abs(h));
}
// Across the pass, vertical shears interrupt shallower diagonal beds.
// Broader cuts survive in the mountains when small flakes fall below a pixel.
fn vd_scarp(p:vec3<f32>,dist:f32,normal:ptr<function,vec3<f32>>,amount:f32)->f32{
    let span=1.-smoothstep(27.,108.,dist);
    let a=vec3<f32>(.72,-.25,.64);
    let b=vec3<f32>(-.22,1.,.31);
    let c=vec3<f32>(-.67,.18,.72);
    let uv=vec3<f32>(dot(a,p),dot(b,p),dot(c,p));
    let broad=vd_joint(uv.xz*.36+uv.y*vec2<f32>(.057,.128));
    let bed=vd_joint(uv.zy*vec2<f32>(.32,.78)+.24*broad.z);
    let flake=vd_joint(uv.xy*vec2<f32>(1.84,3.8)+.53*bed.z);
    let g=(a*broad.x+c*broad.y)*.65+(c*bed.x*.41+b*bed.y)*.72+
        (a*flake.x*.5+b*flake.y)*(.43*span);
    let m=*normal;
    *normal=normalize(m-amount*(g-m*dot(m,g)));
    let split=1.-smoothstep(.004,.058,min(broad.z,bed.z));
    let seam=1.-smoothstep(.007,.039,flake.z);
    return 1.+amount*(.42*(broad.z+bed.z-.34)-.36*split-.23*seam*span);
}
fn vd_mineral(p:vec3<f32>,n:vec3<f32>,dist:f32,normal:ptr<function,vec3<f32>>)->f32{
    let q=p*0.39;
    let k=abs(n)*abs(n);
    let w=k*k/max(dot(k,k),0.00001);
    let lod=clamp(log2(max(1.,dist*0.392)),0.,7.);
    let x=vd_stone_axis(q.zy,lod);
    let y=vd_stone_axis(q.xz,lod);
    let z=vd_stone_axis(q.xy,lod);
    let dv=w.x*vec3<f32>(0.,x.z,x.y)+w.y*vec3<f32>(y.y,0.,y.z)+w.z*vec3<f32>(z.y,z.z,0.);
    *normal=normalize(n-(dv-dot(n,dv)*n)*(1.0-smoothstep(30.,148.,dist)));
    let grain=dot(w,vec3<f32>(x.x,y.x,z.x));
    let weather=vd_moisture(p*0.88);
    let bedding=vd_noise(vec2<f32>((p.x+p.z)*0.23,(p.y+p.z*0.22)*1.32+weather*0.44));
    return clamp(0.77*grain+0.14*(weather-0.5)+0.089*(bedding-0.5),-0.255,0.48);
}
fn vd_sward(p:vec3<f32>,n:vec3<f32>,dist:f32,bump:f32,detail:f32)->vec3<f32>{
    let field=kit_data[10];
    let uv=(p.xz+kit_data[2].zw-field.xy)*field.zw;
    let broad=vd_octaves(p.xz*0.045+p.y*0.032);
    let turf=vd_noise(p.xz*0.9+1.23*broad);
    let grain=vd_noise(p.xz*27.3);
    let moss=vd_octaves(p.xz*3.1+vec2<f32>(p.y*0.73,turf*0.47));
    var trail=4.;
    var wet=0.0;
    var habitat=broad;
    var field_warmth=turf;
    if(all(uv>vec2<f32>(0.0))&&all(uv<vec2<f32>(1.0))){
        let world=textureSampleLevel(kit_macro,kit_wrap,uv,1u,0.);
        trail=4.*(world.r-0.5);
        wet=world.g;
        habitat=world.b;
        field_warmth=world.a;
    }
    let worn=trail+0.32*(moss-0.5)+0.154*(detail-0.5)+0.095*(grain-0.5)+0.16*bump;
    let dirt=1.0-smoothstep(-0.23,0.28,worn);
    let shoulder=1.0-smoothstep(-0.03,0.85,worn);
    let uplift=smoothstep(22.0,61.0,p.y);
    let screeline=n.y-0.31*uplift+0.28*(moss-0.5)+bump*0.16+0.25*(broad-.5);
    let shelf=smoothstep(0.531,0.854,screeline);
    let shade=smoothstep(0.16,0.76,habitat*0.47+broad*0.32+0.21*turf+moss*0.145-0.07);
    let yellow=smoothstep(0.43,0.805,field_warmth*0.27+turf*0.21+broad*0.52+0.16*(moss-0.5));
    let sage=mix(vec3<f32>(0.24,0.42,0.38),vec3<f32>(0.89,1.14,0.67),shade);
    let summer=mix(sage,vec3<f32>(1.78,1.37,1.06),yellow);
    let tuft=mix(summer,vec3<f32>(0.65,0.53,0.69),shoulder*0.48);
    let path_dry=mix(vec3<f32>(0.88,0.63,0.77),vec3<f32>(1.77,1.29,1.52),smoothstep(0.13,0.91,0.68*turf+0.32*detail));
    let tread=1.-0.16*(1.0-smoothstep(0.02,0.42,abs(trail+0.50)));
    let age=mix(tuft,path_dry*tread,dirt);
    // Folded strata rather than a single colour selected per triangle.
    // The veins run through changes in gradient on all three projections.
    let seams=vd_octaves(vec2<f32>(p.x*.086+p.z*.035,p.y*.19-p.x*.045+p.z*.074)+.21*broad);
    let fault=vd_octaves(vec2<f32>(p.x*.146-p.z*.174,p.y*.044)+.23*turf);
    let shelf_light=.73+.52*seams+.17*fault;
    let shade_face=mix(vec3<f32>(.37,.43,.78),vec3<f32>(.98,.88,1.16),smoothstep(.15,.80,seams*.74+fault*.26));
    let cleavage=vd_moisture(p*vec3<f32>(.37,.28,.34)+vec3<f32>(broad*.69,0.,0.));
    let scree=shade_face*shelf_light*(.61+.56*cleavage+.18*detail);
    let sink=1.-.39*(1.-smoothstep(.011,.097,abs(fault-.385)));
    let snowline=62.+23.*fault-17.*broad+7.*(cleavage-.5);
    let snow=smoothstep(snowline,snowline+9.,p.y)*smoothstep(.28,.74,n.y+seams*.27+.21*(fault-.5));
    let scree_or_ice=mix(scree*sink,vec3<f32>(2.66,3.01,5.86),snow);
    let bare=mix(scree_or_ice,age,max(dirt,shelf*(1.-snow)));
    let gravel=vd_sample(p.xz*0.76,clamp(log2(max(dist*0.74,1.0)),0.,8.)).b-0.351;
    let tufts=vd_noise(p.xz*vec2<f32>(19.4,8.0)+turf);
    return bare*(1.-0.21*wet)*mix(1.,0.82+0.22*tufts+0.14*grain+0.43*gravel*dirt,shelf);
}

fn vd_relief(p:vec3<f32>,n:vec3<f32>,material:u32,dist:f32,normal:ptr<function,vec3<f32>>)->f32{
    if(material==12u || (material==0u && (n.y<.83||p.y>38.))){return vd_mineral(p,n,dist,normal);}
    var t=vec3<f32>(1.0,0.0,0.0);
    var b=vec3<f32>(0.0,1.0,0.0);
    let an=abs(n);
    if(an.y>max(an.x,an.z)){b=vec3<f32>(0.0,0.0,1.0);}
    else if(an.x>an.z){t=vec3<f32>(0.0,0.0,1.0);}
    var scale=vec2<f32>(0.48);
    var strength=0.86;
    if(material==2u){ scale=vec2<f32>(1.32,0.72);strength=0.51;}
    if(material==6u){ scale=vec2<f32>(0.31);strength=0.26;}
    if(material==0u){ scale=vec2<f32>(0.39);strength=0.73;}
    if(material==4u || material==3u){scale=vec2<f32>(0.76);strength=0.31;}
    let uv=vec2<f32>(dot(t,p),dot(b,p))*scale;
    let lod=clamp(log2(max(1.0,dist*0.00130*1024.0*scale.x)),0.0,8.0);
    let off=min(0.046,exp2(lod)*0.0009765625);
    let sample=vd_channel(vd_sample(uv,lod),material);
    let u=vd_channel(vd_sample(uv+vec2<f32>(off,0.0),lod),material)-sample;
    let v=vd_channel(vd_sample(uv+vec2<f32>(0.0,off),lod),material)-sample;
    let dv=(u*t+v*b)*strength*(1.0-smoothstep(24.0,130.0,dist));
    *normal=normalize(n-(dv-n*dot(n,dv)));
    let wide=vd_channel(vd_sample(vec2<f32>(0.66*uv.y-0.36*uv.x,0.36*uv.y+0.66*uv.x)+2.615,lod+0.65),material);
    return clamp(sample+wide*0.45,-0.54,0.68);
}
fn vd_warmth(p:vec3<f32>,n:vec3<f32>)->vec3<f32>{
    var glow=0.0;
    for(var i=4u;i<10u;i++){
        let lamp=kit_data[i];
        let to=lamp.xyz-p;
        let l2=dot(to,to);
        glow+=lamp.w*(0.14+max(dot(n,to*inverseSqrt(l2+0.015)),0.0)) / (0.32+l2) * (1.0-smoothstep(1.0,14.0,l2));
    }
    return vec3<f32>(1.0)+vec3<f32>(1.53,0.75,0.23)*glow;
}
// The chassis faces -Z, while the vehicle controller measures heading from +Z.
// Resolve weathering in chassis coordinates so it stays with each panel.
fn vd_coach_position(p:vec3<f32>)->vec3<f32>{
    let delta=p-kit_data[1].xyz;
    let s=sin(kit_data[1].w);
    let c=cos(kit_data[1].w);
    return vec3<f32>(s*delta.z-c*delta.x,delta.y,-s*delta.x-c*delta.z);
}
fn vd_on_coach(local:vec3<f32>)->bool{
    return abs(local.x)<1.026 && abs(local.z)<2.10 && local.y>0.09 && local.y<1.36;
}
fn vd_road_spray(q:vec3<f32>,d:f32)->f32{
    let falloff=1.0-smoothstep(0.18,0.70,q.y);
    let behind=smoothstep(1.38,1.81,q.z);
    let sill=smoothstep(0.57,0.82,abs(q.x));
    let mottling=vd_moisture(q*vec3<f32>(13.3,18.1,11.3));
    let splash=vd_moisture(q*vec3<f32>(52.3,31.7,66.1)+mottling);
    let grit=mix(vd_moisture(q*142.7),0.5,smoothstep(4.0,12.0,d));
    let edge=0.28*mottling+0.29*splash+0.23*grit;
    return smoothstep(0.32,0.96,edge+0.71*falloff)*max(sill,behind);
}
// The spillway and its feeder runs above the deep river, in world metres.
fn vd_race(p:vec3<f32>)->bool{
    return all(kit_data[2].zw==vec2<f32>(0.0)) && abs(p.x)<7.3 && p.z>48.5 && p.z<64.2 && p.y> -8.7;
}

// Continuous signed distances, packed once per terrain sample. World x,z
// are periodic only in the address of the resident texture window.
fn vd_country(p:vec3<f32>,n:vec3<f32>,soil:vec3<f32>,bump:f32,grain:f32,rough:ptr<function,f32>)->vec3<f32>{
    let world=p.xz+kit_data[2].zw;
    let outer=max(max(-192.0-world.x,world.x-192.0),max(-256.0-world.y,world.y-192.0));
    if(outer < -0.001){return soil;}
    let uv=(p.xz+0.5)/1024.;
    let packed=textureSampleLevel(kit_macro,kit_wrap,uv,2u,0.);
    let road=(packed.r-.5)*10.;
    let lane=(packed.g-.5)*6.;
    let stone=(packed.b-.5)*6.;
    let noise=vd_noise(p.xz*1.77);
    let margin=(noise-.5)*.24+(grain-.5)*.074+bump*.085;
    let path=1.-smoothstep(-.123,.207,lane+margin);
    let pave=1.-smoothstep(-.053,.086,stone+.18*margin);
    let green=mix(vec3<f32>(1.31,1.07,.88),vec3<f32>(.46,.695,.564),smoothstep(.20,.87,packed.a));
    let weather=mix(vec3<f32>(.78,.728,.91),green,smoothstep(.35,.91,n.y));
    let gravel=vec3<f32>(1.17,.862,1.04)*(1.+bump+0.15*(noise-.5));
    let qblock=p.xz*vec2<f32>(2.,2.5); let blocks=fract(qblock+vec2<f32>(floor(qblock.y)*.5,0.));
    let joint=smoothstep(.021,.095,min(min(blocks.x,1.-blocks.x),min(blocks.y,1.-blocks.y)));
    let walk=vec3<f32>(1.03,1.02,1.42)*(.55+.55*joint+.24*bump);
    let ground=mix(mix(soil*weather,gravel,path),walk,pave);
    let edge=1.-smoothstep(-.039,.078,road+margin*.36);
    if(edge<=0.0){return ground;}
    let q=p.xz*.31;
    let d=max(0.0,log2(max(distance(p,kit_data[0].xyz)*0.37,1.)));
    let aggregate=vd_sample(q,d).b-.351;
    let stain=vd_noise(vec2<f32>(p.x*.078,p.z*1.32));
    let tracks=1.-smoothstep(.03,.46,abs(abs(road+1.79)-.72));
    let tar=vec3<f32>(.363,.352,.595)*(.87+1.13*aggregate+.20*stain-.104*tracks);
    let outer_line=1.-smoothstep(.032,.095,abs(road+.256));
    let stripe=(1.-smoothstep(.042,.12,abs(packed.a-.5)*8.))*(1.-smoothstep(-2.44,-1.98,road))*smoothstep(-4.18,-3.65,road);
    let centre=stripe*(1.-smoothstep(.365,.43,fract((p.x+p.z)*.166015625)));
    let pigment=mix(vec3<f32>(3.11,3.22,5.59),vec3<f32>(1.87,1.18,.83),centre);
    let paint=clamp(outer_line+centre,0.,1.)*(.74+.28*noise+.21*bump);
    *rough=mix(*rough,.54+.115*noise,edge);
    return mix(ground,mix(tar,pigment,paint),edge);
}
fn vd_court(p:vec3<f32>,n:vec3<f32>)->f32{
    let place=kit_data[11];
    if(place.w<=0.0){return 0.;}
    let q=p-place.xyz;
    let slab=1.0-smoothstep(0.06,0.23,abs(q.y));
    let edge=1.0-smoothstep(place.w*.64,place.w,length(q.xz));
    return slab*edge*smoothstep(.15,.83,n.y);
}
fn vd_glaze(p:vec3<f32>,r:vec3<f32>)->f32{
    let w=vd_octaves(p.xz*.78+vd_noise(p.xz*1.91)*.15);
    let sunlight=smoothstep(.25,.68,.5+.28*r.x-.25*r.z);
    return smoothstep(.34,.62,w)*(.63+.37*sunlight);
}

fn kit_surface(p:vec3<f32>, n:vec3<f32>, material:u32, nr:ptr<function,vec4<f32>>)->vec4<f32>{
    let eye=kit_data[0].xyz;
    let time=kit_data[0].w;
    let d=distance(eye,p);
    let v=(eye-p)/max(0.0001,d);
    let light=normalize(vec3<f32>(-0.40,0.146,-0.90));
    if(material==13u){
        if(d>490.0){return vec4<f32>(vd_sky(-v),1.0);}
        return vec4<f32>(1.0);
    }
    if(material==14u){return vec4<f32>(2.8,2.38,1.82,1.0);}
    var norm=n;
    var rough=0.91;
    var rgb=vec3<f32>(1.0);
    let xz=p.xz+vec2<f32>(0.31,-0.68)*p.y;
    let wide=vd_noise(xz*0.46);
    let fleck=vd_noise(xz*31.68);
    if(material==0u || material==1u || material==2u || material==3u || material==4u || material==6u || material==7u || material==12u){
        let bump=vd_relief(p,n,material,d,&norm);
        let irregularity=vd_noise(xz*3.86+wide);
        rgb=vec3<f32>(max(0.19,0.93+1.81*bump+0.19*(wide-0.5)+0.163*(irregularity-0.5)));
        rough=clamp(0.83-0.31*bump,0.58,0.97);
        if(material==0u){
            if(textureNumLayers(kit_macro)>1u){
                // A grassland sample can expose vertical rock, so use the
                // triplanar height detail even where the planar path mask
                // has no useful derivatives along the fall line.
                let expose=smoothstep(0.13,0.46,1.-n.y);
                let raised=smoothstep(23.,68.,p.y);
                let grain3d=vd_moisture(p*1.16);
                rgb=mix(rgb,vec3<f32>(0.87+0.20*grain3d+0.78*bump),max(expose,raised*.81));
                rgb*=vd_sward(p,n,d,bump,mix(irregularity,grain3d,expose));
                let scarp=max(expose,raised*.77);
                if(scarp>.002){
                    let world=p+vec3<f32>(kit_data[2].z,0.,kit_data[2].w);
                    rgb*=vd_scarp(world,d,&norm,scarp);
                }
                rough=0.874-0.11*irregularity;
                if(textureNumLayers(kit_macro)>2u){rgb=vd_country(p,n,rgb,bump,fleck,&rough);}
            }
        }
        if(material==1u){
            let back=pow(max(0.0,dot(-v,light)),3.0);
            let tint=select(0.6,1.0,n.y>0.0);
            // Leaf translucency belongs at short distances. Self-occlusion,
            // aspect and the varying mass of the crown temper distant highlights.
            let sheltered=vd_octaves(p.xz*0.77+p.y*0.91);
            let density=smoothstep(8.0,59.0,d);
            let interleaf=mix(0.60,1.02,smoothstep(0.19,0.78,sheltered));
            let skyward=clamp(0.62+0.4*n.y,0.24,1.0);
            let through=tint*back*(0.58-0.31*density)*kit_data[3].z;
            // Chlorophyll and dry growth vary together over several plants.
            let field=p.xz+kit_data[2].zw;
            let sunlit=vd_noise(field*vec2<f32>(.76,.39)+p.y*.65);
            let straw=smoothstep(.33,.79,.69*sunlit+.31*sheltered);
            rgb*=mix(vec3<f32>(.67,.88,.84),vec3<f32>(1.45,1.21,.91),straw);
            rough=mix(.66,.84,straw);
            rgb*=vec3<f32>(0.974,0.955,0.736)*interleaf*(0.61+0.25*skyward+through)*(1.0-density*0.43);
        }
        if(material==2u){
            let grain=vd_noise(vec2<f32>((p.x+p.z)*23.0+wide,p.y*1.89+0.28*p.x));
            let grooves=vd_noise(vec2<f32>(63.0*(p.x+p.z)+0.98*wide,3.21*p.y+5.*grain));
            rgb*=(0.71+0.48*grain)*(0.714+0.51*grooves);
        }
        if(material==3u || material==4u || material==12u){
            let aging=vd_octaves(xz*1.16+irregularity*0.045);
            rgb*=vec3<f32>(0.795+0.457*aging);
            if(material==12u){
                let world=p+vec3<f32>(kit_data[2].z,0.,kit_data[2].w);
                let broken=(1.-smoothstep(.45,.94,abs(n.y)))*min(1.,kit_data[3].w);
                if(broken>.002){rgb*=vd_scarp(world,d,&norm,broken*.72);}
                let height=vd_noise(p.xz*21.59+p.y*27.3);
                let pits=vd_noise(p.xz*56.1+p.y*39.4);
                let angle=smoothstep(-0.15,0.78,n.y);
                let weathered=vd_octaves(p.xz*3.23+p.y*4.38+wide);
                let moss=smoothstep(0.52,0.70,0.47*aging+0.53*weathered+0.16*(height-0.5))*(0.36+0.64*angle);
                let scars=smoothstep(0.41,0.68,weathered+0.32*(pits-0.5));
                let mineral=vec3<f32>(1.04,0.941,0.81)*(0.58+0.37*height+0.352*pits)*(0.69+0.29*angle+0.22*scars);
                rgb*=mix(vec3<f32>(1.0),mineral,min(1.0,kit_data[3].w));
                rgb+=vec3<f32>(0.127,0.109,0.063)*kit_data[3].w*smoothstep(0.72,0.97,0.5*pits+0.5*height)*scars;
                rgb*=mix(vec3<f32>(1.0),vec3<f32>(0.426,0.754,0.271),moss);
                // A dark waterline and a glossier mineral film on damp stones.
                let wet=(1.-smoothstep(.049,.34,p.y+.065*weathered))*
                    smoothstep(56.,69.,-p.z)*(1.-smoothstep(42.,60.,abs(p.x)))*select(0.,1.,all(kit_data[2].zw==vec2<f32>(0.)));
                rgb*=1.-.33*wet;
                rough=mix(rough-0.21*smoothstep(0.51,0.70,wide),.24,wet);
            }
        }
        if(material==6u){
            let stain=vd_noise(vec2<f32>(1.71*p.x+0.12*p.z,0.074*p.z));
            rgb*=0.72+0.47*stain;
            rough=0.413+0.257*wide;
        }
    }else if(material==11u){
        if(vd_race(p)){
            // One phase follows both the horizontal run and the descending
            // curtain. Never switch coordinate systems at the turning lip.
            let f=vec2<f32>(p.x+p.z*0.39,p.y-0.78*p.z+time*2.35);
            let curl=vd_noise(f*vec2<f32>(3.3,1.76));
            let broken=vd_noise(f*vec2<f32>(17.1,5.23)+curl*2.6);
            norm=normalize(n+vec3<f32>(broken-0.5,curl-0.5,0.0)*0.46);
            rgb*=0.41+1.17*broken+0.57*curl;
            rough=0.17+broken*0.39;
        }else if(n.y>0.49) {
            let flow=p.xz+vec2<f32>(time*0.31,0.086*time);
            let ripples=vd_noise(flow*vec2<f32>(2.74,12.0)) -0.5;
            let ripple2=vd_noise(flow*vec2<f32>(0.78,3.8)+time*0.18)-0.5;
            norm=normalize(n+vec3<f32>(ripple2*0.11,0.,ripples*0.20));
            let glint=pow(max(0.0,dot(reflect(-v,norm),light)),72.0);
            let streak=vd_noise(flow*vec2<f32>(0.53,7.3)+time*0.57+3.1*ripple2);
            let reflection=vd_octaves(p.xz*vec2<f32>(0.17,0.069)+vec2<f32>(ripples*0.17,streak*0.082));
            rgb*=mix(vec3<f32>(0.25,0.51,0.52),vec3<f32>(0.616,0.79,0.83),smoothstep(0.18,0.74,reflection))
                *(0.78+0.24*ripples+0.23*ripple2+0.38*streak+glint*2.7);
            rough=0.185+0.088*fleck;
        }else{
            let foam=vd_noise(vec2<f32>(p.x*12.7+p.z*6.8,p.y*0.69+time*2.06));
            let stream=vd_noise(vec2<f32>(p.x*43.0-p.z*29.0,p.y*0.78+time*2.81));
            rgb*=0.47+0.88*foam+0.44*stream;
            rough=0.26;
        }
    }else if(material==10u || material==8u || material==5u){
        let refl=reflect(-v,n);
        let frost=smoothstep(-0.06,0.43,refl.y);
        let sheen=pow(max(0.0,1.0-dot(v,n)),3.0);
        let tree=vd_noise(refl.xz*7.0+p.xz*0.25);
        let contrast=0.48+0.57*smoothstep(0.31,0.48,tree)+0.24*wide;
        let q=vd_coach_position(p);
        if(vd_on_coach(q)){
            if(material==10u){
                let dust=vd_road_spray(q,d);
                let enamel=vd_moisture(q*vec3<f32>(26.0,37.0,18.0));
                let oxidation=vd_moisture(q*vec3<f32>(7.1,9.3,5.6));
                rgb=mix(vec3<f32>(0.91,0.83,0.79),vec3<f32>(0.54,2.50,2.17),dust);
                rgb*=0.86+0.19*oxidation+0.12*enamel+0.14*frost;
                rough=0.154+0.095*enamel+0.39*dust;
            }else if(material==8u){
                // The engine resolves glass to one opaque sample per 2x2 quad.
                // Keep its radiance low enough to preserve the cage behind it.
                rgb=vec3<f32>(0.35,0.39,0.42)*(0.66+0.61*frost+0.42*sheen);
                rough=0.151;
            }else{
                let exposure=smoothstep(0.26,0.72,q.y);
                rgb*=mix(0.35,0.92,exposure)*(0.69+0.32*frost);
                rough=0.24+0.22*(1.0-exposure);
            }
        }else if(material==10u){
            let stain=clamp((0.82-(p.y-kit_data[1].y))*1.36,0.0,1.0);
            let chip=smoothstep(0.83,0.975,fleck+wide*0.08)*stain;
            rgb=mix(vec3<f32>(0.86,0.81,0.83),vec3<f32>(0.51,1.91,1.41),chip);
            rgb*=0.92+0.26*wide+0.38*frost*contrast+0.3*sheen;
            rough=0.185+0.086*fleck+0.26*stain;
        }else if(material==8u){
            rgb=vec3<f32>(0.57,0.69,0.87)*(0.65+frost*1.81+1.1*sheen)*contrast;
            rough=0.123;
        }else{
            rgb*=0.51+0.48*frost+0.42*contrast;
            rough=0.19+0.17*wide;
        }
    }else if(material==9u){
        let threads=sin(367.0*xz.x)*sin(308.0*xz.y);
        rgb*=0.882+0.161*fleck+0.187*wide+0.08*threads*(1.0-smoothstep(1.0,5.0,d));
    }else if(material==15u){
        rgb*=vec3<f32>(1.16,0.99,0.92)*(0.88+0.19*fleck);
        rough=0.566;
    }
    if(material==12u || material==11u){
        let court=vd_court(p,n);
        if(court>.001){
            let patina=vd_glaze(p,reflect(-v,norm));
            let amount=court*patina;
            if(material==12u){
                let fine=vd_noise(p.xz*51.7);
                rgb=mix(rgb,rgb*vec3<f32>(1.11,1.08,1.06)*(.873+.318*fine),court);
                rough=mix(rough,.29,amount);
                rgb*=1.-.225*amount;
            }else{
                norm=normalize(mix(norm,n,.156*court));
                rough=mix(rough,.103,court);
            }
        }
    }
    if(p.z>32.0){rgb*=vd_warmth(p,n);}
    *nr=vec4<f32>(norm,rough);
    return vec4<f32>(max(rgb,vec3<f32>(0.012)),1.0);
}
fn kit_material(p:vec3<f32>,n:vec3<f32>,material:u32)->vec4<f32>{
    return vec4<f32>(1.0);
}

// View-dependent reflection and airborne moisture in scene coordinates.
// Evaluate the distance from an eye ray to a local, finite mist volume.
fn vd_volume(origin:vec3<f32>,ray:vec3<f32>,end:f32,centre:vec3<f32>,radii:vec3<f32>)->f32{
    let q=(origin-centre)/radii;
    let u=ray/radii;
    let uu=max(0.000001,dot(u,u));
    let closest=-dot(q,u)/uu;
    let offset=q+closest*u;
    let hit=1.0-dot(offset,offset);
    let halfwidth=sqrt(max(hit,0.0)/uu);
    let segment=max(0.0,min(end,closest+halfwidth)-max(0.0,closest-halfwidth));
    return segment*max(0.0,hit);
}
fn kit_atmosphere(p:vec3<f32>,nr:vec4<f32>,material:u32,lit:vec3<f32>,haze:vec3<f32>,fog:f32)->vec3<f32>{
    let d=max(0.001,distance(p,kit_data[0].xyz));
    let time=kit_data[0].w;
    let eye=kit_data[0].xyz;
    let ray=(p-eye)/d;
    let sun=normalize(vec3<f32>(-0.40,0.146,-0.90));
    let glare=clamp(dot(ray,sun),0.0,1.0);
    let n=nr.xyz;
    let fres=pow(max(0.0,1.0-abs(dot(ray,n))),4.0);
    let refl=reflect(ray,n);
    var c=lit;
    let sky=material==13u && d>490.0;
    if(material==10u||material==8u||material==5u){
        // Coherent glancing reflections of sky and broken treetops on
        // clearcoat, metal rims, inset glazing and worn metal fixtures.
        let he=refl.y;
        let leaves=vd_octaves(refl.xz*4.76+p.xz*0.095);
        let bough=0.11+0.57*smoothstep(0.27,0.76,leaves);
        let horizon=smoothstep(-0.027,0.069,he);
        let canopy=mix(0.11,1.0,smoothstep(bough-0.082,bough+0.012,he));
        let env=mix(vec3<f32>(0.122,0.094,0.067),mix(vec3<f32>(0.19,0.235,0.18),vec3<f32>(0.81,0.91,1.0),canopy),horizon);
        let v=pow(clamp(dot(refl,sun),0.0,1.0),172.0);
        let coat=select(select(0.08,0.26,material==8u),0.39,material==5u);
        let q=vd_coach_position(p);
        if(vd_on_coach(q)){
            let solar=vec3<f32>(3.18,2.24,1.54)*v;
            if(material==10u){
                // The canopy breaks up soft reflections across the wings.
                // The raised roof rail sees more sky than a recessed deck.
                let sky_view=smoothstep(1.16,1.33,q.y);
                let dust=clamp((nr.w-0.243)*2.56,0.0,1.0);
                let clearcoat=0.031+fres*(0.154+0.57*sky_view);
                let reflected=env*mix(vec3<f32>(0.87,0.63,0.54),vec3<f32>(0.90,0.95,1.0),sky_view);
                c+=((reflected*clearcoat)+solar*(0.16+0.61*fres))*(1.0-nr.w);
                let earth=vec3<f32>(0.041,0.027,0.015)*(0.74+0.39*max(n.y,0.0));
                c=mix(c,earth+c*0.35,0.72*dust);
            }else if(material==8u){
                c+=(env*0.73+solar)*(0.049+0.37*fres)*(1.0-nr.w);
            }else{
                let exposed=smoothstep(0.26,0.72,q.y);
                let cabin=1.0-smoothstep(0.49,0.68,abs(q.x));
                let sheltered=cabin*(1.0-smoothstep(0.91,1.14,abs(q.z)));
                let reach=mix(0.087,0.81,exposed)*(1.0-0.71*sheltered);
                c+=(env+solar)*(0.30+0.63*fres)*(1.0-nr.w)*reach;
            }
        }else{
            c+=(env+vec3<f32>(3.0,2.4,1.6)*v)*(coat+fres*0.67)*(1.0-nr.w);
        }
    }
    if(material==6u){
        let skid=vd_noise(vec2<f32>(p.x*1.9,p.z*0.16));
        let sun_trace=pow(max(0.0,dot(refl,sun)),16.0);
        c+=vec3<f32>(0.54,0.49,0.44)*sun_trace*(0.1+skid*0.3)*smoothstep(0.07,0.42,lit.r);
    }
    if(material==11u && vd_race(p)){
        let q=vec2<f32>(p.x*5.87+2.39*p.z,1.99*p.y-1.54*p.z+time*5.61);
        let lump=vd_octaves(q+vec2<f32>(0.0,vd_noise(q*0.51)));
        let air=smoothstep(0.381,0.796,lump+0.49*(nr.w-0.405));
        let facing=0.76+0.24*abs(n.z);
        c+=vec3<f32>(0.127,0.161,0.191)*facing*(0.092+1.29*air+0.38*fres);
    }else if(material==11u && n.y>0.48){
        let sky_light=pow(clamp(dot(refl,sun),0.0,1.0),155.0);
        let shape=vd_octaves(vec2<f32>(refl.x*4.4+p.x*0.13,refl.z*2.1+p.z*0.044));
        let shore=smoothstep(0.075,0.29,refl.y+shape*0.28-0.17);
        let water_light=mix(vec3<f32>(0.037,0.068,0.071),vec3<f32>(0.28,0.43,0.57),shore);
        c+=water_light*(0.19+0.46*fres)+vec3<f32>(0.81,0.728,0.55)*sky_light;
    }else if(material==11u && n.y<=0.48){
        c+=vec3<f32>(0.135,0.18,0.22)*(0.63+vd_noise(p.xy*vec2<f32>(11.3,1.64)+vec2<f32>(0.0,time*2.7)));
    }
    if(material==12u||material==11u){
        let court=vd_court(p,n);
        if(court>.001){
            let film=vd_glaze(p,refl);
            let drag=vd_noise(p.xz*38.0)*.021;let strip=vd_octaves(refl.xz*13.8+p.xz*.44+drag*1.41);
            let edge=smoothstep(.327,.452,refl.y+strip*.36);
            let env=mix(vec3<f32>(.029,.025,.023),vec3<f32>(.46,.61,.84),edge);
            let glint=pow(max(0.,dot(refl,sun)),78.);
            let light=env+vec3<f32>(1.,.823,.485)*glint*2.35;
            if(material==11u){
                c=mix(c,light*(.43+.58*fres)*(.70+.71*strip)+vec3<f32>(.016,.013,.008),court*.62);
            }else{
                c+=light*court*(.019+.163*fres)*film;
            }
        }
    }
    if (!sky) {
        let v=pow(glare,24.0);
        let atmospheric=mix(haze,vec3<f32>(1.0,0.785,0.56),v*0.72);
        c=mix(c,atmospheric,fog);
        let rim=pow(glare,248.0)*smoothstep(3.0,24.0,d);
        c+=vec3<f32>(0.136,0.072,0.028)*rim*kit_data[3].y;
    }
    // Airborne mist sits at the falls, not across the entire level.
    if(all(kit_data[2].zw==vec2<f32>(0.0))){
    let plume=vd_volume(eye,ray,d,vec3<f32>(0.0,-0.44,53.0),vec3<f32>(15.0,14.4,11.8));
    let lower=vd_volume(eye,ray,d,vec3<f32>(0.0,-7.0,65.4),vec3<f32>(11.0,6.8,11.0));
    if(plume+lower>0.01){
        let hit=vec3<f32>(3.1,-2.61,54.47);
        let pool=vd_volume(eye,ray,d,hit,vec3<f32>(3.8,2.1,2.7));
        let shelf=vd_volume(eye,ray,d,vec3<f32>(-0.1,-4.76,57.9),vec3<f32>(3.6,2.9,3.8));
        let west=vd_volume(eye,ray,d,vec3<f32>(-4.1,-1.9,61.1),vec3<f32>(2.8,3.5,2.6));
        let q=eye+ray*clamp(dot(hit-eye,ray),0.0,d);
        let wind=vec3<f32>(-0.14,-0.23,0.07)*time;
        let veil=vd_moisture(q*0.74+wind);
        let wisps=vd_moisture(q*2.03+wind*1.7+veil);
        let tau=0.027*plume+0.062*lower+0.189*pool+0.122*shelf+0.097*west;
        let mist=1.0-exp(-tau*(0.236+0.98*veil+0.46*wisps));
        // Broken daylight scattered through the upper air. This illuminated
        // pocket is behind the footpath and can be approached from both banks.
        let shaft=vd_volume(eye,ray,d,vec3<f32>(-0.77,2.38,57.7),vec3<f32>(6.95,6.6,4.44));
        let daylight=clamp(0.11*shaft,0.0,1.0)*(0.47+0.53*wisps);
        let haze_tint=mix(vec3<f32>(0.347,0.447,0.505),vec3<f32>(0.62,0.73,0.80),daylight);
        c=mix(c,haze_tint,mist);
        c+=vec3<f32>(0.049,0.071,0.088)*daylight;
    }
    if(p.z>32.0||eye.z>32.0){
        for(var i=4u;i<10u;i++){
            let l=kit_data[i];
            let t=dot(l.xyz-eye,ray);
            if(t>0.0 && t<d+0.14){
                let a=distance(eye+ray*t,l.xyz);
                c+=vec3<f32>(0.234,0.076,0.017)*exp(-a*4.1)*l.w;
            }
        }
    }
    }
    return max(c,vec3<f32>(0.0));
}
