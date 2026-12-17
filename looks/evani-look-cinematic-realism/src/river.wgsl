// A reach is sampled at fixed distances along Z, with 49 riverbed
// measurements per cross section. Everything is measured in world metres.
fn fl_hash(q:vec2<f32>)->f32{
    let b=fract(q.xyx*vec3<f32>(.1183,.1031,.1211));
    let a=b+dot(b,b.yzx+17.73);
    return fract((a.x+a.z)*a.y);
}
fn fl_noise(q:vec2<f32>)->f32{
    let p=floor(q);let f=fract(q);let w=f*f*(3.-2.*f);
    return mix(mix(fl_hash(p),fl_hash(p+vec2<f32>(1.,0.)),w.x),
               mix(fl_hash(p+vec2<f32>(0.,1.)),fl_hash(p+vec2<f32>(1.)),w.x),w.y);
}
fn fl_bed(row:u32,x:f32)->f32{
    let centre=data[row].x;
    let u=clamp(24.*(1.+(x-centre)/data[row].y),0.,47.9999);
    let i=u32(floor(u));
    let k=i+1u;
    return mix(data[row+2u+i/4u][i%4u],data[row+2u+k/4u][k%4u],fract(u));
}
fn fl_ray(p:vec3<f32>,direction:vec3<f32>,d:f32)->vec4<f32>{
    if(direction.y<.003){return vec4<f32>(0.);}
    var t=0.11+0.0015*d;
    var dt=.116+min(.3,d*.002);
    let dims=vec2<i32>(frame.size.xy);
    var old=t;
    for(var i=0u;i<42u;i++){
        let at=p+direction*t;
        let clip=frame.view_proj*vec4<f32>(at,1.);
        if(clip.w<=0.01){break;}
        let ndc=clip.xyz/clip.w;
        let uv=ndc.xy*vec2<f32>(.5,-.5)+.5;
        if(any(uv<vec2<f32>(.002))||any(uv>vec2<f32>(.998))){break;}
        let px=vec2<i32>(uv*frame.size.xy);
        let z=textureLoad(depth,px,0);
        if(z>ndc.z){
            let hit=world_at(uv,z);
            let behind=distance(at,hit);
            if(hit.y>p.y+.018 && behind<.55+1.32*dt){
                // Use shorter steps near an intersection to keep thin piers,
                // rock outcrops and reeds in their reflected locations.
                var lo=old;var hi=t;var q=uv;
                for(var j=0u;j<4u;j++){
                    let m=.5*(lo+hi);
                    let a=frame.view_proj*vec4<f32>(p+direction*m,1.);
                    let b=a.xyz/a.w;
                    let coord=b.xy*vec2<f32>(.5,-.5)+.5;
                    if(textureLoad(depth,clamp(vec2<i32>(coord*frame.size.xy),vec2<i32>(0),dims-1),0)>b.z){
                        hi=m;q=coord;
                    }else{lo=m;}
                }
                let edge=min(q,vec2<f32>(1.)-q);
                let confidence=smoothstep(.002,.059,min(edge.x,edge.y))*(1.-smoothstep(27.,62.,hi));
                let c=textureSampleLevel(scene,samp,q,0.).rgb;
                return vec4<f32>(c,confidence);
            }
        }
        old=t;
        t+=dt;
        dt=min(3.2,dt*1.096);
    }
    return vec4<f32>(0.);
}

