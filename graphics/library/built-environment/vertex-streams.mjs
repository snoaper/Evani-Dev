const fields=[
  // source, shader location, components, offset in the reference record
  ['position',0,3,0],
  ['normal',1,3,3],
  ['uv',2,2,6],
  ['color',3,4,8],
  ['_finish',11,4,12],
  ['uv1',12,2,16],
  ['rest',14,3,18],
]

export function vertexLayouts(stride){
  const layouts=fields.map(([,shaderLocation,width])=>({
    arrayStride:width*4,attributes:[{shaderLocation,offset:0,format:'float32x'+width}],
  }))
  layouts.splice(1,0,{arrayStride:stride*4,stepMode:'instance',attributes:Array.from({length:8},(_,i)=>({
    shaderLocation:i===7?13:i+4,offset:i*16,format:'float32x4'
  }))})
  return layouts
}

function defaults(allocate,upload,release){
  const pages=new Map()
  function get(name,count){
    const kind=name==='normal'?'up':name==='color'?'white':name==='_finish'?'finish':'zero'
    const length=2**Math.ceil(Math.log2(Math.max(256,count)))
    const key=kind+length
    let page=pages.get(key)
    if(!page){
      const width=kind==='finish'||kind==='white'?4:3
      page=allocate(length*width*4,GPUBufferUsage.VERTEX)
      // Newly allocated WebGPU buffers are zero-initialized.
      if(kind!=='zero'){
        const data=new Float32Array(length*width)
        if(kind==='white')data.fill(1)
        else for(let i=kind==='up'?1:3;i<data.length;i+=width)data[i]=1
        upload(page,0,data)
      }
      pages.set(key,page)
    }
    return page
  }
  function dispose(){for(const page of pages.values())release(page);pages.clear()}
  return {get,dispose}
}

function values(g,count,name,width,attr){
  if(attr?.array instanceof Float32Array&&attr.itemSize===width&&!attr.normalized&&
      !attr.isInterleavedBufferAttribute&&attr.array.length===count*width&&
      !(name==='_finish'&&g.attributes.aRoad))return attr.array
  // Expand compact normalized GLTF data, RGB without alpha, and the road
  // coordinates whose XYZ share a channel with the finish's W.
  const data=new Float32Array(count*width)
  for(let i=0,k=0;i<count;i++){
    data[k++]=attr.getX(i)
    data[k++]=attr.getY(i)
    if(width>2)data[k++]=attr.getZ(i)
    if(width===4)data[k++]=name==='_finish'?g.attributes._finish?.getW(i)??1:
      attr.itemSize===4?attr.getW(i):1
  }
  return data
}

function indexData(g,points){
  if(!points)return g.index?.array
  const count=g.attributes.position.count
  const result=count*4<=65536?new Uint16Array(count*6):new Uint32Array(count*6)
  for(let i=0;i<count;i++){
    const j=i*4
    result.set([j,j+1,j+2,j+2,j+1,j+3],i*6)
  }
  return result
}

export { defaults, values, indexData }
