import Foundation

/// Whether Selo reaches the device's own services through LocalDevVPN with
/// the delivered pairing file (the core's `selo_device_status`).
enum DeviceStatus: Equatable, Sendable {
    case checking
    case connected(name: String, model: String, version: String, developerMode: Bool?)
    case failed(String)

    /// The core's JSON answer (specs/003-device-connection/contracts/ffi.md).
    static func decode(_ data: Data) -> DeviceStatus {
        guard let answer = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let connected = answer["connected"] as? Bool else {
            return .failed("Selo could not read the answer.")
        }
        guard connected else {
            return .failed(answer["error"] as? String ?? "Selo could not reach the device.")
        }
        return .connected(
            name: answer["name"] as? String ?? "",
            model: answer["model"] as? String ?? "",
            version: answer["version"] as? String ?? "",
            developerMode: answer["developerMode"] as? Bool)
    }

    /// Asks the core, off the main actor (it blocks up to 60 s).
    static func check() async -> DeviceStatus {
        let documents = URL.documentsDirectory.path
        let support = URL.applicationSupportDirectory.appending(path: "Selo").path
        try? FileManager.default.createDirectory(atPath: support, withIntermediateDirectories: true)
        return await Task.detached(priority: .userInitiated) {
            guard let text = selo_device_status(documents, support) else {
                return .failed("Selo could not read the answer.")
            }
            defer { selo_free(text) }
            return decode(Data(String(cString: text).utf8))
        }.value
    }
}
