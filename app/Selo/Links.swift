import Foundation

/// Links other apps and sites open Selo with:
/// - `selo://source?url=…` adds an AltSource;
/// - `selo://install?url=…` downloads an IPA and offers to install it;
/// - `selo://jit?bundle-id=…&pid=…` and `stikdebug://enable-jit?…` (the
///   JIT enabler link LiveContainer opens: `bundle-id`, then `pid` and
///   `script-name` or `script-data` once its app runs) serve that app's
///   JIT, then go back to it.
enum Link: Equatable {
    case source(String)
    case install(URL)
    case jit(bundleId: String, pid: UInt64?, scriptName: String?, scriptData: String?)

    init?(_ url: URL) {
        guard let parts = URLComponents(url: url, resolvingAgainstBaseURL: false) else { return nil }
        let query = { (name: String) in parts.queryItems?.first { $0.name == name }?.value }
        switch (url.scheme?.lowercased(), parts.host?.lowercased()) {
        case ("selo", "source"):
            guard let source = query("url") else { return nil }
            self = .source(source)
        case ("selo", "install"):
            guard let link = query("url").flatMap(URL.init(string:)), link.scheme?.hasPrefix("http") == true else { return nil }
            self = .install(link)
        case ("selo", "jit"), ("stikdebug", "enable-jit"), ("stikjit", "enable-jit"):
            // LiveContainer names only itself when an app starts, and adds
            // the process (with its script) once the app runs.
            guard let bundleId = query("bundle-id") else { return nil }
            self = .jit(bundleId: bundleId, pid: query("pid").flatMap(UInt64.init), scriptName: query("script-name"),
                        scriptData: query("script-data"))
        default:
            return nil
        }
    }

    /// The app to open again once its JIT is served (LiveContainer's own scheme).
    static func returnURL(for bundleId: String) -> URL? {
        bundleId.hasPrefix("com.kdt.livecontainer") ? URL(string: "livecontainer://") : nil
    }
}
