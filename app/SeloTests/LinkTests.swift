import Foundation
import Testing
@testable import Selo

struct LinkTests {
    @Test func liveContainerAsksForJIT() {
        let link = Link(URL(string: "stikdebug://enable-jit?bundle-id=com.kdt.livecontainer.T&pid=412&script-data=bG9nKDEp")!)
        #expect(link == .jit(bundleId: "com.kdt.livecontainer.T", pid: 412, scriptName: nil, scriptData: "bG9nKDEp"))
        #expect(Link.returnURL(for: "com.kdt.livecontainer.T") == URL(string: "livecontainer://"))
        let named = Link(URL(string: "selo://jit?bundle-id=a.b&pid=7&script-name=universal.js")!)
        #expect(named == .jit(bundleId: "a.b", pid: 7, scriptName: "universal.js", scriptData: nil))
        // What LiveContainer opens first: itself only.
        #expect(Link(URL(string: "stikjit://enable-jit?bundle-id=com.kdt.livecontainer.T")!)
            == .jit(bundleId: "com.kdt.livecontainer.T", pid: nil, scriptName: nil, scriptData: nil))
        #expect(Link(URL(string: "stikjit://enable-jit?pid=4")!) == nil)
    }

    @Test func sourcesAndInstalls() {
        #expect(Link(URL(string: "selo://source?url=https://x.io/apps.json")!) == .source("https://x.io/apps.json"))
        #expect(Link(URL(string: "selo://install?url=https%3A%2F%2Fx.io%2FA.ipa")!) == .install(URL(string: "https://x.io/A.ipa")!))
        #expect(Link(URL(string: "selo://install?url=file:///etc/passwd")!) == nil)
        #expect(Link(URL(string: "selo://other")!) == nil)
    }
}
