import Foundation
import Testing
@testable import Selo

struct DeviceStatusTests {
    private func decode(_ text: String) -> DeviceStatus {
        DeviceStatus.decode(Data(text.utf8))
    }

    @Test func connected() {
        let status = decode(#"{"ok":true,"value":{"name":"Test Device","model":"iPhone17,1","version":"27.1","developerMode":true}}"#)
        #expect(status == .connected(name: "Test Device", model: "iPhone17,1", version: "27.1", developerMode: true))
    }

    @Test func developerModeUnknown() {
        let status = decode(#"{"ok":true,"value":{"name":"A","model":"B","version":"C","developerMode":null}}"#)
        #expect(status == .connected(name: "A", model: "B", version: "C", developerMode: nil))
    }

    @Test func failed() {
        #expect(decode(#"{"ok":false,"error":"LocalDevVPN is not connected: open it and tap Connect."}"#)
            == .failed("LocalDevVPN is not connected: open it and tap Connect."))
    }

    @Test func unreadable() {
        #expect(decode("not json") == .failed("Selo could not read the answer."))
        #expect(decode("{}") == .failed("Selo could not read the answer."))
    }

    /// The real core, in the simulator: no pairing file in this app's
    /// Documents, so it answers at once without the network.
    @MainActor @Test func coreWithoutPairingFile() async {
        try? FileManager.default.removeItem(at: URL.documentsDirectory.appending(path: "Pairing.plist"))
        #expect(await DeviceStatus.check(Core.shared) == .failed("No pairing file: run the installer line in rootshell."))
    }

    /// Operations of the real core that need no network.
    @MainActor @Test func coreAnswers() async {
        let account = await Core.shared.value(["op": "account"], as: Account.self)
        #expect((try? account.get())?.signedIn == false)
        let unknown = await Core.shared.value(["op": "nothing"], as: String.self)
        #expect(unknown == .failure(Core.Failure(text: "Selo's core does not know \"nothing\".")))
        let apps = await Core.shared.value(["op": "apps"], as: [AppItem].self)
        #expect((try? apps.get())?.first?.isSelo == true)
    }
}
