import Foundation

/// Just enough DER to read a certificate's expiry: iOS has no public API for
/// a certificate's validity dates.
enum DER {
    struct Node {
        let tag: UInt8
        let content: ArraySlice<UInt8>
    }

    /// The first node in `bytes` and what follows it, or nil when malformed.
    static func read(_ bytes: ArraySlice<UInt8>) -> (node: Node, rest: ArraySlice<UInt8>)? {
        var i = bytes.startIndex
        guard i < bytes.endIndex else { return nil }
        let tag = bytes[i]
        i += 1
        guard i < bytes.endIndex else { return nil }
        var length = Int(bytes[i])
        i += 1
        if length & 0x80 != 0 {
            let count = length & 0x7f
            guard (1...4).contains(count), bytes.endIndex - i >= count else { return nil }
            length = bytes[i..<i + count].reduce(0) { $0 << 8 | Int($1) }
            i += count
        }
        guard bytes.endIndex - i >= length else { return nil }
        return (Node(tag: tag, content: bytes[i..<i + length]), bytes[(i + length)...])
    }

    /// The nodes directly inside `content`.
    static func children(_ content: ArraySlice<UInt8>) -> [Node]? {
        var nodes: [Node] = []
        var rest = content
        while !rest.isEmpty {
            guard let (node, next) = read(rest) else { return nil }
            nodes.append(node)
            rest = next
        }
        return nodes
    }

    /// Certificate → TBSCertificate → validity → notAfter.
    static func certificateNotAfter(_ der: Data) -> Date? {
        let sequence: UInt8 = 0x30
        guard let (certificate, _) = read(Array(der)[...]), certificate.tag == sequence,
              let tbs = children(certificate.content)?.first, tbs.tag == sequence,
              var fields = children(tbs.content) else { return nil }
        if fields.first?.tag == 0xa0 { fields.removeFirst() } // [0] version
        // serial, signature algorithm, issuer, validity
        guard fields.count > 3, fields[3].tag == sequence,
              let validity = children(fields[3].content), validity.count == 2 else { return nil }
        return time(tag: validity[1].tag, validity[1].content)
    }

    /// UTCTime (0x17, YYMMDDHHMMSSZ) or GeneralizedTime (0x18, YYYYMMDDHHMMSSZ).
    static func time(tag: UInt8, _ content: ArraySlice<UInt8>) -> Date? {
        guard let text = String(bytes: content, encoding: .ascii), text.hasSuffix("Z") else { return nil }
        let digits = Array(text.dropLast())
        guard digits.allSatisfy(\.isNumber) else { return nil }
        let number = { (from: Int, count: Int) in Int(String(digits[from..<from + count]))! }
        let year: Int
        let rest: Int
        switch (tag, digits.count) {
        case (0x17, 12):
            let yy = number(0, 2)
            year = yy < 50 ? 2000 + yy : 1900 + yy
            rest = 2
        case (0x18, 14):
            year = number(0, 4)
            rest = 4
        default:
            return nil
        }
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = TimeZone(identifier: "UTC")!
        return calendar.date(from: DateComponents(
            year: year, month: number(rest, 2), day: number(rest + 2, 2),
            hour: number(rest + 4, 2), minute: number(rest + 6, 2), second: number(rest + 8, 2)))
    }
}
