fn snowfall(color:vec3f,ray:vec3f,wall:f32)->vec3f{
    let much=lamps.snow.w;
    if(much<.004||frame.camera.z<0.){return color;}
    // How far a flake moves against the ship while the eye takes it in.
    let flow=(vec3f(frame.wind.xy*frame.view.w,-1.1)-vec3f(frame.vessel.zw*frame.diving.y,0.))*.014;
    let along=flow-ray*dot(flow,ray);
    let long2=max(1e-9,dot(along,along));
    var seen=0.;
    for(var i=0;i<7;i++){
        let R=array<f32,7>(1.6,2.8,4.6,7.4,11.8,19.,30.)[i];
        if(R>wall){break;}
        let cell=array<f32,7>(.4,.4,.4,.5,.5,.8,1.)[i];
        let at=floor((lamps.snow.xyz+ray*R)/cell);
        let key=at-64./cell*floor(at*cell/64.);
        let a=seaRnd(key.xy+key.z*vec2f(37.1,17.7)+f32(i)*13.7);
        if(a.x>.15+much){continue;}
        let b=seaRnd(key.yz+key.x*vec2f(23.3,41.9)+f32(i)*7.1);
        let flake=(at+.25+.5*vec3f(a.y,b))*cell-lamps.snow.xyz;
        let off=flake-ray*dot(flake,ray)-along*.5;
        let near=length(off+along*clamp(-dot(off,along)/long2,0.,1.));
        let size=.004+.004*fract(a.y*7.3);
        let r=max(size,1.6*R*frame.forward.w/frame.view.y);
        let fade=min(1.,1.6*pow(size/r,1.4))/(1.+.16*sqrt(long2)/r);
        seen=1.-(1.-seen)*(1.-fade*smoothstep(r*1.4,r*.4,near));
    }
    // Beyond that they run together into a pale veil.
    seen=1.-(1.-seen)*exp(-much*max(0.,min(wall,900.)-30.)*.0008);
    return mix(color,skyAmbient()*1.5+sunLight()*.14+vec3f(.10,.11,.12)+frame.air.w*.57,seen*.9);
}
