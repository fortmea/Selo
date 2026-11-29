import Foundation

struct Detail: Equatable, Sendable {
    let label: String
    let value: String
}

enum Verdict: Equatable, Sendable {
    case valid([Detail])
    case invalid(String)
    case missing
}

struct DeliveredItem: Equatable, Sendable, Identifiable {
    let title: String
    let fileNames: [String]
    let verdict: Verdict
    var id: String { title }
}

/// What the installer leaves in Selo's Documents folder
/// (specs/001-minimal-selo-app/contracts/documents-folder.md).
enum Delivery {
    static let pairingFile = "Pairing.plist"
    static let certificateFile = "Certificate.p12"
    static let passwordFile = "Certificate.password"

    private static let largestPairingFile = 1_048_576

    static func check(in folder: URL, now: Date = Date()) -> [DeliveredItem] {
        [checkPairing(in: folder), checkCertificate(in: folder, now: now)]
    }

    private static func size(_ url: URL) -> Int? {
        (try? FileManager.default.attributesOfItem(atPath: url.path))?[.size] as? Int
    }

    private static func checkPairing(in folder: URL) -> DeliveredItem {
        let item = { DeliveredItem(title: "Pairing file", fileNames: [pairingFile], verdict: $0) }
        let url = folder.appending(path: pairingFile)
        guard let size = size(url) else { return item(.missing) }
        if size == 0 { return item(.invalid("The file is empty.")) }
        if size > largestPairingFile { return item(.invalid("The file is too large to be a pairing file.")) }
        guard let data = try? Data(contentsOf: url),
              let plist = try? PropertyListSerialization.propertyList(from: data, format: nil),
              let record = plist as? [String: Any] else {
            return item(.invalid("The file is not a property list."))
        }
        let dataKey = { (key: String, count: Int?) in
            (record[key] as? Data).map { count == nil || $0.count == count } ?? false
        }
        let required: [(String, Bool)] = [
            ("identifier", record["identifier"] is String),
            ("public_key", dataKey("public_key", nil)),
            ("private_key", dataKey("private_key", 32)),
            ("alt_irk", dataKey("alt_irk", 16)),
        ]
        let bad = required.filter { !$0.1 }.map(\.0)
        if !bad.isEmpty { return item(.invalid("Missing or malformed: \(bad.joined(separator: ", ")).")) }
        var details = [
            Detail(label: "File", value: pairingFile),
            Detail(label: "Size", value: "\(size) bytes"),
            Detail(label: "Host identifier", value: record["identifier"] as! String),
        ]
        if let device = record["peer_name"] as? String, !device.isEmpty {
            details.append(Detail(label: "Device", value: device))
        }
        return item(.valid(details))
    }

    private static func checkCertificate(in folder: URL, now: Date) -> DeliveredItem {
        let item = {
            DeliveredItem(title: "Signing certificate", fileNames: [certificateFile, passwordFile], verdict: $0)
        }
        let p12URL = folder.appending(path: certificateFile)
        let passwordURL = folder.appending(path: passwordFile)
        guard size(p12URL) != nil else { return item(.missing) }
        guard size(passwordURL) != nil else { return item(.invalid("The password file is missing.")) }
        guard let p12 = try? Data(contentsOf: p12URL), !p12.isEmpty else {
            return item(.invalid("The certificate file is empty."))
        }
        guard let text = try? String(contentsOf: passwordURL, encoding: .utf8) else {
            return item(.invalid("The password file is not text."))
        }
        let password = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if password.isEmpty { return item(.invalid("The password file is empty.")) }
        switch Certificate.open(p12, password: password) {
        case .failure(.wrongPassword):
            return item(.invalid("The password does not open the certificate."))
        case .failure(.unreadable):
            return item(.invalid("The file is not a certificate."))
        case .failure(.noIdentity):
            return item(.invalid("No certificate with its private key."))
        case .success(let info):
            var expires = info.expires.map { $0.formatted(date: .abbreviated, time: .shortened) } ?? "unknown"
            if let date = info.expires, date < now { expires += " (expired)" }
            return item(.valid([
                Detail(label: "Name", value: info.name),
                Detail(label: "Serial", value: info.serial),
                Detail(label: "Expires", value: expires),
            ]))
        }
    }
}
