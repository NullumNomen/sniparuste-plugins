// Text recognition plugin for Sniparuste, using the Vision framework of macOS.
// Reads a PNG from standard input and writes the text to standard output.

import Foundation
import ImageIO
import Vision

func fail(_ zh: String, _ en: String) -> Never {
    print("\(zh)\n\(en)")
    exit(1)
}

let input = FileHandle.standardInput.readDataToEndOfFile()
guard let source = CGImageSourceCreateWithData(input as CFData, nil),
      let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
else { fail("无法读取图片。", "The picture could not be read.") }

let request = VNRecognizeTextRequest()
request.recognitionLevel = .accurate
request.usesLanguageCorrection = true
let args = CommandLine.arguments
if args.count == 3, args[1] == "--lang" {
    request.recognitionLanguages = [args[2]]
} else {
    // The order decides between characters that several languages share.
    let known = (try? request.supportedRecognitionLanguages()) ?? []
    let wanted = Locale.preferredLanguages + ["zh-Hans", "ja-JP", "en-US"]
    var use: [String] = []
    for w in wanted {
        let parts = w.split(separator: "-")
        let short = w.hasPrefix("zh") ? parts.prefix(2).joined(separator: "-") : String(parts[0])
        if let k = known.first(where: { $0.hasPrefix(short) }), !use.contains(k) {
            use.append(k)
        }
    }
    request.recognitionLanguages = use
    request.automaticallyDetectsLanguage = true
}

do {
    try VNImageRequestHandler(cgImage: image).perform([request])
} catch {
    fail("识别失败：\(error.localizedDescription)", "Recognition failed.")
}

// Vision returns the lines in reading order, but may split one line with wide
// gaps into pieces: those go back together.
var lines: [(box: CGRect, text: String)] = []
for r in request.results ?? [] {
    guard let text = r.topCandidates(1).first?.string else { continue }
    let box = r.boundingBox
    if let last = lines.last, box.minX >= last.box.maxX,
       abs(box.midY - last.box.midY) < min(box.height, last.box.height) / 2 {
        lines[lines.count - 1] = (last.box.union(box), last.text + " " + text)
    } else {
        lines.append((box, text))
    }
}
print(lines.map(\.text).joined(separator: "\n"))