fn pass_main(uv:vec2<f32>,px:vec2<f32>)->vec4<f32>{
    let pixel=vec2<i32>(px);
    let original=textureLoad(scene,pixel,0);
    let mode=param_inspect();
    if(arrayLength(&data)<48u||data[1].z<.5){
        if(mode>.5){return vec4<f32>(1.,0.,1.,1.);}
        return original;
    }
    let z=textureLoad(depth,pixel,0);
    if(z<=.000001){
        if(mode>.5){return vec4<f32>(.046,.009,.009,1.);}
        return original;
    }
    let spec=data[0];
    let direct=world_at(uv,z);
    let direction=view_ray(uv);
    let travel=(spec.x-frame.camera.y)/min(-.00001,direction.y);
    let p=frame.camera.xyz+direction*travel;
    let d=distance(frame.camera.xyz,p);
    let q=(p.z-spec.y)*spec.z;
    let scene_depth=distance(direct,frame.camera.xyz);
    if(mode>.5&&mode<1.5){
        // Warm for the land in front, blue behind, green for the reach.
        let delta=direct.y-spec.x;
        return vec4<f32>(clamp(delta*.16,0.,.9),exp(-abs(delta)*35.),clamp(-delta*.21,0.,.95),1.);
    }
    if(travel<=0.||direction.y> -.0002||q<0. || q>=spec.w-1. || d>241.){
        if(mode>1.5){return vec4<f32>(original.rgb*.18,original.a);}
        return original;
    }
    let error=abs(d-scene_depth);
    let tolerance=.012+.00072*d;
    let stride=u32(data[1].w);
    let row=18u+u32(q)*stride;
    let v=fract(q);
    let section=mix(data[row],data[row+stride],v);
    let lateral=p.x-section.x;
    if(mode>1.5&&mode<2.5){
        let inside=select(0.,1.,abs(lateral)<=section.y);
        return vec4<f32>(inside*min(1.,error*2.),inside*(1.-smoothstep(.0,.08,error)),1.-inside,1.);
    }
    if(abs(lateral)>section.y || error>tolerance){return original;}
    let bed=mix(fl_bed(row,p.x),fl_bed(row+stride,p.x),v);
    if(bed< -.105){return original;}
    let run=mix(data[row+1u].x,data[row+stride+1u].x,v);
    let tangent=normalize(section.zw);
    let right=vec2<f32>(tangent.y,-tangent.x);
    let deep=smoothstep(.03,1.3,bed);
    let t=data[1].x*param_current();
    // Two alternating advected intervals avoid a shearing seam when the
    // stream narrows or a ripple approaches the bank.
    let rate=(.54+.33*deep)*clamp(5.2/section.y,.71,1.36);
    let lane=vec2<f32>(lateral,run);
    let noise=fl_noise(p.xz*1.2);
    let clock=t*0.17;
    let a=fract(clock)-.5; let b=fract(clock+.5)-.5;
    let w=abs(a)*2.;
    let flow=vec2<f32>(0.,rate*4.85);
    let r1=vec2<f32>(1.73,5.75);
    let r2=vec2<f32>(3.34,13.21);
    let swell=fl_noise(lane*vec2<f32>(.75,1.85)-vec2<f32>(.037*t,.36*t));
    let waves=mix(fl_noise((lane-a*flow)*r1+2.56*swell),fl_noise((lane-b*flow)*r1+2.56*swell),w);
    let ripple=mix(fl_noise((lane-a*flow)*r2+2.45*waves),fl_noise((lane-b*flow)*r2+2.45*waves),w);
    let capillary=fl_noise(p.xz*vec2<f32>(13.72,24.83)+vec2<f32>(-.21*t,-1.34*t)+.85*waves);
    var wake=0.;var shade=0.;
    for(var i=0u;i<min(u32(data[1].y),16u);i++){
        let pier=data[2u+i];
        let offset=p.xz-pier.xy;
        let along=dot(offset,tangent);
        let width=abs(dot(offset,right));
        let curl=width-pier.z-.27*max(0.,along-pier.w);
        let fan=exp(-abs(curl)*6.8)*smoothstep(0.,pier.w,along)*(1.-smoothstep(1.1,5.3,along));
        let contact=length(max(abs(offset)-pier.zw,vec2<f32>(0.)));
        wake=max(wake,fan*.89+exp(-contact*6.8));
        shade=max(shade,exp(-contact*.94));
    }
    let distance_fade=1.-smoothstep(19.,94.,d);
    let slope=right*(waves-.5)*.064+tangent*((swell-.5)*.087+
        (ripple-.5)*.095*distance_fade+(capillary-.5)*.034*distance_fade);
    let T=slope*param_wind()*(1.+wake);
    let normal=normalize(vec3<f32>(T.x,1.,T.y));
    let incident=normalize(p-frame.camera.xyz);
    let reflection=reflect(incident,normal);
    let fresnel=pow(1.-clamp(-dot(incident,normal),0.,1.),4.);
    let sky=mix(vec3<f32>(.265,.326,.379),vec3<f32>(.14,.28,.45),clamp(reflection.y*2.,0.,1.));
    let height_tint=fl_noise(p.xz*.10+reflection.xz*4.3);
    let edge_shade=smoothstep(.14,.66,reflection.y+.36*height_tint-.105);
    var environment=mix(vec3<f32>(.046,.080,.067),sky,edge_shade);
    if(d<93.&&param_reflection()>.001){
        let bounce=fl_ray(p+vec3<f32>(0.,.016,0.),reflection,d);
        environment=mix(environment,bounce.rgb,bounce.a*(1.-smoothstep(42.,93.,d)));
    }
    let disturbed=p.xz+T*1.76;
    let pebbles=fl_noise(disturbed*23.)*.67+fl_noise(disturbed*7.7)*.33;
    let riverbed=mix(vec3<f32>(.063,.050,.036),vec3<f32>(.238,.197,.121),pebbles);
    let sun=normalize(frame.sun.xyz);
    let absorption=exp(-max(0.,bed)*(1.21+param_sediment())/max(.35,-incident.y));
    let scatter=mix(vec3<f32>(.012,.077,.093),vec3<f32>(.035,.122,.123),noise);
    let current=mix(scatter,riverbed,absorption)*(.79+.23*waves+.13*noise);
    let fraction=param_reflection()*clamp(.17+.85*fresnel+.11*deep,0.,.98);
    let surface=mix(current,environment,fraction);
    let solar=pow(max(0.,dot(reflection,sun)),407.);
    let sunlit=clamp(dot(original.rgb,vec3<f32>(.27,.64,.09))*4.3+.29,.35,1.24);
    let crest=(ripple*.45+waves*.19+capillary*.36);
    let lace=smoothstep(.45,.72,crest+0.17*wake)*(.91*wake+.5*(1.-smoothstep(.0,.21,bed)));
    let foam=clamp(param_foam()*lace,0.,.92);
    let shaded=surface*(1.-shade*.48)*sunlit;
    let water=mix(shaded,vec3<f32>(.56,.60,.59),foam)+solar*sunlit*frame.sun_color.rgb*2.7;
    let cutoff=smoothstep(0.,3.,q)*(1.-smoothstep(spec.w-7.,spec.w-1.,q));
    let weight=cutoff*(.92-.43*smoothstep(50.,211.,d));
    if(mode>2.5){return vec4<f32>(fraction,weight,deep,1.);}
    return vec4<f32>(mix(original.rgb,water,weight),original.a);
}
