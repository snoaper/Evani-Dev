import {Session} from './device.mjs'

// The generated module is a standalone wasm-bindgen target. Application
// packagers can inline the bytes (workers and offline games) or emit a
// separate content-addressed asset. Initialization is shared per realm.
export async function start(options){
 const compiler=await import('../../../target/browser-material/evani_web_shaders.js')
 await compiler.default()
 return new Session(compiler,options).start()
}
