import SwiftUI
import UserNotifications

/// The Apple ID, the device, signing (certificates, App IDs), what the
/// installer delivered and how Selo was installed. Checked again every time
/// Selo comes to the front.
struct SettingsView: View {
    @Environment(\.scenePhase) private var scenePhase
    let core: Core
    @State private var account: Account?
    @State private var signingIn = false
    @State private var signingOut = false
    @State private var forgetting: Account.Other?
    @State private var items: [DeliveredItem] = []
    @State private var identity: InstalledIdentity?
    @State private var device: DeviceStatus?
    @State private var selfUpdate: String?
    @State private var storage: Storage?
    @State private var pairing: URL?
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
                Section {
                    ForEach(account?.others ?? []) { other in
                        Button {
                            Task { await core.run("Apple ID", ["op": "switchAccount", "email": other.email]) }
                        } label: {
                            LabeledContent(other.email, value: other.team.map { "\($0.name) (\($0.free ? "free" : "paid"))" } ?? "")
                        }
                        .swipeActions { Button("Forget", role: .destructive) { forgetting = other } }
                    }
                    if account?.signedIn == true { Button("Add Another Apple ID") { signingIn = true } }
                } header: {
                    Text("Other Apple IDs")
                } footer: {
                    Text("Tap one to sign with it. Refreshing renews each app with the Apple ID that signed it: three apps per free Apple ID.")
                }
                Section("Signing") {
                    NavigationLink("Certificates") { CertificatesView(core: core) }
                    NavigationLink("App IDs") { AppIDsView(core: core) }
                    Button("Give LiveContainer the Certificate") { Task { await core.run("Certificate", ["op": "giveCertificate"]) } }
                }
                .disabled(account?.signedIn != true)
                Section("On this device") {
                    NavigationLink("All Apps") { DeviceAppsView(core: core) }
                    NavigationLink("Backups") { BackupsView(core: core) }
                    NavigationLink("Crash Logs") { CrashLogsView(core: core) }
                    NavigationLink("Device Log") { DeviceLogView(core: core) }
                    NavigationLink("Make a Source") { MakeSourceView(core: core) }
                }
                Section {
                    NavigationLink("JIT with LiveContainer") { JITHelpView() }
                    if let pairing { ShareLink("Export the Pairing File", item: pairing) }
                } header: {
                    Text("Companion apps")
                } footer: {
                    Text("The pairing file lets other tools (SideStore, StikDebug) reach this device.")
                }
                Section {
                    if let storage {
                        LabeledContent("IPAs of installed apps", value: storage.apps.formatted(.byteCount(style: .file)))
                        LabeledContent("Other downloads", value: storage.cache.formatted(.byteCount(style: .file)))
                        LabeledContent("Developer disk image", value: storage.ddi.formatted(.byteCount(style: .file)))
                    }
                    Button("Clear Other Downloads") {
                        Task {
                            await core.run("Clearing", ["op": "clearCache"])
                        }
                    }
                    .disabled((storage?.cache ?? 0) == 0)
                } header: {
                    Text("Storage")
                } footer: {
                    Text("IPAs of installed apps are kept so they can be signed again when their App ID or certificate changes.")
                }
                Section {
                    if let device { DeviceRows(status: device) }
                    Button("Check again") { checkDevice() }
                        .disabled(device == .checking)
                    Button("Pair Again (Experimental)") {
                        Task {
                            _ = try? await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound])
                            await core.run("Pairing", ["op": "pair"])
                        }
                    }
                } header: {
                    Text("Device")
                } footer: {
                    Text("Pair Again replaces the pairing file without rootshell, if Settings › Developer Mode lists Pair with Selo. The code comes as a notification.")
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
            .confirmationDialog("Forget \(forgetting?.email ?? "")?", isPresented: Binding(get: { forgetting != nil }, set: { if !$0 { forgetting = nil } }),
                                titleVisibility: .visible) {
                Button("Forget", role: .destructive) {
                    if let other = forgetting { Task { await core.run("Apple ID", ["op": "forgetAccount", "email": other.email]) } }
                    forgetting = nil
                }
                Button("Cancel", role: .cancel) { forgetting = nil }
            } message: {
                Text("Selo forgets its sign-in and signing key. Apps it signed stop being refreshed until you sign in with it again.")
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
        if case .success(let s) = await core.value(["op": "storage"], as: Storage.self) { storage = s }
        let folder = FileManager.default.temporaryDirectory.path
        if case .success(let file) = await core.value(["op": "exportPairing", "folder": folder], as: ExportedFile.self) {
            pairing = URL(filePath: file.path)
        }
    }

    /// One check at a time; the screen keeps answering meanwhile.
    private func checkDevice() {
        guard device != .checking else { return }
        device = .checking
        Task { device = await DeviceStatus.check(core) }
    }
}

/// How JIT works with LiveContainer on iOS 26 and later.
private struct JITHelpView: View {
    var body: some View {
        List {
            Section("Once") {
                Text("Install LiveContainer through Selo (Sources).")
                Text("LiveContainer › Settings: JIT Enabler: StikDebug. Selo answers StikDebug's link, so LiveContainer asks Selo directly. With StikDebug also installed, iOS sends the link to only one of them.")
                Text("LiveContainer › Settings: turn on Use LiveContainer's Bundle ID.")
            }
            Section("For each app") {
                Text("Long-press the app › Settings › Launch with JIT on. On A15 or M2 devices and later the app must support iOS 26 JIT; set its JIT launch script if its developer gives one.")
                Text("Tap the app: LiveContainer opens Selo, Selo serves JIT and opens LiveContainer again. Leave Selo in the background until you are done.")
            }
            Section("Without the link") {
                Text("Tap the app in LiveContainer; when it says to enable JIT, switch to Selo › Apps › LiveContainer (long-press) › Enable JIT, then switch back.")
            }
            Section("Check") {
                Text("The app opens instead of waiting. JITProbe (Whetstone) shows whether JIT is available; Settings › Share the Log shows Selo's \"jit\" lines.")
            }
        }
        .navigationTitle("JIT with LiveContainer")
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
