// Lay the half-size smoke layer over the finished picture. Each of the four
// nearest texels counts by how close its depth is to this pixel, so a mast in
// front of a plume keeps its edge.
@group(1) @binding(11) var softLayer:texture_2d<f32>;
fn softKin(here:f32,at:vec2i)->f32{
    let there=textureLoad(opaqueDepth,at*2,0);
    return 1./(.015+abs(there-here)/max(max(there,here),1e-7));
}
fn softOver(color:vec3f,pixel:vec2i)->vec3f{
    if(frame.camera.z<0.){return color;}
    let last=vec2i(ceil(frame.view.xy*.5))-1;
    let at=(vec2f(pixel)+.5)*.5-.5;
    let low=floor(at);
    let f=at-low;
    let p=clamp(vec2i(low),vec2i(0),last);
    let q=clamp(vec2i(low)+1,vec2i(0),last);
    let a=textureLoad(softLayer,p,0);
    let b=textureLoad(softLayer,vec2i(q.x,p.y),0);
    let c=textureLoad(softLayer,vec2i(p.x,q.y),0);
    let d=textureLoad(softLayer,q,0);
    let any=a+b+c+d;
    if(any.r+any.g+any.b+any.a<2e-4){return color;}
    let here=textureLoad(opaqueDepth,pixel,0);
    var w=vec4f((1.-f.x)*(1.-f.y),f.x*(1.-f.y),(1.-f.x)*f.y,f.x*f.y);
    w*=vec4f(softKin(here,p),softKin(here,vec2i(q.x,p.y)),softKin(here,vec2i(p.x,q.y)),softKin(here,q));
    let layer=(a*w.x+b*w.y+c*w.z+d*w.w)/(w.x+w.y+w.z+w.w);
    return color*(1.-layer.a)+layer.rgb;
}
