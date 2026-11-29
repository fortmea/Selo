import Foundation

/// Whether Selo reaches the device's own services through LocalDevVPN with
/// the delivered pairing file (the core's "device" operation).
enum DeviceStatus: Equatable, Sendable {
    case checking
    case connected(name: String, model: String, version: String, developerMode: Bool?)
    case failed(String)

    private struct Answer: Decodable {
        let name: String
        let model: String
        let version: String
        let developerMode: Bool?
    }

    /// The core's answer (specs/004-apple-account/contracts/ffi.md).
    static func decode(_ data: Data) -> DeviceStatus {
        switch Core.decode(data) {
        case .success(let value):
            guard let a = try? JSONDecoder().decode(Answer.self, from: value) else {
                return .failed("Selo could not read the answer.")
            }
            return .connected(name: a.name, model: a.model, version: a.version, developerMode: a.developerMode)
        case .failure(let failure):
            return .failed(failure.text)
        }
    }

    /// Asks the core, off the main actor (it blocks up to 60 s).
    @MainActor
    static func check(_ core: Core) async -> DeviceStatus {
        switch await core.value(["op": "device"], as: Answer.self) {
        case .success(let a):
            return .connected(name: a.name, model: a.model, version: a.version, developerMode: a.developerMode)
        case .failure(let failure):
            return .failed(failure.text)
        }
    }
}
