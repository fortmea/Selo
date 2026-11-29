import SwiftUI

/// The one screen: what the installer delivered and how Selo was installed.
/// Checked again every time Selo comes to the front.
struct StatusView: View {
    @Environment(\.scenePhase) private var scenePhase
    @State private var items: [DeliveredItem] = []
    @State private var identity: InstalledIdentity?
    @State private var device: DeviceStatus?

    var body: some View {
        NavigationStack {
            List {
                Section {
                    ForEach(items) { ItemRow(item: $0) }
                } header: {
                    Text("Delivered by the installer")
                } footer: {
                    if !items.isEmpty, items.allSatisfy({ $0.verdict == .missing }) {
                        Text("Nothing has been delivered yet. Run the installer line in rootshell.")
                    }
                }
                Section {
                    if let device { DeviceRows(status: device) }
                    Button("Check again") { checkDevice() }
                        .disabled(device == .checking)
                } header: {
                    Text("Device")
                }
                if let identity {
                    Section("This app") { IdentityRows(identity: identity) }
                }
            }
            .navigationTitle("Selo")
        }
        .onChange(of: scenePhase, initial: true) { _, phase in
            if phase == .active { refresh() }
        }
    }

    private func refresh() {
        items = Delivery.check(in: URL.documentsDirectory)
        identity = InstalledIdentity.current()
        checkDevice()
    }

    /// One check at a time; the screen keeps answering meanwhile.
    private func checkDevice() {
        guard device != .checking else { return }
        device = .checking
        Task { device = await DeviceStatus.check() }
    }
}

private struct ItemRow: View {
    let item: DeliveredItem

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Label(item.title, systemImage: symbol)
                .font(.headline)
                .foregroundStyle(color)
            switch item.verdict {
            case .valid(let details):
                ForEach(details, id: \.label) { LabeledContent($0.label, value: $0.value) }
            case .invalid(let reason):
                Text(reason)
            case .missing:
                Text("Missing: \(item.fileNames.joined(separator: ", "))")
            }
        }
        .font(.subheadline)
        .padding(.vertical, 4)
    }

    private var symbol: String {
        switch item.verdict {
        case .valid: "checkmark.circle.fill"
        case .invalid: "exclamationmark.triangle.fill"
        case .missing: "questionmark.circle"
        }
    }

    private var color: Color {
        switch item.verdict {
        case .valid: .green
        case .invalid: .orange
        case .missing: .secondary
        }
    }
}

private struct IdentityRows: View {
    let identity: InstalledIdentity

    var body: some View {
        LabeledContent("Identifier", value: identity.identifier)
        LabeledContent("Team", value: identity.profile?.team ?? "unknown")
        LabeledContent("Version", value: "\(identity.version) (\(identity.build))")
        LabeledContent("Expires", value: expires)
    }

    private var expires: String {
        guard let date = identity.profile?.expires else { return "unknown" }
        let days = InstalledIdentity.daysLeft(until: date, now: Date())
        return "\(date.formatted(date: .abbreviated, time: .shortened)), \(days) day\(days == 1 ? "" : "s") left"
    }
}

private struct DeviceRows: View {
    let status: DeviceStatus

    var body: some View {
        switch status {
        case .checking:
            HStack {
                ProgressView()
                Text("Checking the connection…")
            }
        case let .connected(name, model, version, developerMode):
            Label("Connected", systemImage: "checkmark.circle.fill")
                .foregroundStyle(.green)
            LabeledContent("Name", value: name)
            LabeledContent("Model", value: model)
            LabeledContent("System", value: version.isEmpty ? "unknown" : version)
            LabeledContent("Developer Mode", value: developerMode.map { $0 ? "On" : "Off" } ?? "unknown")
        case .failed(let reason):
            Label("Not connected", systemImage: "exclamationmark.triangle.fill")
                .foregroundStyle(.orange)
            Text(reason)
        }
    }
}
