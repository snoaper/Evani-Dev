// Track a moving object through a short exposure. Use the actual camera,
// surface depth and subject velocity for every sample. Reversed Z.
fn shutter_subject(p:vec3<f32>)->bool {
    let q=p-data[0].xyz;
    let f=data[1].xy;
    return abs(q.y)<data[2].x && abs(dot(q.xz,f))<data[1].w &&
        abs(dot(q.xz,vec2<f32>(f.y,-f.x)))<data[1].z;
}
fn pass_main(uv:vec2<f32>,px:vec2<f32>)->vec4<f32>{
    let pixel=vec2<i32>(px);
    let centre=textureLoad(scene,pixel,0);
    if(arrayLength(&data)<3u){return centre;}
    let v=data[0].w;
    let seconds=param_seconds();
    let dz=textureLoad(depth,pixel,0);
    if(abs(v)<0.4 || seconds<=0.0 || dz<=0.000001 || centre.a<0.999){return centre;}
    let p=world_at(uv,dz);
    if(shutter_subject(p)){return centre;}
    let f=data[1].xy;
    let shift=vec3<f32>(f.x,0.0,f.y)*v*seconds;
    let last=frame.view_proj*vec4<f32>(p+shift,1.0);
    let direction=(last.xy/max(last.w,0.05)-ndc_of(uv))*vec2<f32>(0.5,-0.5);
    let magnitude=length(direction*frame.size.xy);
    if(magnitude<0.75){return centre;}
    let streak=direction*min(1.0,param_limit()*frame.size.x/magnitude);
    let hi=vec2<i32>(frame.size.xy)-vec2<i32>(1);
    var total=centre.rgb;
    var weight=1.0;
    for (var k=-11;k<=11;k++){
        if(k==0){continue;}
        let position=f32(k)/22.0;
        let q=uv+position*streak;
        if(any(q<vec2<f32>(0.0))||any(q>vec2<f32>(1.0))){continue;}
        let at=clamp(vec2<i32>(q*frame.size.xy),vec2<i32>(0),hi);
        let sample_z=textureLoad(depth,at,0);
        if(sample_z<0.000001 || sample_z>dz*1.41){continue;}
        if(shutter_subject(world_at(q,sample_z))){continue;}
        let col=textureSampleLevel(scene,samp,q,0.0);
        let w=1.0-0.64*position*position;
        total+=w*col.rgb; weight+=w;
    }
    return vec4<f32>(total/weight,centre.a);
}
