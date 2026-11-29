import Foundation

struct ProfileInfo: Equatable, Sendable {
    let team: String
    let expires: Date
}

/// How Selo itself was installed: the installer sets the identifier to
/// `<base>.<TEAM>` and adds the profile.
struct InstalledIdentity: Equatable, Sendable {
    let identifier: String
    let version: String
    let build: String
    let profile: ProfileInfo?

    static func current(bundle: Bundle = .main) -> InstalledIdentity {
        let info = { bundle.object(forInfoDictionaryKey: $0) as? String ?? "unknown" }
        let profile = bundle.url(forResource: "embedded", withExtension: "mobileprovision")
            .flatMap { try? Data(contentsOf: $0) }
            .flatMap(profileInfo(from:))
        return InstalledIdentity(
            identifier: bundle.bundleIdentifier ?? "unknown",
            version: info("CFBundleShortVersionString"),
            build: info("CFBundleVersion"),
            profile: profile)
    }

    /// The property list inside the profile's CMS envelope, found by its
    /// XML markers (no public API reads a profile on iOS).
    static func profileInfo(from data: Data) -> ProfileInfo? {
        guard let start = data.range(of: Data("<?xml".utf8)),
              let end = data.range(of: Data("</plist>".utf8), in: start.upperBound..<data.endIndex),
              let plist = try? PropertyListSerialization.propertyList(
                  from: data[start.lowerBound..<end.upperBound], format: nil) as? [String: Any],
              let team = (plist["TeamIdentifier"] as? [String])?.first,
              let expires = plist["ExpirationDate"] as? Date else { return nil }
        return ProfileInfo(team: team, expires: expires)
    }

    /// Whole days from `now` until `date`, never negative.
    static func daysLeft(until date: Date, now: Date) -> Int {
        max(0, Int((date.timeIntervalSince(now) / 86_400).rounded(.down)))
    }
}
