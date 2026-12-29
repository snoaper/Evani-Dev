// The light over the sea. sky.wgsl works it out once a frame, so that ships,
// water, land, smoke and the haze between them all agree.
fn sunLight()->vec3f{return frame.beam.rgb;}
fn skyAmbient()->vec3f{return frame.dome.rgb+frame.air.w*vec3f(.087,.115,.172);}
fn horizon(ray:vec3f)->vec3f{
    let side=.5+.5*dot(normalize(ray.xy+vec2f(1e-6)),normalize(frame.sun.xy+vec2f(1e-6)));
    return mix(frame.rimAway.rgb,frame.rimSun.rgb,side*side*side);
}
// The dome holds every azimuth and all elevations above the sea, rows
// crowded towards the horizon. Alpha is what the clouds let through.
fn skyUV(ray:vec3f)->vec2f{
    return vec2f(atan2(ray.y,ray.x+1e-8)*.15915494+.5,sqrt(asin(clamp(ray.z,0.,1.))*.63661977));
}
fn skyAt(ray:vec3f,lod:f32)->vec3f{
    return textureSampleLevel(envTex,envSample,skyUV(ray),max(0.,lod)).rgb;
}
// Shadow of the clouds where the light meets the sea.
fn cloudShadow(xy:vec2f)->f32{
    let offset=(xy-frame.camera.xy)*max(frame.sun.z,.02)/max(200.,frame.dome.w);
    let dir=normalize(frame.sun.xyz+vec3f(offset,0.));
    return mix(.012,1.,textureSampleLevel(envTex,envSample,skyUV(dir),1.).a);
}
