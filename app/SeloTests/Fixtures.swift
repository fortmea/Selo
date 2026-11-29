import Foundation

/// Test fixtures (self-signed, made for these tests; no real secret) and a
/// scratch Documents folder to place them in.
enum Fixtures {
    private final class Token {}

    static func url(_ name: String) -> URL {
        Bundle(for: Token.self).url(forResource: "Fixtures", withExtension: nil)!
            .appending(path: name)
    }

    static func data(_ name: String) -> Data {
        try! Data(contentsOf: url(name))
    }

    /// A new empty folder holding `files` (name in the folder → fixture name).
    static func folder(_ files: [String: String] = [:]) -> URL {
        let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
        try! FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        for (name, fixture) in files {
            try! FileManager.default.copyItem(at: url(fixture), to: folder.appending(path: name))
        }
        return folder
    }
}
