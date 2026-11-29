import SwiftUI
import UniformTypeIdentifiers

/// The apps Selo installed (Selo first): how long each has left, refresh,
/// update, JIT, the pairing file, delete; and installing an IPA from Files,
/// the share sheet or a link.
struct AppsView: View {
    @Environment(\.scenePhase) private var scenePhase
    let core: Core
    @Binding var incoming: URL?
    @State private var apps: [AppItem] = []
    @State private var failure: String?
    @State private var importing = false
    @State private var askingLink = false
    @State private var link = ""
    @State private var pending: PendingIPA?
    @State private var deleting: AppItem?
    @State private var seloUpdate: String?
    @State private var checked = Date.distantPast

    var body: some View {
        NavigationStack {
            List {
                if let failure {
                    Text(failure).foregroundStyle(.secondary)
                }
                if let seloUpdate {
                    Section {
                        Button("Update Selo to \(seloUpdate)") {
                            Task { await core.run("Updating Selo", ["op": "updateSelo"]) }
                        }
                    } footer: {
                        Text("Selo signs and installs its new version itself, then closes: open it again. Your apps and sign-in stay.")
                    }
                }
                let soon = apps.filter { ($0.daysLeft(now: Date()) ?? 99) < 2 }
                if !soon.isEmpty {
                    Section {
                        Button("Refresh all now") { Task { await core.run("Refreshing", ["op": "refresh"]) } }
                    } footer: {
                        Text("\(soon.map(\.name).joined(separator: ", ")) \(soon.count == 1 ? "ends" : "end") within two days.")
                    }
                }
                Section {
                    ForEach(apps) { app in
                        AppRow(app: app)
                            .swipeActions {
                                Button("Refresh") { Task { await core.run("Refreshing \(app.name)", ["op": "refresh", "bundleId": app.bundleId]) } }
                                    .tint(.blue)
                                if !app.isSelo {
                                    Button("Delete", role: .destructive) { deleting = app }
                                }
                            }
                            .contextMenu { menu(for: app) }
                    }
                } footer: {
                    Text("A free Apple ID's apps work for 7 days: refresh them before that. LocalDevVPN must be connected.")
                }
            }
            .navigationTitle("Apps")
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    Button("Refresh All") { Task { await core.run("Refreshing", ["op": "refresh"]) } }
                        .disabled(apps.isEmpty)
                }
                ToolbarItem(placement: .topBarTrailing) {
                    Menu {
                        Button("From Files", systemImage: "folder") { importing = true }
                        Button("From a Link", systemImage: "link") { askingLink = true }
                    } label: {
                        Label("Add IPA", systemImage: "plus")
                    }
                }
            }
            .refreshable { await load() }
            .fileImporter(isPresented: $importing, allowedContentTypes: [.ipa]) { result in
                if case .success(let url) = result { receive(url) }
            }
            .alert("Install from a link", isPresented: $askingLink) {
                TextField("https://…/App.ipa", text: $link)
                    .keyboardType(.URL)
                    .textInputAutocapitalization(.never)
                Button("Download") { Task { await download(link) } }
                Button("Cancel", role: .cancel) {}
            }
            .confirmationDialog("Delete \(deleting?.name ?? "")?", isPresented: Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } }),
                                titleVisibility: .visible) {
                Button("Delete", role: .destructive) {
                    if let app = deleting { Task { await core.run("Deleting \(app.name)", ["op": "delete", "bundleId": app.bundleId]) } }
                    deleting = nil
                }
                Button("Cancel", role: .cancel) { deleting = nil }
            } message: {
                Text("It is removed from this device with its data.")
            }
            .sheet(item: $pending) { ipa in
                InstallSheet(ipa: ipa) { removeExtensions in
                    pending = nil
                    Task {
                        await core.run("Installing \(ipa.info.name)",
                                       ["op": "install", "path": ipa.path.path, "removeExtensions": removeExtensions])
                    }
                }
            }
        }
        .task(id: core.changes) { await load() }
        .onChange(of: scenePhase, initial: true) { _, phase in
            if phase == .active { Task { await load(); await checkSelo() } }
        }
        .onChange(of: incoming, initial: true) { _, url in
            if let url {
                incoming = nil
                receive(url)
            }
        }
    }

    @ViewBuilder
    private func menu(for app: AppItem) -> some View {
        Button("Refresh", systemImage: "arrow.clockwise") {
            Task { await core.run("Refreshing \(app.name)", ["op": "refresh", "bundleId": app.bundleId]) }
        }
        if let update = app.update {
            Button("Update to \(update)", systemImage: "arrow.down.circle") {
                Task { await core.run("Updating \(app.name)", ["op": "update", "bundleId": app.bundleId]) }
            }
        }
        if !app.isSelo {
            Button("Enable JIT", systemImage: "bolt") {
                Task { await core.run("JIT for \(app.name)", ["op": "jit", "bundleId": app.bundleId]) }
            }
        }
        if app.readsPairing {
            Button("Give It the Pairing File", systemImage: "key") {
                Task { await core.run("Pairing file", ["op": "givePairing", "bundleId": app.bundleId]) }
            }
        }
        if app.takesCertificate {
            Button("Give It the Certificate", systemImage: "checkmark.seal") {
                Task { await core.run("Certificate", ["op": "giveCertificate"]) }
            }
        }
        if !app.isSelo {
            Button("Delete", systemImage: "trash", role: .destructive) { deleting = app }
        }
    }

    /// At most once an hour: GitHub limits unauthenticated requests.
    private func checkSelo() async {
        guard Date().timeIntervalSince(checked) > 3600 else { return }
        checked = Date()
        if case .success(let update) = await core.value(["op": "checkSelo"], as: SeloUpdate.self) {
            seloUpdate = update.latest
        }
    }

    private func load() async {
        switch await core.value(["op": "apps"], as: [AppItem].self) {
        case .success(let list):
            (apps, failure) = (list, nil)
            await Reminder.schedule(for: list)
        case .failure(let f):
            failure = f.text
        }
    }

    /// Copies a picked or shared IPA into the core's folder, then shows what it holds.
    private func receive(_ url: URL) {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        let kept = PendingIPA.newPath()
        do {
            try FileManager.default.copyItem(at: url, to: kept)
        } catch {
            failure = "That file cannot be read."
            return
        }
        Task { await inspect(kept) }
    }

    private func download(_ text: String) async {
        guard let url = URL(string: text.trimmingCharacters(in: .whitespaces)), url.scheme?.hasPrefix("http") == true else {
            failure = "A link starts with https://."
            return
        }
        failure = "Downloading…"
        do {
            let (file, response) = try await URLSession.shared.download(from: url)
            guard (response as? HTTPURLResponse).map({ (200..<300).contains($0.statusCode) }) ?? false else {
                failure = "The link did not give a file."
                return
            }
            let kept = PendingIPA.newPath()
            try FileManager.default.moveItem(at: file, to: kept)
            failure = nil
            await inspect(kept)
        } catch {
            failure = "The download failed: \(error.localizedDescription)"
        }
    }

    private func inspect(_ path: URL) async {
        switch await core.value(["op": "peek", "path": path.path], as: IPAInfo.self) {
        case .success(let info):
            pending = PendingIPA(path: path, info: info)
        case .failure(let f):
            try? FileManager.default.removeItem(at: path)
            failure = f.text
        }
    }
}

