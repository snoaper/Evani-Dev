// sheet out.png columns width a.png b.png ... : tiles pictures into one sheet, for quick checks
import AppKit
let a = CommandLine.arguments, cols = Int(a[2])!, w = Int(a[3])!, files = Array(a[4...])
let ims = files.compactMap { NSImage(contentsOfFile: $0)?.cgImage(forProposedRect: nil, context: nil, hints: nil) }
let h = w * ims[0].height / ims[0].width, rows = (ims.count + cols - 1) / cols
let c = CGContext(data: nil, width: w * cols, height: h * rows, bitsPerComponent: 8, bytesPerRow: 0,
                  space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
c.interpolationQuality = .high
for (i, m) in ims.enumerated() { c.draw(m, in: CGRect(x: i % cols * w, y: h * (rows - 1 - i / cols), width: w, height: h)) }
let r = NSBitmapImageRep(cgImage: c.makeImage()!)
try! r.representation(using: a[1].hasSuffix("jpg") ? .jpeg : .png, properties: [.compressionFactor: 0.88])!.write(to: URL(fileURLWithPath: a[1]))
