fn seaTile(layer:i32)->vec3f{
    if(layer==0){return vec3f(1021.,1.,0.);}
    if(layer==1){return vec3f(197.,.891007,.453990);}
    if(layer==2){return vec3f(38.,.945519,-.325568);}
    return vec3f(7.3,.731354,.681998);
}
fn seaUV(p:vec2f,layer:i32)->vec2f{
    let tile=seaTile(layer);
    return vec2f(tile.y*p.x+tile.z*p.y,tile.y*p.y-tile.z*p.x)/tile.x+vec2f(.5/256.);
}
