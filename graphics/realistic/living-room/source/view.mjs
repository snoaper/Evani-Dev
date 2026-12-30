// Draws finished GLBs with three.js in headless Chromium: node view.mjs OUT_DIR SIZE [--close] [--back] file.glb ...
// Light is a dome of shadowed lamps added up, so shading and contact shadows come out soft.
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const { chromium } = require('playwright')
const args = process.argv.slice(2).filter(a => !a.startsWith('--')), back = process.argv.includes('--back'), close = process.argv.includes('--close')
const [out, size, ...files] = args, three = process.env.THREE_DIR || path.dirname(path.dirname(require.resolve('three')))
const page_ = `<body style="margin:0"><script type="importmap">{"imports":{"three":"/three/build/three.module.js","three/addons/":"/three/examples/jsm/"}}</script><script type="module">
import * as T from 'three'
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js'
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js'
const S=${+size}, B=${back ? -1 : 1}, r=new T.WebGLRenderer({antialias:true,preserveDrawingBuffer:true}); r.setSize(S,S); document.body.append(r.domElement)
r.shadowMap.enabled=true; r.shadowMap.type=T.PCFShadowMap; r.toneMapping=T.NoToneMapping
const env=new T.PMREMGenerator(r).fromScene(new RoomEnvironment(),.03).texture
const acc=new T.WebGLRenderTarget(S,S,{type:T.FloatType}), one=new T.WebGLRenderTarget(S,S,{type:T.HalfFloatType,samples:4})
const cam2=new T.OrthographicCamera(-1,1,1,-1,0,1), quad=new T.Mesh(new T.PlaneGeometry(2,2)), q=new T.Scene(); q.add(quad)
const add=new T.ShaderMaterial({uniforms:{t:{value:one.texture},k:{value:1}},vertexShader:'varying vec2 u;void main(){u=uv;gl_Position=vec4(position,1.);}',fragmentShader:'uniform sampler2D t;uniform float k;varying vec2 u;void main(){vec4 c=texture2D(t,u);ivec2 p=ivec2(gl_FragCoord.xy);vec4 lo=vec4(8.),hi=vec4(0.);for(int i=0;i<9;i++){if(i==4)continue;vec4 e=texelFetch(t,clamp(p+ivec2(i%3-1,i/3-1),ivec2(0),textureSize(t,0)-1),0);if(e.r>=0.&&e.g>=0.&&e.b>=0.&&e.r<50.){lo=min(lo,e);hi=max(hi,e);}}if(!(c.r>=0.&&c.g>=0.&&c.b>=0.))c=lo;c=clamp(c,min(lo,hi),hi);gl_FragColor=min(c,vec4(8.))*k;}',blending:T.CustomBlending,blendSrc:T.OneFactor,blendDst:T.OneFactor,blendEquation:T.AddEquation,depthTest:false,depthWrite:false})
const show=new T.ShaderMaterial({uniforms:{t:{value:acc.texture}},vertexShader:add.vertexShader,fragmentShader:'uniform sampler2D t;varying vec2 u;vec3 f(vec3 x){x*=1.02;x=max(x,0.);vec3 y=(x*(2.51*x+.03))/(x*(2.43*x+.59)+.14);return mix(x/(1.+x*.35),y,.45);}void main(){vec3 c=clamp(f(texture2D(t,u).rgb),0.,1.);gl_FragColor=vec4(pow(c,vec3(1./2.2)),1.);}',depthTest:false})
window.shot=async(url,close)=>{
  const s=new T.Scene(), g=(await new GLTFLoader().loadAsync(url)).scene; s.add(g); s.environment=env; s.environmentIntensity=.42; s.background=new T.Color(.50,.49,.47)
  g.traverse(o=>{if(o.isMesh){o.castShadow=!o.material.transmission;o.receiveShadow=true;for(const k of ['map','normalMap','roughnessMap'])if(o.material[k])o.material[k].anisotropy=8}})
  const b=new T.Box3().setFromObject(g), c=b.getCenter(new T.Vector3()), R=b.getSize(new T.Vector3()).length()/2
  const fl=new T.Mesh(new T.CircleGeometry(R*30,64),new T.MeshStandardMaterial({color:new T.Color(.36,.345,.33),roughness:.85})); fl.rotation.x=-Math.PI/2; fl.position.y=-.001; fl.receiveShadow=true; s.add(fl); s.fog=new T.Fog(s.background,R*7,R*24)
  const cam=new T.PerspectiveCamera(24,1,.01,R*80), d=new T.Vector3(.50*B,close?.42:.30,.85*B).normalize(), t=c.clone(); if(close)t.add(new T.Vector3(R*.12,R*.12,0)); cam.position.copy(t).addScaledVector(d,R/Math.sin(.21)*(close?.36:.97)); cam.lookAt(t)
  const l=new T.DirectionalLight(0xffffff,1); s.add(l,l.target); l.target.position.copy(c); l.castShadow=true; l.shadow.mapSize.set(1024,1024); Object.assign(l.shadow.camera,{left:-R*1.05,right:R*1.05,top:R*1.05,bottom:-R*1.05,near:.01,far:R*8}); l.shadow.bias=-.0004; l.shadow.normalBias=R*.004
  r.setRenderTarget(acc); r.setClearColor(0,0); r.clear(); const n=close?28:36
  for(let i=0;i<n;i++){ const key=i%2===0, u=(i+.5)/n, a=i*2.39996
    let v; if(key){ v=new T.Vector3((-.75+.42*Math.cos(a)*Math.sqrt(u))*B,1.05+.30*Math.sin(a*1.7),(.75+.42*Math.sin(a)*Math.sqrt(u))*B); l.color.setRGB(1,.955,.89); l.intensity=2.7 } else { const y=.25+.75*u, h=Math.sqrt(1-y*y); v=new T.Vector3(h*Math.cos(a),y,h*Math.sin(a)); l.color.setRGB(.86,.93,1); l.intensity=1.25 }
    l.position.copy(c).addScaledVector(v.normalize(),R*4); r.autoClear=true; r.setRenderTarget(one); r.render(s,cam); r.autoClear=false; add.uniforms.k.value=1/n; quad.material=add; r.setRenderTarget(acc); r.render(q,cam2) }
  quad.material=show; r.setRenderTarget(null); r.render(q,cam2); s.traverse(o=>{o.geometry?.dispose()}); return r.domElement.toDataURL('image/jpeg',.92) }
window.ready=1</script>`
const srv = http.createServer((q, a) => { const u = decodeURIComponent(q.url); if (u === '/') return a.writeHead(200, { 'content-type': 'text/html' }).end(page_); const f = u.startsWith('/three/') ? path.join(three, u.slice(6)) : u.startsWith('/f') ? files[+u.slice(2)] : null; if (!f || !fs.existsSync(f)) return a.writeHead(404).end(); a.writeHead(200, { 'content-type': f.endsWith('.js') ? 'text/javascript' : 'application/octet-stream' }).end(fs.readFileSync(f)) }).listen(0)
await new Promise(r => srv.once('listening', r))
const br = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] }), pg = await br.newPage({ viewport: { width: +size, height: +size } })
pg.on('pageerror', e => console.log('page:', e.message)); pg.on('console', m => m.type() === 'error' && console.log(m.text()))
await pg.goto(`http://localhost:${srv.address().port}/`); await pg.waitForFunction('window.ready', null, { timeout: 30000 })
for (let i = 0; i < files.length; i++) { const d = await pg.evaluate(([u, c]) => window.shot(u, c), ['/f' + i, close]); fs.writeFileSync(path.join(out, path.basename(files[i], '.glb') + (close ? '-close' : '') + '.jpg'), Buffer.from(d.split(',')[1], 'base64')) }
await br.close(); srv.close()
