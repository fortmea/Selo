import SwiftUI

/// The Apple ID, the device, signing (certificates, App IDs), what the
/// installer delivered and how Selo was installed. Checked again every time
/// Selo comes to the front.
struct SettingsView: View {
    @Environment(\.scenePhase) private var scenePhase
    let core: Core
    @State private var account: Account?
    @State private var signingIn = false
    @State private var signingOut = false
    @State private var items: [DeliveredItem] = []
    @State private var identity: InstalledIdentity?
    @State private var device: DeviceStatus?
    @State private var selfUpdate: String?
    @State private var available: String?

    var body: some View {
        NavigationStack {
            List {
                Section {
                    if let account, account.signedIn {
                        LabeledContent("Apple ID", value: account.email ?? "")
                        if let team = account.team {
                            LabeledContent("Team", value: "\(team.name) (\(team.free ? "free" : "paid"))")
                        }
                        Button("Change Team") { Task { await core.run("Team", ["op": "chooseTeam"]) } }
                        Button("Sign Out", role: .destructive) { signingOut = true }
                    } else {
                        Button("Sign In") { signingIn = true }
                    }
                } header: {
                    Text("Apple ID")
                } footer: {
                    Text("Your password goes to Apple only; Selo never keeps it.")
                }
                Section("Signing") {
                    NavigationLink("Certificates") { CertificatesView(core: core) }
                    NavigationLink("App IDs") { AppIDsView(core: core) }
                    Button("Give LiveContainer the Certificate") { Task { await core.run("Certificate", ["op": "giveCertificate"]) } }
                }
                .disabled(account?.signedIn != true)
                Section {
                    if let device { DeviceRows(status: device) }
                    Button("Check again") { checkDevice() }
                        .disabled(device == .checking)
                } header: {
                    Text("Device")
                }
                Section {
                    ForEach(items) { ItemRow(item: $0) }
                } header: {
                    Text("Delivered by the installer")
                } footer: {
                    if !items.isEmpty, items.allSatisfy({ $0.verdict == .missing }) {
                        Text("Nothing has been delivered yet. Run the installer line in rootshell.")
                    }
                }
                Section("This app") {
                    if let identity { IdentityRows(identity: identity) }
                    Button("Check for Updates") { Task { await checkSelo() } }
                    if let selfUpdate { Text(selfUpdate).font(.footnote).foregroundStyle(.secondary) }
                    if let available {
                        Button("Update Selo to \(available)") { Task { await core.run("Updating Selo", ["op": "updateSelo"]) } }
                    }
                    let log = Core.support.appending(path: "selo.log")
                    if FileManager.default.fileExists(atPath: log.path) { ShareLink("Share the Log", item: log) }
                }
            }
            .navigationTitle("Settings")
            .sheet(isPresented: $signingIn) {
                SignInView { email, password in
                    signingIn = false
                    Task { await core.run("Signing in", ["op": "signIn", "email": email, "password": password]) }
                }
            }
            .confirmationDialog("Sign out of \(account?.email ?? "")?", isPresented: $signingOut, titleVisibility: .visible) {
                Button("Sign Out", role: .destructive) { Task { await core.run("Signing out", ["op": "signOut"]) } }
            } message: {
                Text("Installed apps keep working until they end; refreshing needs you signed in.")
            }
        }
        .onChange(of: scenePhase, initial: true) { _, phase in
            if phase == .active { refresh() }
        }
        .task(id: core.changes) { await loadAccount() }
    }

    private func refresh() {
        items = Delivery.check(in: URL.documentsDirectory)
        identity = InstalledIdentity.current()
        checkDevice()
    }

    private func checkSelo() async {
        selfUpdate = "Checking…"
        switch await core.value(["op": "checkSelo"], as: SeloUpdate.self) {
        case .success(let update):
            (selfUpdate, available) = update.latest == nil ? ("Selo \(update.current) is the newest.", nil) : (nil, update.latest)
        case .failure(let failure):
            selfUpdate = failure.text
        }
    }

    private func loadAccount() async {
        if case .success(let a) = await core.value(["op": "account"], as: Account.self) { account = a }
    }

    /// One check at a time; the screen keeps answering meanwhile.
    private func checkDevice() {
        guard device != .checking else { return }
        device = .checking
        Task { device = await DeviceStatus.check(core) }
    }
}

private struct SignInView: View {
    let signIn: (String, String) -> Void
    @Environment(\.dismiss) private var dismiss
    @State private var email = ""
    @State private var password = ""

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("Email", text: $email)
                        .textContentType(.username)
                        .keyboardType(.emailAddress)
                        .textInputAutocapitalization(.never)
                    SecureField("Password", text: $password)
                        .textContentType(.password)
                } footer: {
                    Text("A free Apple ID works; its apps last 7 days and Selo refreshes them.")
                }
            }
            .navigationTitle("Apple ID")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Sign In") { signIn(email, password) }.disabled(email.isEmpty || password.isEmpty)
                }
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            }
        }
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
