import SwiftUI

/// Every app on the device, whoever installed it (032): Selo can back up
/// its data, delete it, and keep refreshing one the user's team signed.
struct DeviceAppsView: View {
    let core: Core
    @State private var apps: [DeviceApp]?
    @State private var failure: String?
    @State private var deleting: DeviceApp?

    var body: some View {
        List {
            if let failure { Text(failure).foregroundStyle(.secondary) }
            ForEach(apps ?? []) { app in
                VStack(alignment: .leading, spacing: 2) {
                    Text(app.name).font(.headline)
                    Text(app.bundleId).font(.caption)
                    Text(details(app)).font(.caption).foregroundStyle(.secondary)
                }
                .contextMenu {
                    if app.ours && !app.managed {
                        Button("Keep It Refreshed", systemImage: "arrow.clockwise") {
                            Task { await core.run("Adopting \(app.name)", ["op": "adopt", "bundleId": app.bundleId]) }
                        }
                    }
                    if !app.appStore {
                        Button("Back Up Data", systemImage: "externaldrive") {
                            Task { await core.run("Backing up \(app.name)", ["op": "backup", "bundleId": app.bundleId]) }
                        }
                    }
                    Button("Delete", systemImage: "trash", role: .destructive) { deleting = app }
                }
            }
        }
        .overlay { if apps == nil && failure == nil { ProgressView() } }
        .navigationTitle("All Apps")
        .refreshable { await load() }
        .task(id: core.changes) { await load() }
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
    }

    private func details(_ app: DeviceApp) -> String {
        let who = app.appStore ? "App Store" : app.managed ? "Selo"
            : app.ours ? String(localized: "your team (\(app.team))")
            : app.team.isEmpty ? String(localized: "unknown") : String(localized: "team \(app.team)")
        let size = app.size > 0 ? " · \(app.size.formatted(.byteCount(style: .file)))" : ""
        return "\(app.version.isEmpty ? "" : app.version + " · ")\(who)\(size)"
    }

    private func load() async {
        switch await core.value(["op": "deviceApps"], as: [DeviceApp].self) {
        case .success(let list): (apps, failure) = (list, nil)
        case .failure(let f): failure = f.text
        }
    }
}

/// Backups of apps' data (030): share, restore into the app, delete.
struct BackupsView: View {
    let core: Core
    @State private var files: [SavedFile] = []

    var body: some View {
        List {
            Section {
                ForEach(files) { file in
                    VStack(alignment: .leading) {
                        Text(file.name).font(.subheadline)
                        Text(file.size.formatted(.byteCount(style: .file))).font(.caption).foregroundStyle(.secondary)
                    }
                    .contextMenu {
                        ShareLink(item: URL(filePath: file.path))
                        if let app = bundleId(of: file) {
                            Button("Restore into \(app)", systemImage: "arrow.uturn.backward") {
                                Task { await core.run("Restoring", ["op": "restore", "bundleId": app, "path": file.path]) }
                            }
                        }
                    }
                    .swipeActions {
                        Button("Delete", role: .destructive) {
                            Task {
                                _ = await core.value(["op": "deleteBackup", "name": file.name], as: Core.Message.self)
                                await load()
                            }
                        }
                    }
                }
            } footer: {
                Text("Back up an app from its menu in Apps or All Apps. Restoring writes the backup's files over the app's; close the app first.")
            }
        }
        .navigationTitle("Backups")
        .task(id: core.changes) { await load() }
    }

    /// Backups are named <identifier>-<date>-<time>.zip.
    private func bundleId(of file: SavedFile) -> String? {
        let parts = file.name.replacingOccurrences(of: ".zip", with: "").split(separator: "-")
        return parts.count > 4 ? parts.dropLast(4).joined(separator: "-") : nil
    }

    private func load() async {
        if case .success(let list) = await core.value(["op": "backups"], as: [SavedFile].self) { files = list }
    }
}

/// The device's crash reports (031): read, share, delete.
struct CrashLogsView: View {
    let core: Core
    @State private var logs: [CrashLog]?
    @State private var failure: String?

    var body: some View {
        List {
            if let failure { Text(failure).foregroundStyle(.secondary) }
            ForEach(logs ?? []) { log in
                NavigationLink {
                    CrashLogText(core: core, log: log)
                } label: {
                    VStack(alignment: .leading) {
                        Text(log.name).font(.subheadline)
                        Text(log.size.formatted(.byteCount(style: .file))).font(.caption).foregroundStyle(.secondary)
                    }
                }
                .swipeActions {
                    Button("Delete", role: .destructive) {
                        Task {
                            _ = await core.value(["op": "deleteCrashLog", "path": log.path], as: Core.Message.self)
                            await load()
                        }
                    }
                }
            }
        }
        .overlay { if logs == nil && failure == nil { ProgressView() } }
        .navigationTitle("Crash Logs")
        .refreshable { await load() }
        .task { await load() }
    }

