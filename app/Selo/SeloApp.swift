import SwiftUI

@main
struct SeloApp: App {
    @State private var core = Core.shared
    /// An IPA another app handed to Selo (share sheet, Files' Open in).
    @State private var incoming: URL?
    @State private var tab = 0

    var body: some Scene {
        WindowGroup {
            TabView(selection: $tab) {
                Tab("Apps", systemImage: "square.stack", value: 0) { AppsView(core: core, incoming: $incoming) }
                Tab("Sources", systemImage: "tray.full", value: 1) { CatalogView(core: core) }
                Tab("Settings", systemImage: "gearshape", value: 2) { SettingsView(core: core) }
            }
            .sheet(isPresented: .constant(core.task != nil)) { TaskView(core: core) }
            .onOpenURL { url in
                guard url.isFileURL else { return }
                tab = 0
                incoming = url
            }
        }
    }
}
