// A labelled contact sheet as one JPEG, with macOS's own CoreGraphics.
//   sheet <out.jpg> <columns> <tile px> <quality> <image> <label> [<image> <label> ...]
import CoreGraphics
import CoreText
import Foundation
import ImageIO

let a = CommandLine.arguments
let columns = Int(a[2])!, tile = Int(a[3])!, quality = Double(a[4])!
let items = stride(from: 5, to: a.count - 1, by: 2).map { (a[$0], a[$0 + 1]) }
let rows = (items.count + columns - 1) / columns
let band = max(18, tile / 18)
let (w, h) = (columns * tile, rows * (tile + band))
let space = CGColorSpace(name: CGColorSpace.sRGB)!
let c = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                  bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
c.setFillColor(CGColor(red: 0.08, green: 0.1, blue: 0.1, alpha: 1))
c.fill(CGRect(x: 0, y: 0, width: w, height: h))
c.interpolationQuality = .high
let font = CTFontCreateWithName("Helvetica" as CFString, CGFloat(band) * 0.66, nil)
for (i, item) in items.enumerated() {
    let x = (i % columns) * tile, top = h - (i / columns) * (tile + band)
    if let s = CGImageSourceCreateWithURL(URL(fileURLWithPath: item.0) as CFURL, nil),
       let image = CGImageSourceCreateImageAtIndex(s, 0, nil) {
        c.draw(image, in: CGRect(x: x, y: top - band - tile, width: tile, height: tile))
    }
    let text = NSAttributedString(string: item.1, attributes: [
        NSAttributedString.Key(kCTFontAttributeName as String): font,
        NSAttributedString.Key(kCTForegroundColorAttributeName as String): CGColor(gray: 1, alpha: 1)])
    c.textPosition = CGPoint(x: x + 5, y: top - band + band / 4)
    CTLineDraw(CTLineCreateWithAttributedString(text), c)
}
let out = CGImageDestinationCreateWithURL(URL(fileURLWithPath: a[1]) as CFURL, "public.jpeg" as CFString, 1, nil)!
CGImageDestinationAddImage(out, c.makeImage()!, [kCGImageDestinationLossyCompressionQuality: quality] as CFDictionary)
CGImageDestinationFinalize(out)
