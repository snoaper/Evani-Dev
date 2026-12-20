// Reusable WebGPU input surfaces for a colour pass and a packed auxiliary
// field from an existing device. Views and bind groups outlive the frame.
// No sampling of the canvas after presentation and no application readbacks.
export function framePair(device) {
    const usage = GPUTextureUsage.COPY_DST | GPUTextureUsage.TEXTURE_BINDING |
        GPUTextureUsage.RENDER_ATTACHMENT
    let planes = [], groups = new WeakMap(), width = 0, height = 0
    function release() {
        for (const p of planes) p.texture.destroy()
        groups = new WeakMap()
        planes = []
        width = height = 0
    }
    function resize(w,h) {
        if(w===width && h===height && planes.length===2)return
        const max = device.limits.maxTextureDimension2D
        if(!Number.isInteger(w)||!Number.isInteger(h)||w<1||h<1||w>max||h>max)
            throw new RangeError('Invalid frame dimensions')
        release()
        try {
            for(const label of ['Colour','Auxiliary']) {
                const texture=device.createTexture({label,usage,format:'rgba8unorm',size:[w,h]})
                planes.push({texture,view:texture.createView()})
            }
            width=w
            height=h
        } catch(e) { release(); throw e }
    }
    function copy(i,source) {
        if(source.width!==width||source.height!==height||!planes[i])
            throw new RangeError('Resize before supplying a frame')
        device.queue.copyExternalImageToTexture({source},{texture:planes[i].texture},[width,height])
    }
    // Resource identity and order are part of the key. An effect can alternate
    // temporal history targets without allocating a new bind group each frame.
    function bind(pipeline,slot,make) {
        if(!planes.length)throw new Error('No frame surfaces')
        let history=groups.get(pipeline)
        if(!history){history=[];groups.set(pipeline,history)}
        if(!Number.isInteger(slot)||slot<0||slot>1)throw new RangeError('Invalid history slot')
        return history[slot]??=make(planes[0].view,planes[1].view)
    }
    return {resize,copy,bind,release}
}