    private func load() async {
        switch await core.value(["op": "crashLogs"], as: [CrashLog].self) {
        case .success(let list): (logs, failure) = (list.reversed(), nil)
        case .failure(let f): failure = f.text
        }
    }
}

private struct CrashLogText: View {
    let core: Core
    let log: CrashLog
    @State private var report: CrashText?
    @State private var failure: String?

    var body: some View {
        ScrollView {
            Text(report?.text ?? failure ?? "")
                .font(.caption.monospaced())
                .textSelection(.enabled)
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding()
        }
        .overlay { if report == nil && failure == nil { ProgressView() } }
        .navigationTitle(log.name)
        .navigationBarTitleDisplayMode(.inline)
        .toolbar { if let report { ShareLink(item: URL(filePath: report.path)) } }
        .task {
            switch await core.value(["op": "crashLog", "path": log.path], as: CrashText.self) {
            case .success(let r): report = r
            case .failure(let f): failure = f.text
            }
        }
    }
}

/// The device's log, recorded until the user stops it (031).
struct DeviceLogView: View {
    let core: Core
    @State private var filter = ""
    @State private var files: [SavedFile] = []

    var body: some View {
        List {
            Section {
                TextField("Only lines with… (optional)", text: $filter)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                Button("Record") { Task { await core.run("Device log", ["op": "recordLog", "filter": filter]) } }
            } footer: {
                Text("Selo records what the device logs until you tap Stop. Type an app's name to keep only its lines.")
            }
            Section("Recorded") {
                ForEach(files) { file in
                    ShareLink(item: URL(filePath: file.path)) {
                        VStack(alignment: .leading) {
                            Text(file.name).font(.subheadline)
                            Text(file.size.formatted(.byteCount(style: .file))).font(.caption).foregroundStyle(.secondary)
                        }
                    }
                    .swipeActions {
                        Button("Delete", role: .destructive) {
                            Task {
                                _ = await core.value(["op": "deleteLog", "name": file.name], as: Core.Message.self)
                                await load()
                            }
                        }
                    }
                }
            }
        }
        .navigationTitle("Device Log")
        .task(id: core.changes) { await load() }
    }

    private func load() async {
        if case .success(let list) = await core.value(["op": "logs"], as: [SavedFile].self) { files = list }
    }
}

/// An AltSource made of apps Selo keeps the IPAs of (034).
struct MakeSourceView: View {
    let core: Core
    @State private var apps: [AppItem] = []
    @State private var chosen: Set<String> = []
    @State private var name = ""
    @State private var link = ""
    @State private var identifier = ""
    @State private var made: URL?
    @State private var failure: String?

    var body: some View {
        Form {
            Section {
                TextField("Name", text: $name)
                TextField("https://example.com/source", text: $link)
                    .keyboardType(.URL)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                TextField("Identifier (optional)", text: $identifier)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
            } footer: {
                Text("The link is the folder where you will put the source on a web server: its apps.json and the IPAs.")
            }
            Section("Apps") {
                ForEach(apps.filter { !$0.isSelo }) { app in
                    Toggle(app.name, isOn: Binding(get: { chosen.contains(app.bundleId) },
                                                   set: { if $0 { chosen.insert(app.bundleId) } else { chosen.remove(app.bundleId) } }))
                }
            }
            Section {
                Button("Make the Source") { Task { await make() } }
                    .disabled(name.isEmpty || link.isEmpty || chosen.isEmpty)
                if let made { ShareLink("Save the Folder…", item: made) }
                if let failure { Text(failure).foregroundStyle(.secondary) }
            }
        }
        .navigationTitle("Make a Source")
        .task {
            if case .success(let list) = await core.value(["op": "apps"], as: [AppItem].self) { apps = list }
        }
    }

    private func make() async {
        let folder = FileManager.default.temporaryDirectory.appending(path: "Sources").path
        let request: [String: Any] = ["op": "makeSource", "name": name, "url": link, "identifier": identifier,
                                      "bundleIds": Array(chosen), "folder": folder]
        switch await core.value(request, as: ExportedFile.self) {
        case .success(let file): (made, failure) = (URL(filePath: file.path), nil)
        case .failure(let f): (made, failure) = (nil, f.text)
        }
    }
}
