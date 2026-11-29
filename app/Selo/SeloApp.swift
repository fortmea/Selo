import SwiftUI

@main
struct SeloApp: App {
    @State private var core = Core.shared
    /// An IPA another app handed to Selo (share sheet, Files' Open in) or a
    /// link to one (`selo://install`).
    @State private var incoming: URL?
    @State private var tab = 0

    init() {
        BackgroundRefresh.register()
    }

    var body: some Scene {
        WindowGroup {
            TabView(selection: $tab) {
                Tab("Apps", systemImage: "square.stack", value: 0) { AppsView(core: core, incoming: $incoming) }
                Tab("Sources", systemImage: "tray.full", value: 1) { CatalogView(core: core) }
                Tab("Settings", systemImage: "gearshape", value: 2) { SettingsView(core: core) }
            }
            .sheet(isPresented: .constant(core.task != nil)) { TaskView(core: core) }
            .onOpenURL(perform: open)
        }
    }

    private func open(_ url: URL) {
        if url.isFileURL {
            tab = 0
            incoming = url
            return
        }
        switch Link(url) {
        case .source(let source)?:
            tab = 1
            Task { await core.run("Adding the source", ["op": "addSource", "url": source]) }
        case .install(let link)?:
            tab = 0
            incoming = link
        case let .jit(bundleId, pid, scriptName, scriptData)?:
            var request: [String: Any] = ["op": "jitPid", "bundleId": bundleId]
            request["pid"] = pid
            request["scriptName"] = scriptName
            request["scriptData"] = scriptData
            core.returnTo = Link.returnURL(for: bundleId)
            // A newer request replaces a JIT session still running (LiveContainer
            // asks again from the app's own process).
            Task { await core.replace("JIT", request) }
        case nil:
            break
        }
    }
}
