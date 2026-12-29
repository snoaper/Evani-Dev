import {ConstantAlphaFactor,OneMinusConstantAlphaFactor,ConstantColorFactor,OneMinusConstantColorFactor} from './surfaces.mjs'

// WebGPU supplies one dynamic RGBA value per pass. The RGB channels must
// all contain the scalar alpha for a constant-alpha colour equation.
const alpha=f=>f===ConstantAlphaFactor||f===OneMinusConstantAlphaFactor
const colour=f=>f===ConstantColorFactor||f===OneMinusConstantColorFactor
const clamp=x=>Math.max(0,Math.min(1,x))
const values=new WeakMap()

export function setBlendConstant(view,m){
 const src=m.blendSrc,dst=m.blendDst
 const scalar=alpha(src)||alpha(dst),rgb=colour(src)||colour(dst)
 if(!scalar&&!rgb&&!alpha(m.blendSrcAlpha)&&!alpha(m.blendDstAlpha)&&
    !colour(m.blendSrcAlpha)&&!colour(m.blendDstAlpha))return
 if(scalar&&rgb)throw Error('One colour equation cannot use two different blend constants')
 const a=clamp(m.blendAlpha??0)
 const r=scalar?a:clamp(m.blendColor?.r??0)
 const g=scalar?a:clamp(m.blendColor?.g??0)
 const b=scalar?a:clamp(m.blendColor?.b??0)
 const pass=view.pass
 let state=values.get(pass)
 if(!state)values.set(pass,state={})
 else if(state.r===r&&state.g===g&&state.b===b&&state.a===a)return
 // Bundles inherit the pass's blend constant at execution. Submit any
 // queued draws with the previous value before changing it. The constant
 // is animated and belongs in neither the pipeline nor the bundle key.
 view.replay?.send(view)
 state.r=r;state.g=g;state.b=b;state.a=a
 pass.setBlendConstant(state)
}
