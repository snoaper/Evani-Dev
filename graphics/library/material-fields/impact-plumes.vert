 attribute vec4 info;
 varying vec2 v;
 varying vec4 p;
 void main(){
   p=info;v=uv;
   vec3 base=instanceMatrix[3].xyz;
   #ifdef JET
    vec3 shaft=instanceMatrix[0].xyz;
    vec3 across=cross(cameraPosition-base,shaft);
    vec3 side=across*inversesqrt(max(.00001,dot(across,across)));
    vec3 world=base+shaft*(uv.x-.13)+side*position.y*info.w;
    gl_Position=projectionMatrix*viewMatrix*vec4(world,1.);
   #elif defined(PARTICLE)
    vec4 centre=viewMatrix*vec4(base,1.);
    centre.xy+=position.xy*instanceMatrix[0].xy;
    gl_Position=projectionMatrix*centre;
   #else
    gl_Position=projectionMatrix*viewMatrix*instanceMatrix*vec4(position,1.);
   #endif
 }
