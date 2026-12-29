import * as T from 'three'

// Textures made of layers, painted on the graphics card. The renderer draws
// into flat pictures, so every layer is drawn on one page and copied to its
// place. From then on it reads like any other texture.
const COPY=2,READ=4,STORE=8,DRAW=16

/** A volume reads as sampler3D, anything else as sampler2DArray.
 * @param {any} renderer
 * @param {{name:string,width:number,height:number,depth:number,format?:number,type?:number,volume?:boolean,mipmaps?:boolean,wrap?:number[]}} shape */
export function layered(renderer,{name,width,height,depth,format=T.RGBAFormat,type=T.UnsignedByteType,volume=false,mipmaps=false,wrap=[]}){
  const smooth={minFilter:T.LinearFilter,magFilter:T.LinearFilter,generateMipmaps:false}
  const page=new T.RenderTarget(width,height,{format,type,depthBuffer:false,...smooth})
  page.texture.name=name+' · page'
  const texture=/** @type {any} */(new T.Texture(/** @type {any} */({width,height,depth})))
  const [wrapS=T.ClampToEdgeWrapping,wrapT=wrapS,wrapR=wrapS]=wrap
  Object.assign(texture,{name,format,type,...smooth,wrapS,wrapT,wrapR})
  if(mipmaps)texture.minFilter=T.LinearMipmapLinearFilter
  // A replaced graphics device takes everything on it along.
  renderer.domElement.addEventListener('evanidevicerestored',()=>{texture.externalGPU=null})
  function open(){
    const {maps,device}=renderer
    const gpu=device.createTexture({label:name,size:[width,height,depth],dimension:volume?'3d':'2d',format:maps.target(page).colors[0].format,
      mipLevelCount:mipmaps?1+Math.floor(Math.log2(Math.max(width,height))):1,usage:READ|COPY|(mipmaps?volume?STORE:DRAW:0)})
    return texture.externalGPU=maps.wrap(gpu,texture,volume?'3d':'2d-array')
  }
  return {texture,page,
    /** Keep what is on the page as one of the layers. */
    keep(layer){
      const to=texture.externalGPU??open()
      renderer.commands().copyTextureToTexture({texture:renderer.maps.target(page).colors[0].texture},{texture:to.texture,origin:[0,0,layer]},[width,height])
    },
    /** Every layer is in. Make the smaller sizes, and drop the page. */
    seal(){
      if(mipmaps)renderer.maps.downsample(renderer.commands(),texture.externalGPU)
      page.dispose()
    }}
}