extension UTType {
    static let ipa = UTType(importedAs: "com.apple.itunes.ipa", conformingTo: .zip)
}

/// An IPA received and read, waiting for the user to install it.
struct PendingIPA: Identifiable {
    let path: URL
    let info: IPAInfo
    var id: String { path.path }

    /// A new file in the core's ipas/ folder (it keeps it for a full refresh).
    static func newPath() -> URL {
        let dir = Core.support.appending(path: "ipas")
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appending(path: "\(UUID().uuidString).ipa")
    }
}

private struct InstallSheet: View {
    let ipa: PendingIPA
    let install: (Bool) -> Void
    @State private var removeExtensions = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    LabeledContent("Name", value: ipa.info.name)
                    LabeledContent("Version", value: ipa.info.version.isEmpty ? "unknown" : ipa.info.version)
                    LabeledContent("Identifier", value: ipa.info.bundleId)
                }
                if ipa.info.removable > 0 {
                    Section {
                        Toggle("Remove extensions", isOn: $removeExtensions)
                    } footer: {
                        Text("It has \(ipa.info.extensions) extension\(ipa.info.extensions == 1 ? "" : "s"); each takes an App ID of its own (a free Apple ID has 10 a week).")
                    }
                }
            }
            .navigationTitle("Install")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) { Button("Install") { install(removeExtensions) } }
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel", role: .cancel) {
                        try? FileManager.default.removeItem(at: ipa.path)
                        install(false)
                    }
                }
            }
        }
    }
}

private struct AppRow: View {
    let app: AppItem

    var body: some View {
        HStack(spacing: 12) {
            AsyncImage(url: URL(string: app.iconURL)) { image in
                image.resizable()
            } placeholder: {
                Image(systemName: app.isSelo ? "seal.fill" : "app.fill").resizable().foregroundStyle(.tint)
            }
            .frame(width: 44, height: 44)
            .clipShape(.rect(cornerRadius: 10))
            VStack(alignment: .leading, spacing: 2) {
                Text(app.name).font(.headline)
                Text(app.version.isEmpty ? " " : app.version).font(.caption).foregroundStyle(.secondary)
                if let update = app.update {
                    Text("Update: \(update)").font(.caption).foregroundStyle(.blue)
                }
            }
            Spacer()
            Text(left).font(.subheadline).foregroundStyle(color)
        }
    }

    private var left: String {
        guard let days = app.daysLeft(now: Date()) else { return "Not refreshed yet" }
        switch days {
        case ..<0: return "Ended"
        case 0: return "Less than a day"
        case 1: return "1 day"
        default: return "\(days) days"
        }
    }

    private var color: Color {
        guard let days = app.daysLeft(now: Date()) else { return .secondary }
        return days < 2 ? .orange : .secondary
    }
}
