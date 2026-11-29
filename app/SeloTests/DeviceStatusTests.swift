import Foundation
import Testing
@testable import Selo

struct DeviceStatusTests {
    private func decode(_ text: String) -> DeviceStatus {
        DeviceStatus.decode(Data(text.utf8))
    }

    @Test func connected() {
        let status = decode(#"{"connected":true,"name":"Test Device","model":"iPhone17,1","version":"27.1","developerMode":true}"#)
        #expect(status == .connected(name: "Test Device", model: "iPhone17,1", version: "27.1", developerMode: true))
    }

    @Test func developerModeUnknown() {
        let status = decode(#"{"connected":true,"name":"A","model":"B","version":"C","developerMode":null}"#)
        #expect(status == .connected(name: "A", model: "B", version: "C", developerMode: nil))
    }

    @Test func failed() {
        #expect(decode(#"{"connected":false,"error":"LocalDevVPN is not connected: open it and tap Connect."}"#)
            == .failed("LocalDevVPN is not connected: open it and tap Connect."))
    }

    @Test func unreadable() {
        #expect(decode("not json") == .failed("Selo could not read the answer."))
        #expect(decode("{}") == .failed("Selo could not read the answer."))
    }

    /// The real core, in the simulator: no pairing file in this app's
    /// Documents, so it answers at once without the network.
    @Test func coreWithoutPairingFile() async {
        try? FileManager.default.removeItem(at: URL.documentsDirectory.appending(path: "Pairing.plist"))
        #expect(await DeviceStatus.check() == .failed("No pairing file: run the installer line in rootshell."))
    }
}
