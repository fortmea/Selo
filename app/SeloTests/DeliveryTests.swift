import Foundation
import Testing
@testable import Selo

struct DeliveryTests {
    private func pairing(_ folder: URL) -> DeliveredItem {
        Delivery.check(in: folder)[0]
    }

    private func certificate(_ folder: URL, now: Date = Date(timeIntervalSince1970: 1_800_000_000)) -> DeliveredItem {
        Delivery.check(in: folder, now: now)[1]
    }

    private func value(_ label: String, in item: DeliveredItem) -> String? {
        guard case .valid(let details) = item.verdict else { return nil }
        return details.first { $0.label == label }?.value
    }

    // MARK: Pairing file

    @Test func pairingValid() throws {
        let item = pairing(Fixtures.folder(["Pairing.plist": "test-pairing-valid.plist"]))
        let fixture = try #require(PropertyListSerialization.propertyList(
            from: Fixtures.data("test-pairing-valid.plist"), format: nil) as? [String: Any])
        #expect(value("File", in: item) == "Pairing.plist")
        #expect(value("Size", in: item) == "\(Fixtures.data("test-pairing-valid.plist").count) bytes")
        #expect(value("Host identifier", in: item) == fixture["identifier"] as? String)
        #expect(value("Device", in: item) == "Test Device")
    }

    @Test func pairingMissing() {
        let item = pairing(Fixtures.folder())
        #expect(item.verdict == .missing)
        #expect(item.fileNames == ["Pairing.plist"])
    }

    @Test func pairingEmpty() throws {
        let folder = Fixtures.folder()
        try Data().write(to: folder.appending(path: "Pairing.plist"))
        #expect(pairing(folder).verdict == .invalid("The file is empty."))
    }

    @Test func pairingTooLarge() throws {
        let folder = Fixtures.folder()
        try Data(count: 1_048_577).write(to: folder.appending(path: "Pairing.plist"))
        #expect(pairing(folder).verdict == .invalid("The file is too large to be a pairing file."))
    }

    @Test func pairingNotPlist() {
        let item = pairing(Fixtures.folder(["Pairing.plist": "test-pairing-not-plist.plist"]))
        #expect(item.verdict == .invalid("The file is not a property list."))
    }

    @Test func pairingMissingKeys() {
        let item = pairing(Fixtures.folder(["Pairing.plist": "test-pairing-missing-keys.plist"]))
        #expect(item.verdict == .invalid("Missing or malformed: private_key, alt_irk."))
    }

    @Test func pairingSecretsNotShown() throws {
        let item = pairing(Fixtures.folder(["Pairing.plist": "test-pairing-valid.plist"]))
        let fixture = try #require(PropertyListSerialization.propertyList(
            from: Fixtures.data("test-pairing-valid.plist"), format: nil) as? [String: Any])
        let key = try #require(fixture["private_key"] as? Data)
        guard case .valid(let details) = item.verdict else { Issue.record("not valid"); return }
        let shown = details.map(\.value).joined(separator: " ")
        #expect(!shown.contains(key.base64EncodedString()))
        #expect(!shown.lowercased().contains(key.map { String(format: "%02x", $0) }.joined()))
    }

    // MARK: Signing certificate

    private let certFiles = ["Certificate.p12": "test-cert.p12", "Certificate.password": "test-cert.password"]

    @Test func certificateValid() {
        let item = certificate(Fixtures.folder(certFiles))
        #expect(value("Name", in: item) == "Selo Test")
        #expect(value("Serial", in: item) == "6BA576F07C6E0A3121DEC9B6CE96D5C0C9FD6168")
        let expiry = Date(timeIntervalSince1970: 1_893_456_000) // 2030-01-01T00:00:00Z
        #expect(value("Expires", in: item) == expiry.formatted(date: .abbreviated, time: .shortened))
    }

    @Test func certificateExpired() {
        let after = Date(timeIntervalSince1970: 1_900_000_000)
        let item = certificate(Fixtures.folder(certFiles), now: after)
        #expect(value("Expires", in: item)?.hasSuffix("(expired)") == true)
    }

    @Test func certificateMissing() {
        let item = certificate(Fixtures.folder())
        #expect(item.verdict == .missing)
        #expect(item.fileNames == ["Certificate.p12", "Certificate.password"])
    }

    @Test func passwordFileMissing() {
        let item = certificate(Fixtures.folder(["Certificate.p12": "test-cert.p12"]))
        #expect(item.verdict == .invalid("The password file is missing."))
    }

    @Test func certificateEmpty() throws {
        let folder = Fixtures.folder(["Certificate.password": "test-cert.password"])
        try Data().write(to: folder.appending(path: "Certificate.p12"))
        #expect(certificate(folder).verdict == .invalid("The certificate file is empty."))
    }

    @Test func wrongPassword() throws {
        let folder = Fixtures.folder(["Certificate.p12": "test-cert.p12"])
        try Data("not-the-password".utf8).write(to: folder.appending(path: "Certificate.password"))
        #expect(certificate(folder).verdict == .invalid("The password does not open the certificate."))
    }

    @Test func passwordWhitespaceIgnored() throws {
        let folder = Fixtures.folder(["Certificate.p12": "test-cert.p12"])
        try Data("  test-password \n\n".utf8).write(to: folder.appending(path: "Certificate.password"))
        #expect(value("Name", in: certificate(folder)) == "Selo Test")
    }

    @Test func passwordNotShown() {
        guard case .valid(let details) = certificate(Fixtures.folder(certFiles)).verdict else {
            Issue.record("not valid"); return
        }
        #expect(!details.map(\.value).joined().contains("test-password"))
    }
}
