// Draw a finished GLB on a Mac: view in.glb out.png yaw pitch size [zoom x y z], in glTF axes
import Foundation; import SceneKit; import Metal; import AppKit
let a = CommandLine.arguments
let d = try! Data(contentsOf: URL(fileURLWithPath: a[1]))
func u32(_ o: Int) -> Int { Int(d.subdata(in: o..<o+4).withUnsafeBytes{$0.loadUnaligned(as: UInt32.self)}) }
let jl = u32(12), J = try! JSONSerialization.jsonObject(with: d.subdata(in: 20..<20+jl)) as! [String: Any], bin = 28 + jl
func arr(_ k: String) -> [[String: Any]] { J[k] as? [[String: Any]] ?? [] }
func num(_ v: Any?, _ f: Double) -> Double { (v as? NSNumber)?.doubleValue ?? f }
func nums(_ v: Any?) -> [Double]? { (v as? [NSNumber])?.map{$0.doubleValue} }
func bytes(_ i: Int) -> Data { let v = arr("bufferViews")[i]; let o = bin + ((v["byteOffset"] as? Int) ?? 0); return d.subdata(in: o..<o+(v["byteLength"] as! Int)) }
func floats(_ i: Int) -> [Float] { let b = bytes(arr("accessors")[i]["bufferView"] as! Int); return b.withUnsafeBytes{ Array($0.bindMemory(to: Float.self)) } }
let images = arr("images").map{ NSBitmapImageRep(data: bytes($0["bufferView"] as! Int))!.cgImage! }
func srgb(_ c: Double) -> CGFloat { CGFloat(c <= 0.0031308 ? c*12.92 : 1.055*pow(c, 1/2.4) - 0.055) }
func channel(_ im: CGImage, _ k: Int, _ f: Double) -> CGImage {
  let w = im.width, h = im.height; var p = [UInt8](repeating: 0, count: w*h*4), g = [UInt8](repeating: 0, count: w*h)
  CGContext(data: &p, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w*4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!.draw(im, in: CGRect(x: 0, y: 0, width: w, height: h))
  for i in 0..<w*h { g[i] = UInt8(min(255, Double(p[i*4+k])*f)) }
  return CGContext(data: &g, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w, space: CGColorSpace(name: CGColorSpace.linearGray)!, bitmapInfo: 0)!.makeImage()! }
let mats: [SCNMaterial] = arr("materials").map { m in
  let s = SCNMaterial(), p = m["pbrMetallicRoughness"] as! [String: Any], c = nums(p["baseColorFactor"])!
  let r = num(p["roughnessFactor"], 1), e = m["extensions"] as? [String: [String: Any]] ?? [:]
  s.lightingModel = .physicallyBased; s.diffuse.contents = NSColor(srgbRed: srgb(c[0]), green: srgb(c[1]), blue: srgb(c[2]), alpha: 1)
  s.roughness.contents = r; s.metalness.contents = num(p["metallicFactor"], 1)
  func pic(_ t: Any?) -> (CGImage, Bool)? { guard let t = t as? [String: Any] else { return nil }; let x = arr("textures")[t["index"] as! Int]; return (images[x["source"] as! Int], (x["sampler"] as? Int) == 1) }
  func wrap(_ q: SCNMaterialProperty, _ edge: Bool) { q.wrapS = .repeat; q.wrapT = edge ? .clamp : .repeat; q.mipFilter = .linear; q.maxAnisotropy = 16 }
  if let (im, _) = pic(p["metallicRoughnessTexture"]) { s.roughness.contents = channel(im, 1, r); if p["baseColorTexture"] != nil && num(p["metallicFactor"], 1) == 1 { s.metalness.contents = channel(im, 2, 1) } }
  if let t = m["normalTexture"] as? [String: Any] { s.normal.contents = images[arr("textures")[t["index"] as! Int]["source"] as! Int] }
  for q in [s.roughness, s.normal] { q.wrapS = .repeat; q.wrapT = .repeat; q.mipFilter = .linear; q.maxAnisotropy = 16 }
  if let (im, edge) = pic(p["baseColorTexture"]) { s.diffuse.contents = im; for q in [s.diffuse, s.roughness, s.metalness] { wrap(q, edge) } }
  if c[3] < 1 { s.diffuse.contents = NSColor(srgbRed: srgb(c[0]), green: srgb(c[1]), blue: srgb(c[2]), alpha: CGFloat(c[3])); s.transparencyMode = .aOne; s.blendMode = .alpha; s.writesToDepthBuffer = false }
  if let v = nums(m["emissiveFactor"]) { s.emission.contents = NSColor(srgbRed: srgb(v[0]), green: srgb(v[1]), blue: srgb(v[2]), alpha: 1) }
  if let k = e["KHR_materials_clearcoat"] { s.clearCoat.contents = num(k["clearcoatFactor"], 0); s.clearCoatRoughness.contents = 0.03
    if let (im, edge) = pic(k["clearcoatTexture"]) { s.clearCoat.contents = channel(im, 0, num(k["clearcoatFactor"], 0)); wrap(s.clearCoat, edge) } }
  return s }
let geos: [[SCNNode]] = arr("meshes").map { ($0["primitives"] as! [[String: Any]]).map { p in
  let at = p["attributes"] as! [String: Int], pos = floats(at["POSITION"]!), nor = floats(at["NORMAL"]!), n = pos.count/3
  let ia = arr("accessors")[p["indices"] as! Int], ib = bytes(ia["bufferView"] as! Int), wide = (ia["componentType"] as! Int) == 5125
  func src(_ f: [Float], _ s: SCNGeometrySource.Semantic, _ k: Int) -> SCNGeometrySource { SCNGeometrySource(data: f.withUnsafeBytes{Data($0)}, semantic: s, vectorCount: n, usesFloatComponents: true, componentsPerVector: k, bytesPerComponent: 4, dataOffset: 0, dataStride: 4*k) }
  var S = [src(pos, .vertex, 3), src(nor, .normal, 3)]
  if let ui = at["TEXCOORD_0"] {
    let uv = floats(ui); var tan = [Float](repeating: 0, count: n*3), bit = tan
    let ix: [Int] = ib.withUnsafeBytes{ wide ? $0.bindMemory(to: UInt32.self).map{Int($0)} : $0.bindMemory(to: UInt16.self).map{Int($0)} }
    for t in stride(from: 0, to: ix.count, by: 3) { let (i, j, k) = (ix[t], ix[t+1], ix[t+2])
      let u1 = uv[j*2]-uv[i*2], v1 = uv[j*2+1]-uv[i*2+1], u2 = uv[k*2]-uv[i*2], v2 = uv[k*2+1]-uv[i*2+1], q = u1*v2-u2*v1; if abs(q) < 1e-9 { continue }
      for x in 0..<3 { let e1 = pos[j*3+x]-pos[i*3+x], e2 = pos[k*3+x]-pos[i*3+x]; let tt = (e1*v2-e2*v1)/q, bb = (e2*u1-e1*u2)/q; for z in [i, j, k] { tan[z*3+x] += tt; bit[z*3+x] += bb } } }
    var out = [Float](repeating: 0, count: n*4)
    for i in 0..<n { let N = SIMD3(nor[i*3], nor[i*3+1], nor[i*3+2]); var T = SIMD3(tan[i*3], tan[i*3+1], tan[i*3+2]); let B = SIMD3(bit[i*3], bit[i*3+1], bit[i*3+2])
      T -= N*simd_dot(N, T); T = simd_length(T) > 1e-9 ? simd_normalize(T) : SIMD3(1, 0, 0); out[i*4] = T.x; out[i*4+1] = T.y; out[i*4+2] = T.z; out[i*4+3] = simd_dot(simd_cross(N, T), B) < 0 ? 1 : -1 }
    S += [src(uv, .texcoord, 2), src(out, .tangent, 4)] }
  let g = SCNGeometry(sources: S, elements: [SCNGeometryElement(data: ib, primitiveType: .triangles, primitiveCount: (ia["count"] as! Int)/3, bytesPerIndex: wide ? 4 : 2)])
  g.materials = [mats[p["material"] as! Int]]; let nd = SCNNode(geometry: g); if !mats[p["material"] as! Int].writesToDepthBuffer { nd.renderingOrder = 5; nd.castsShadow = false }; return nd } }
let scene = SCNScene(), root = SCNNode(); scene.rootNode.addChildNode(root)
for nd in arr("nodes") { guard let m = nd["mesh"] as? Int else { continue }
  let h = SCNNode(); for g in geos[m] { h.addChildNode(g.clone()) }
  if let t = nums(nd["translation"]) { h.position = SCNVector3(t[0], t[1], t[2]) }
  if let q = nums(nd["rotation"]) { h.orientation = SCNQuaternion(q[0], q[1], q[2], q[3]) }; root.addChildNode(h) }
let W = 1024, H = 512; var px = [Float](repeating: 1, count: W*H*4)
for y in 0..<H { for x in 0..<W { let e = sin((0.5-Double(y)/Double(H)) * .pi), u = Double(x)/Double(W)*2 * .pi; var r = 0.0, g = 0.0, b = 0.0
  if e > 0 { let k = pow(e, 0.55); r = 0.75-0.60*k; g = 0.80-0.48*k; b = 0.88-0.28*k
    let cl = sin(u*3+4*e)*sin(e*9+u*2)+0.5*sin(u*11+e*17); if cl > 0.3 && e > 0.12 { let q = min(1, (cl-0.3)*1.1)*0.8; r += q; g += q; b += q*0.9 }
    let hill = 0.07+0.03*sin(u*7)+0.018*sin(u*23+1); if e < hill { r = 0.05; g = 0.06; b = 0.04 } }
  else { let k = min(1, -e*3); r = 0.13+0.04*k; g = 0.125+0.04*k; b = 0.12+0.04*k }
  let i = (y*W+x)*4; px[i] = Float(r); px[i+1] = Float(g); px[i+2] = Float(b) } }
let info = CGImageAlphaInfo.noneSkipLast.rawValue | CGBitmapInfo.floatComponents.rawValue | CGBitmapInfo.byteOrder32Little.rawValue
let env = CGContext(data: &px, width: W, height: H, bitsPerComponent: 32, bytesPerRow: W*16, space: CGColorSpace(name: CGColorSpace.extendedLinearSRGB)!, bitmapInfo: info)!.makeImage()!
scene.lightingEnvironment.contents = env; scene.lightingEnvironment.intensity = 1.5; scene.background.contents = NSColor(srgbRed: 0.74, green: 0.76, blue: 0.79, alpha: 1)
var lo = SIMD3<Double>(repeating: 9e9), hi = -lo
root.enumerateChildNodes { n, _ in if n.geometry != nil { let b = n.boundingBox; for c in [b.min, b.max] { let w = n.convertPosition(c, to: nil); let v = SIMD3(Double(w.x), Double(w.y), Double(w.z)); lo = simd_min(lo, v); hi = simd_max(hi, v) } } }
var mid = (lo+hi)/2; let rad = simd_length(hi-lo)/2
let fl = SCNFloor(); fl.reflectivity = 0; fl.firstMaterial!.lightingModel = .physicallyBased; fl.firstMaterial!.diffuse.contents = NSColor(white: 0.46, alpha: 1); fl.firstMaterial!.roughness.contents = 0.95
let fn = SCNNode(geometry: fl); fn.position.y = CGFloat(lo.y); scene.rootNode.addChildNode(fn)
let sun = SCNNode(), L = SCNLight(); sun.light = L; L.type = .directional; L.intensity = 1300; L.color = NSColor(srgbRed: 1, green: 0.96, blue: 0.9, alpha: 1); L.castsShadow = true; L.shadowMapSize = CGSize(width: 4096, height: 4096); L.shadowSampleCount = 48; L.shadowRadius = 5; L.shadowBias = 0.4; L.shadowColor = NSColor(white: 0, alpha: 0.75); L.orthographicScale = CGFloat(rad*1.5); L.automaticallyAdjustsShadowProjection = false; L.zNear = 0.1; L.zFar = CGFloat(rad*12)
let sd = simd_normalize(SIMD3(4.0, 9.0, 5.0))*rad*5 + mid; sun.position = SCNVector3(sd.x, sd.y, sd.z); sun.look(at: SCNVector3(mid.x, mid.y, mid.z), up: SCNVector3(0,1,0), localFront: SCNVector3(0,0,-1)); scene.rootNode.addChildNode(sun)
let zoom = a.count > 6 ? Double(a[6])! : 1; if a.count > 9 { mid = SIMD3(Double(a[7])!, Double(a[8])!, Double(a[9])!) }
let yaw = Double(a[3])! * .pi/180, pit = Double(a[4])! * .pi/180, size = Int(a[5])!
let cam = SCNNode(), C = SCNCamera(); cam.camera = C; C.fieldOfView = 24; C.zNear = 0.03; C.zFar = 300; C.wantsHDR = true; C.wantsExposureAdaptation = false; C.screenSpaceAmbientOcclusionIntensity = 1.6; C.screenSpaceAmbientOcclusionRadius = CGFloat(rad*0.05); C.screenSpaceAmbientOcclusionBias = 0.01
// Stand back just far enough for the whole vehicle to fill the picture, whatever its shape
let toward = SIMD3(sin(yaw)*cos(pit), sin(pit), cos(yaw)*cos(pit)), right = simd_normalize(simd_cross(SIMD3(0,1,0), toward)), up = simd_cross(toward, right)
var fit = 0.0; let tall = tan(12 * .pi/180)*0.88, wide = tall*1.5
if a.count <= 9 {
  for _ in 0..<6 {   // centre the picture on what is seen, then measure again
    var x0 = 9e9, x1 = -9e9, y0 = 9e9, y1 = -9e9; let far = max(fit, rad*2); fit = 0
    for i in 0..<8 {
      let c = SIMD3(i & 1 == 0 ? lo.x : hi.x, i & 2 == 0 ? lo.y : hi.y, i & 4 == 0 ? lo.z : hi.z) - mid
      let u = simd_dot(c, right), w = simd_dot(c, up), t = simd_dot(c, toward), k = far/(far - t)
      x0 = min(x0, u*k); x1 = max(x1, u*k); y0 = min(y0, w*k); y1 = max(y1, w*k)
      fit = max(fit, abs(u)/wide + t, abs(w)/tall + t)
    }
    mid += right*(x0 + x1)/2 + up*(y0 + y1)/2
  }
}
let dist = (a.count > 9 ? rad/sin(12 * .pi/180)*0.64 : fit)/zoom, v = toward*dist + mid
cam.position = SCNVector3(v.x, v.y, v.z); cam.look(at: SCNVector3(mid.x, mid.y, mid.z), up: SCNVector3(0,1,0), localFront: SCNVector3(0,0,-1)); scene.rootNode.addChildNode(cam)
let r = SCNRenderer(device: MTLCreateSystemDefaultDevice(), options: nil); r.scene = scene; r.pointOfView = cam
// Drawn at twice the size and shrunk, which cleans thin lines
let big = r.snapshot(atTime: 0, with: CGSize(width: size*2, height: size*4/3), antialiasingMode: .multisampling4X).cgImage(forProposedRect: nil, context: nil, hints: nil)!
let ctx = CGContext(data: nil, width: size, height: size*2/3, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
ctx.interpolationQuality = .high; ctx.draw(big, in: CGRect(x: 0, y: 0, width: size, height: size*2/3))
let jpg = a[2].hasSuffix(".jpg"), rep = NSBitmapImageRep(cgImage: ctx.makeImage()!)
try! rep.representation(using: jpg ? .jpeg : .png, properties: [.compressionFactor: 0.88])!.write(to: URL(fileURLWithPath: a[2]))
