// Offline build tool. Supply the approved illustrative Moon from the CDM shelf.
// The app and browser read only the committed 128 x 128 packed texture.
import CoreGraphics
import Foundation
import ImageIO

let n = 128
let args = CommandLine.arguments
guard args.count == 3,
      let source = CGImageSourceCreateWithURL(URL(fileURLWithPath: args[1]) as CFURL, nil),
      let art = CGImageSourceCreateImageAtIndex(source, 0, nil),
      art.width == art.height else { fatalError("Use shade.swift input.png output.bin") }
var pixels = [UInt8](repeating: 0, count: n * n)
pixels.withUnsafeMutableBytes { bytes in
    let ctx = CGContext(data: bytes.baseAddress, width: n, height: n, bitsPerComponent: 8,
                        bytesPerRow: n, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: 0)!
    ctx.interpolationQuality = .high
    ctx.draw(art, in: CGRect(x: 0, y: 0, width: n, height: n))
}
// Equalize interior values, excluding the square's dark corners.
let interior = pixels.indices.filter { i in
    let x = i % n - n/2, y = i / n - n/2
    return x*x + y*y < 61*61
}.map { pixels[$0] }.sorted()
let table = (0..<256).map { i in
    UInt8(min(15, interior.filter { Int($0) < i }.count * 16 / interior.count))
}
var packed = Data()
for k in stride(from: 0, to: pixels.count, by: 2) {
    packed.append((table[Int(pixels[k])] << 4) | table[Int(pixels[k+1])])
}
try packed.write(to: URL(fileURLWithPath: args[2]), options: .withoutOverwriting)
