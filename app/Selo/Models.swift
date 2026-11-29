import Foundation

/// What the core answers, as the screens read it (core/src/engine).

struct Account: Decodable, Equatable {
    struct Team: Decodable, Equatable {
        let id: String
        let name: String
        let free: Bool
    }

    let signedIn: Bool
    let email: String?
    let team: Team?
}

struct AppItem: Decodable, Identifiable, Equatable {
    let bundleId: String
    let name: String
    let version: String
    /// Unix seconds; 0 when unknown.
    let expires: UInt64
    let kind: String
    let iconURL: String
    let update: String?
    let readsPairing: Bool
    let takesCertificate: Bool

    var id: String { bundleId }
    var isSelo: Bool { kind == "selo" }

    var ends: Date? { expires > 0 ? Date(timeIntervalSince1970: TimeInterval(expires)) : nil }

    /// Whole days left (0 within a day, negative once it ended).
    func daysLeft(now: Date) -> Int? {
        ends.map { Int(($0.timeIntervalSince(now) / 86_400).rounded(.down)) }
    }
}

struct IPAInfo: Decodable, Equatable {
    let name: String
    let bundleId: String
    let version: String
    let extensions: Int
    let removable: Int
}

struct Catalog: Decodable, Equatable {
    struct Source: Decodable, Identifiable, Equatable {
        let url: String
        let name: String
        let error: String
        var id: String { url }
    }

    struct Version: Decodable, Identifiable, Equatable {
        let source: String
        let sourceUrl: String
        let channel: String
        let version: String
        let date: String
        let url: String
        let size: UInt64
        let minOs: String
        let notes: String
        let warning: String
        var id: String { sourceUrl + "|" + channel }
    }

    struct App: Decodable, Identifiable, Equatable {
        let key: String
        let bundleId: String
        let name: String
        let developer: String
        let subtitle: String
        let description: String
        let icon: String
        let category: String
        let featured: Bool
        let recommended: Bool
        let screenshots: [String]
        let versions: [Version]
        var id: String { key }
    }

    let apps: [App]
    let sources: [Source]
    let suggested: [Source]
}

struct CertificateItem: Decodable, Identifiable, Equatable {
    let serial: String
    let name: String
    let expires: UInt64
    let current: Bool
    var id: String { serial }
}

struct AppIDList: Decodable, Equatable {
    struct Item: Decodable, Identifiable, Equatable {
        let identifier: String
        let name: String
        let expires: UInt64
        let onDevice: Bool?
        var id: String { identifier }
    }

    let list: [Item]
    let free: Bool
    let max: Int
    let left: Int
}

struct ExportedCertificate: Decodable, Equatable {
    let path: String
    let password: String
}

extension UInt64 {
    /// A Unix time as a short date, "unknown" for 0.
    var shownDate: String {
        self == 0 ? "unknown" : Date(timeIntervalSince1970: TimeInterval(self)).formatted(date: .abbreviated, time: .omitted)
    }
}

/// Whether a newer Selo is published.
struct SeloUpdate: Decodable, Equatable {
    let current: String
    let latest: String?
}

/// What Selo keeps on the device, in bytes.
struct Storage: Decodable, Equatable {
    let apps: UInt64
    let cache: UInt64
    let ddi: UInt64
}

struct ExportedFile: Decodable, Equatable {
    let path: String
}
