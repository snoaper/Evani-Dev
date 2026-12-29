  #include <project_vertex>
  mat4 sfObject=modelMatrix;
  #ifdef USE_INSTANCING
    sfObject=sfObject*instanceMatrix;
  #endif
  sfPoint=position*vec3(length(sfObject[0].xyz),length(sfObject[1].xyz),length(sfObject[2].xyz));
