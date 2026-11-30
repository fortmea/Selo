import SwiftUI
import UniformTypeIdentifiers

/// The team's development certificates: which one Selo signs with, revoke
/// (asked first), export and import as .p12.
struct CertificatesView: View {
    let core: Core
    @State private var list: [CertificateItem]?
    @State private var failure: String?
    @State private var revoking: CertificateItem?
    @State private var exported: ExportedCertificate?
    @State private var importing = false
    @State private var picked: URL?
    @State private var password = ""

    var body: some View {
        List {
            if let failure { Text(failure).foregroundStyle(.secondary) }
            Section {
                ForEach(list ?? []) { cert in
                    VStack(alignment: .leading) {
                        HStack {
                            Text(cert.name).font(.headline)
                            if cert.current { Text("Selo signs with it").font(.caption).foregroundStyle(.green) }
                        }
                        Text("Until \(cert.expires.shownDate) · …\(cert.serial.suffix(6))").font(.caption).foregroundStyle(.secondary)
                    }
                    .swipeActions { Button("Revoke", role: .destructive) { revoking = cert } }
                }
            } footer: {
                Text("A free Apple ID has room for two. Revoking one stops the apps signed with it.")
            }
            Section {
                Button("Export Selo's Certificate") { Task { await export() } }
                Button("Import a Certificate") { importing = true }
            } footer: {
                Text("To sign with one certificate on two devices: export it on one, import it on the other.")
            }
        }
        .overlay { if list == nil && failure == nil { ProgressView() } }
        .navigationTitle("Certificates")
        .task(id: core.changes) { await load() }
        .confirmationDialog("Revoke \(revoking?.name ?? "")?", isPresented: Binding(get: { revoking != nil }, set: { if !$0 { revoking = nil } }),
                            titleVisibility: .visible) {
            Button("Revoke", role: .destructive) {
                if let cert = revoking { Task { await core.run("Revoking", ["op": "revokeCertificate", "serial": cert.serial]) } }
                revoking = nil
            }
            Button("Cancel", role: .cancel) { revoking = nil }
        } message: {
            Text("Apps signed with it stop opening until they are installed again.")
        }
        .sheet(item: Binding(get: { exported.map(Shared.init) }, set: { if $0 == nil { forgetExport() } })) { shared in
            NavigationStack {
                Form {
                    Section {
                        LabeledContent("Password", value: shared.export.password).textSelection(.enabled)
                        ShareLink(item: URL(filePath: shared.export.path))
                    } footer: {
                        Text("Keep the password with the file: the other device asks for it.")
                    }
                }
                .navigationTitle("Certificate")
                .toolbar { Button("Done") { forgetExport() } }
            }
        }
        .fileImporter(isPresented: $importing, allowedContentTypes: [UTType(filenameExtension: "p12") ?? .data]) { result in
            if case .success(let url) = result { picked = copy(url) }
        }
        .alert("The certificate's password", isPresented: Binding(get: { picked != nil }, set: { if !$0 { forgetPicked() } })) {
            SecureField("Password", text: $password)
            Button("Import") {
                if let picked {
                    let request: [String: Any] = ["op": "importCertificate", "path": picked.path, "password": password]
                    Task {
                        await core.run("Importing", request)
                        try? FileManager.default.removeItem(at: picked)
                    }
                }
                (picked, password) = (nil, "")
            }
            Button("Cancel", role: .cancel) { forgetPicked() }
        }
    }

    /// The exported .p12 holds the private key: not left in the temporary folder.
    private func forgetExport() {
        if let exported { try? FileManager.default.removeItem(atPath: exported.path) }
        exported = nil
    }

    private func forgetPicked() {
        if let picked { try? FileManager.default.removeItem(at: picked) }
        (picked, password) = (nil, "")
    }

    private struct Shared: Identifiable {
        let export: ExportedCertificate
        var id: String { export.path }
    }

    private func load() async {
        switch await core.value(["op": "certificates"], as: [CertificateItem].self) {
        case .success(let l): (list, failure) = (l, nil)
        case .failure(let f): failure = f.text
        }
    }

    private func export() async {
        let folder = FileManager.default.temporaryDirectory
        switch await core.value(["op": "exportCertificate", "folder": folder.path], as: ExportedCertificate.self) {
        case .success(let e): exported = e
        case .failure(let f): failure = f.text
        }
    }

    private func copy(_ url: URL) -> URL? {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        let target = FileManager.default.temporaryDirectory.appending(path: "import.p12")
        try? FileManager.default.removeItem(at: target)
        return (try? FileManager.default.copyItem(at: url, to: target)) == nil ? nil : target
    }
}

/// The team's App IDs: when each ends, whether an app on the device uses
/// it, and how many a free team has left.
struct AppIDsView: View {
    let core: Core
    @State private var ids: AppIDList?
    @State private var failure: String?

    var body: some View {
        List {
            if let failure { Text(failure).foregroundStyle(.secondary) }
            if let ids {
                Section {
                    ForEach(ids.list) { item in
                        VStack(alignment: .leading) {
                            Text(item.name.isEmpty ? item.identifier : item.name).font(.headline)
                            Text(item.identifier).font(.caption)
                            Text(details(item)).font(.caption).foregroundStyle(.secondary)
                        }
                    }
                } header: {
                    Text(ids.free ? "\(ids.left) of \(ids.max) left" : "Paid team: no limit")
                } footer: {
                    Text("A free Apple ID's App ID lasts 7 days from when it was made; deleting one does not give it back. An install can take the App ID of an app not on this device.")
                }
            }
        }
        .overlay { if ids == nil && failure == nil { ProgressView() } }
        .navigationTitle("App IDs")
        .task(id: core.changes) {
            switch await core.value(["op": "appIds"], as: AppIDList.self) {
            case .success(let l): (ids, failure) = (l, nil)
            case .failure(let f): failure = f.text
            }
        }
    }

    private func details(_ item: AppIDList.Item) -> String {
        let used = switch item.onDevice {
        case true?: String(localized: "on this device")
        case false?: String(localized: "not on this device")
        case nil: String(localized: "device not reached")
        }
        return item.expires > 0 ? String(localized: "Until \(item.expires.shownDate) · \(used)") : used
    }
}
