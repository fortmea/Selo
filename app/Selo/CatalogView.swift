import SwiftUI

/// Apps from Selo's picks and the user's AltSources; install a version, or
/// manage the sources.
struct CatalogView: View {
    let core: Core
    @State private var catalog: Catalog?
    @State private var failure: String?
    @State private var search = ""

    var body: some View {
        NavigationStack {
            List {
                if let failure {
                    Text(failure).foregroundStyle(.secondary)
                }
                if let catalog {
                    let apps = catalog.apps.filter { search.isEmpty || $0.name.localizedCaseInsensitiveContains(search) }
                    let picks = apps.filter(\.featured)
                    if !picks.isEmpty {
                        Section("Selo's picks") { rows(picks) }
                    }
                    Section("From your sources") { rows(apps.filter { !$0.featured }) }
                }
            }
            .overlay {
                if catalog == nil && failure == nil { ProgressView() }
            }
            .navigationTitle("Sources")
            .searchable(text: $search)
            .refreshable { await load(reload: true) }
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    NavigationLink("Sources") { SourcesView(core: core, catalog: $catalog) }
                }
            }
            .navigationDestination(for: String.self) { key in
                if let app = catalog?.apps.first(where: { $0.key == key }) { CatalogAppView(core: core, app: app) }
            }
        }
        .task { await load(reload: false) }
    }

    private func rows(_ apps: [Catalog.App]) -> some View {
        ForEach(apps) { app in
            NavigationLink(value: app.key) {
                HStack(spacing: 12) {
                    Icon(url: app.icon)
                    VStack(alignment: .leading) {
                        Text(app.name).font(.headline)
                        Text(app.subtitle.isEmpty ? app.developer : app.subtitle)
                            .font(.caption).foregroundStyle(.secondary).lineLimit(2)
                    }
                }
            }
        }
    }

    private func load(reload: Bool) async {
        switch await core.value(["op": "catalog", "reload": reload], as: Catalog.self) {
        case .success(let c): (catalog, failure) = (c, nil)
        case .failure(let f): failure = f.text
        }
    }
}

private struct Icon: View {
    let url: String

    var body: some View {
        AsyncImage(url: URL(string: url)) { $0.resizable() } placeholder: {
            Image(systemName: "app.fill").resizable().foregroundStyle(.tint)
        }
        .frame(width: 44, height: 44)
        .clipShape(.rect(cornerRadius: 10))
    }
}

private struct CatalogAppView: View {
    @Environment(\.openURL) private var openURL
    let core: Core
    let app: Catalog.App

    var body: some View {
        List {
            Section {
                HStack(spacing: 12) {
                    Icon(url: app.icon)
                    VStack(alignment: .leading) {
                        Text(app.name).font(.headline)
                        Text(app.developer).font(.caption).foregroundStyle(.secondary)
                    }
                }
                if !app.category.isEmpty {
                    LabeledContent("Category", value: app.category.capitalized)
                }
                if !app.description.isEmpty { Text(app.description).font(.subheadline) }
            }
            if !app.screenshots.isEmpty {
                Section {
                    ScrollView(.horizontal) {
                        HStack(spacing: 10) {
                            ForEach(app.screenshots, id: \.self) { shot in
                                AsyncImage(url: URL(string: shot)) { $0.resizable().scaledToFit() } placeholder: {
                                    Color.secondary.opacity(0.15)
                                }
                                .frame(height: 320)
                                .clipShape(.rect(cornerRadius: 12))
                            }
                        }
                    }
                    .listRowInsets(EdgeInsets(top: 8, leading: 12, bottom: 8, trailing: 12))
                }
            }
            Section("Versions") {
                ForEach(app.versions) { version in
                    VStack(alignment: .leading, spacing: 4) {
                        HStack {
                            VStack(alignment: .leading) {
                                Text(version.version.isEmpty ? "Latest" : version.version).font(.headline)
                                Text([version.source, version.channel, version.date].filter { !$0.isEmpty }.joined(separator: " · "))
                                    .font(.caption).foregroundStyle(.secondary)
                            }
                            Spacer()
                            Button("Install") {
                                Task {
                                    await core.run("Installing \(app.name)", ["op": "installVersion", "key": app.key,
                                                                              "source": version.sourceUrl, "channel": version.channel])
                                }
                            }
                            .buttonStyle(.borderedProminent)
                        }
                        if !version.warning.isEmpty {
                            Text(version.warning).font(.caption).foregroundStyle(.orange)
                        }
                        if !version.notes.isEmpty {
                            Text(version.notes).font(.caption).foregroundStyle(.secondary).lineLimit(6)
                        }
                        if let link = liveContainerLink(version) {
                            Button("Install in LiveContainer") { openURL(link) }
                                .font(.caption)
                        }
                    }
                }
            }
        }
        .navigationTitle(app.name)
        .navigationBarTitleDisplayMode(.inline)
    }

    /// LiveContainer downloads and runs it itself (no App ID used):
    /// livecontainer://install?url=…
    private func liveContainerLink(_ version: Catalog.Version) -> URL? {
        guard !app.bundleId.hasPrefix("com.kdt.livecontainer"),
              let encoded = version.url.addingPercentEncoding(withAllowedCharacters: .alphanumerics) else { return nil }
        return URL(string: "livecontainer://install?url=\(encoded)")
    }
}

private struct SourcesView: View {
    let core: Core
    @Binding var catalog: Catalog?
    @State private var adding = false
    @State private var url = ""

    var body: some View {
        List {
            Section {
                ForEach(catalog?.sources ?? []) { source in
                    VStack(alignment: .leading) {
                        Text(source.name.isEmpty ? source.url : source.name)
                        Text(source.error.isEmpty ? source.url : source.error)
                            .font(.caption).foregroundStyle(source.error.isEmpty ? Color.secondary : Color.orange)
                    }
                    .swipeActions {
                        Button("Remove", role: .destructive) { Task { await change(["op": "removeSource", "url": source.url], title: nil) } }
                    }
                }
            } footer: {
                Text("AltSources list apps and where to download them.")
            }
            if let suggested = catalog?.suggested, !suggested.isEmpty {
                Section("Suggested") {
                    ForEach(suggested) { source in
                        Button(source.name) { Task { await change(["op": "addSource", "url": source.url], title: "Adding \(source.name)") } }
                    }
                }
            }
        }
        .navigationTitle("Sources")
        .toolbar {
            Button("Add", systemImage: "plus") { adding = true }
        }
        .alert("Add a source", isPresented: $adding) {
            TextField("https://…", text: $url)
                .keyboardType(.URL)
                .textInputAutocapitalization(.never)
            Button("Add") { Task { await change(["op": "addSource", "url": url], title: "Adding the source") } }
            Button("Cancel", role: .cancel) {}
        }
    }

    /// Changes the list; the catalog comes back with it.
    private func change(_ request: [String: Any], title: String?) async {
        if let title, await core.run(title, request) == false { return }
        if case .success(let c) = await core.value(title == nil ? request : ["op": "catalog", "reload": false], as: Catalog.self) {
            catalog = c
        }
        url = ""
    }
}
