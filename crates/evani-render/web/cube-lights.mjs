// The shader key depends on the representation and mip count, never the
// texture's identity. Ordinary panorama users do not load the cube filter.
export function probeLevels(texture){
 return texture?.isPMREMTexture&&texture.isCubeTexture?Math.max(1,(texture.mipmaps?.length??1)-1):0
}

// Existing ambient lighting requests specular bands 0..7 and diffuse band
// 8. The inverse of the filter's radius curve selects a fractional cube mip.
// Hardware trilinear filtering blends adjacent roughness levels on the GPU.
export function cubeLight(maxLod){
 if(!Number.isSafeInteger(maxLod)||maxLod<1)throw RangeError('Invalid cube probe mip count')
 return `
uniform samplerCube evProbe;
vec3 evSky(vec3 viewDirection,float band){
 vec3 d=mat3(evEnvironment)*viewDirection;
 float r=clamp(band*(1./7.),0.,1.);
 float level=(2.-r)*r*${maxLod}.;
 return textureLod(evProbe,d,level).rgb*(evUpper.w*envMapIntensity);
}
`
}
