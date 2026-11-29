import SwiftUI

/// The one screen: what the installer delivered and how Selo was installed.
/// Checked again every time Selo comes to the front.
struct StatusView: View {
    @Environment(\.scenePhase) private var scenePhase
    @State private var items: [DeliveredItem] = []
    @State private var identity: InstalledIdentity?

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
