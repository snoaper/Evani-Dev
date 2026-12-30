// view in.bin out.png yaw pitch size [zoom] [cx cy cz]
import Foundation; import SceneKit; import Metal; import AppKit
let a = CommandLine.arguments
let d = try! Data(contentsOf: URL(fileURLWithPath: a[1])); var p = 0
func i32() -> Int { let v = d.subdata(in: p..<p+4).withUnsafeBytes{$0.loadUnaligned(as: Int32.self)}; p += 4; return Int(v) }
func f32() -> Float { let v = d.subdata(in: p..<p+4).withUnsafeBytes{$0.loadUnaligned(as: Float.self)}; p += 4; return v }
let scene = SCNScene(); let root = SCNNode(); scene.rootNode.addChildNode(root)
for _ in 0..<i32() {
  let c = (0..<8).map{_ in f32()}  // r g b rough metal alpha emit coat
  let nv = i32(), nt = i32()
  let vd = d.subdata(in: p..<p+nv*12); p += nv*12; let nd = d.subdata(in: p..<p+nv*12); p += nv*12
  let td = d.subdata(in: p..<p+nt*12); p += nt*12
  let g = SCNGeometry(sources: [SCNGeometrySource(data: vd, semantic: .vertex, vectorCount: nv, usesFloatComponents: true, componentsPerVector: 3, bytesPerComponent: 4, dataOffset: 0, dataStride: 12), SCNGeometrySource(data: nd, semantic: .normal, vectorCount: nv, usesFloatComponents: true, componentsPerVector: 3, bytesPerComponent: 4, dataOffset: 0, dataStride: 12)], elements: [SCNGeometryElement(data: td, primitiveType: .triangles, primitiveCount: nt, bytesPerIndex: 4)])
  let m = SCNMaterial(); m.lightingModel = .physicallyBased
  m.diffuse.contents = NSColor(srgbRed: CGFloat(c[0]), green: CGFloat(c[1]), blue: CGFloat(c[2]), alpha: 1)
  m.roughness.contents = c[3]; m.metalness.contents = c[4]
  if c[5] < 1 { m.transparency = CGFloat(c[5]); m.transparencyMode = .dualLayer; m.isDoubleSided = true }
  if c[6] > 0 { m.emission.contents = NSColor(srgbRed: CGFloat(c[0]*c[6]), green: CGFloat(c[1]*c[6]), blue: CGFloat(c[2]*c[6]), alpha: 1) }
  if c[7] > 0 { m.clearCoat.contents = c[7]; m.clearCoatRoughness.contents = 0.03 }
  g.materials = [m]; root.addChildNode(SCNNode(geometry: g))
}
// Sky, horizon and ground, so paint has something to reflect
let W = 1024, H = 512
var px = [UInt8](repeating: 255, count: W*H*4)
for y in 0..<H { for x in 0..<W {
  let e = 1 - 2*Double(y)/Double(H); let u = Double(x)/Double(W)
  var r = 0.0, g = 0.0, b = 0.0
  if e > 0 { let k = pow(e, 0.5); r = 0.93-0.6*k; g = 0.95-0.42*k; b = 0.98-0.2*k
    let hill = 0.05+0.025*sin(u*40)+0.02*sin(u*97+1); if e < hill { r = 0.13; g = 0.16; b = 0.11 }
    let cl = sin(u*25+3*e)*sin(e*14+u*9); if cl > 0.35 && e > 0.15 { let q = (cl-0.35)*1.2; r += q; g += q; b += q*0.6 } }
  else { let k = min(1, -e*3); r = 0.36+0.05*k; g = 0.35+0.05*k; b = 0.34+0.05*k }
  let i = (y*W+x)*4; px[i] = UInt8(max(0,min(1,r))*255); px[i+1] = UInt8(max(0,min(1,g))*255); px[i+2] = UInt8(max(0,min(1,b))*255) } }
let cg = CGContext(data: &px, width: W, height: H, bitsPerComponent: 8, bytesPerRow: W*4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!.makeImage()!
scene.lightingEnvironment.contents = cg; scene.lightingEnvironment.intensity = 1.8; scene.background.contents = NSColor(white: 0.78, alpha: 1)
let (lo, hi) = root.boundingBox; root.eulerAngles.x = -.pi/2
var mid = SCNVector3((lo.x+hi.x)/2, (lo.y+hi.y)/2, (lo.z+hi.z)/2)
let rad = Double(sqrt(pow(hi.x-lo.x,2)+pow(hi.y-lo.y,2)+pow(hi.z-lo.z,2)))/2
let fl = SCNFloor(); fl.reflectivity = 0; fl.firstMaterial!.lightingModel = .physicallyBased; fl.firstMaterial!.diffuse.contents = NSColor(white: 0.42, alpha: 1); fl.firstMaterial!.roughness.contents = 0.9
let fn = SCNNode(geometry: fl); fn.position.y = lo.z; scene.rootNode.addChildNode(fn)
let sun = SCNNode(); sun.light = SCNLight(); sun.light!.type = .directional; sun.light!.intensity = 900; sun.light!.castsShadow = true; sun.light!.shadowMapSize = CGSize(width: 4096, height: 4096); sun.light!.shadowSampleCount = 32; sun.light!.shadowRadius = 6; sun.light!.shadowMode = .forward; sun.light!.shadowColor = NSColor(white: 0, alpha: 0.7); sun.light!.orthographicScale = CGFloat(rad*1.6); sun.light!.automaticallyAdjustsShadowProjection = true; sun.light!.maximumShadowDistance = CGFloat(rad*8)
let zoom = a.count > 6 ? Double(a[6])! : 1; if a.count > 9 { mid = SCNVector3(Double(a[7])!, Double(a[8])!, Double(a[9])!) }
let yaw = Double(a[3])! * .pi/180, pit = Double(a[4])! * .pi/180, size = Int(a[5])!
sun.position = SCNVector3(3, 8, -4); sun.look(at: SCNVector3(0,0,0), up: SCNVector3(0,1,0), localFront: SCNVector3(0,0,-1)); scene.rootNode.addChildNode(sun)
let cam = SCNNode(); cam.camera = SCNCamera(); cam.camera!.fieldOfView = 24; cam.camera!.zNear = 0.05; cam.camera!.zFar = 200; cam.camera!.wantsHDR = true; cam.camera!.wantsExposureAdaptation = false
cam.camera!.screenSpaceAmbientOcclusionIntensity = 1.4; cam.camera!.screenSpaceAmbientOcclusionRadius = 0.12
let dist = rad/sin(12 * .pi/180)*0.62/zoom
cam.position = SCNVector3(Double(mid.x)+cos(yaw)*cos(pit)*dist, Double(mid.z)+sin(pit)*dist, -Double(mid.y)-sin(yaw)*cos(pit)*dist)
cam.look(at: SCNVector3(mid.x, mid.z, -mid.y), up: SCNVector3(0,1,0), localFront: SCNVector3(0,0,-1)); scene.rootNode.addChildNode(cam)
let r = SCNRenderer(device: MTLCreateSystemDefaultDevice(), options: nil); r.scene = scene; r.pointOfView = cam
let img = r.snapshot(atTime: 0, with: CGSize(width: size, height: size*2/3), antialiasingMode: .multisampling4X)
let rep = NSBitmapImageRep(data: img.tiffRepresentation!)!; try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: a[2]))
