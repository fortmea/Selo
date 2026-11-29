import Observation
import UIKit
import UserNotifications

/// Selo's core (the Rust library): operations by name, answered with JSON
/// (specs/004-apple-account/contracts/ffi.md). An operation run as a task
/// shows its steps, progress and questions in the task sheet.
@MainActor @Observable
final class Core {
    static let shared = Core()

    /// The task the sheet shows: its title while it runs, then its outcome.
    var task: String?
    var step = ""
    var percent: Int?
    var question: Question?
    var outcome: Outcome?
    /// Bumped after every task, so screens load again.
    var changes = 0
    /// The app to go back to once Selo serves its JIT (it asked through a link).
    var returnTo: URL?

    struct Outcome: Equatable {
        let text: String
        let failed: Bool
    }

    /// What the core asks while a task runs.
    struct Question: Identifiable, Equatable {
        enum Kind: Equatable {
            case choice(title: String, message: String, options: [String])
            case code(message: String, ways: [Way])
            case open(message: String, label: String, url: URL)
        }

        struct Way: Equatable, Hashable {
            let value: String
            let label: String
        }

        let id: UInt64
        let kind: Kind
    }

    private init() {
        let support = URL.applicationSupportDirectory.appending(path: "Selo")
        try? FileManager.default.createDirectory(at: support, withIntermediateDirectories: true)
        let info = Bundle.main.infoDictionary ?? [:]
        let setup: [String: Any] = [
            "documents": URL.documentsDirectory.path, "support": support.path,
            "selfId": Bundle.main.bundleIdentifier ?? "",
            "selfVersion": info["CFBundleShortVersionString"] as? String ?? "",
            "selfExpires": Int(InstalledIdentity.current().profile?.expires.timeIntervalSince1970 ?? 0),
        ]
        let text = String(data: (try? JSONSerialization.data(withJSONObject: setup)) ?? Data(), encoding: .utf8) ?? "{}"
        selo_start(text, TLS.bridge, coreEvent)
    }

    /// Where the core keeps its files (IPAs being installed go into ipas/).
    nonisolated static var support: URL { URL.applicationSupportDirectory.appending(path: "Selo") }

    /// Runs an operation quietly: its value, or the sentence saying what failed.
    func value<T: Decodable>(_ request: [String: Any], as type: T.Type = T.self) async -> Result<T, Failure> {
        let data = (try? JSONSerialization.data(withJSONObject: request)) ?? Data()
        let answer = await Core.onCoreThread { Core.send(data) }
        switch answer {
        case .success(let value):
            do {
                return .success(try JSONDecoder().decode(T.self, from: value))
            } catch {
                return .failure(Failure(text: "Selo could not read the answer."))
            }
        case .failure(let failure):
            return .failure(failure)
        }
    }

    /// Runs an operation as a task in the sheet; whether it worked.
    @discardableResult
    func run(_ title: String, _ request: [String: Any]) async -> Bool {
        guard task == nil else { return false }
        (task, step, percent, question, outcome) = (title, "", nil, nil, nil)
        // The device's connection lives in Selo: keep the screen on, and ask
        // iOS for time to finish if the user leaves anyway.
        let app = UIApplication.shared
        app.isIdleTimerDisabled = true
        let background = app.beginBackgroundTask(withName: title)
        let result = await value(request, as: Message.self)
        app.endBackgroundTask(background)
        app.isIdleTimerDisabled = false
        question = nil
        changes += 1
        switch result {
        case .success(let message):
            outcome = Outcome(text: message.text ?? "Done.", failed: false)
            return true
        case .failure(let failure):
            outcome = Outcome(text: failure.text, failed: true)
            return false
        }
    }

    /// Runs `request` as a task, ending first the task running (and its
    /// outcome sheet).
    func replace(_ title: String, _ request: [String: Any]) async {
        if task != nil {
            if outcome == nil { cancel() }
            while outcome == nil && task != nil { try? await Task.sleep(for: .milliseconds(100)) }
            dismiss()
        }
        await run(title, request)
    }

    func dismiss() {
        (task, outcome) = (nil, nil)
    }

    /// Stops the running task (it ends with "Cancelled.").
    func cancel() {
        step = "Stopping…"
        selo_cancel()
    }

    func answer(_ question: Question, with value: String?) {
        self.question = nil
        if let value {
            selo_answer(question.id, value)
        } else {
            selo_answer(question.id, nil)
        }
    }

    struct Failure: Error, Equatable {
        let text: String
    }

    /// A task's value: a sentence, or anything else (shown as "Done.").
    private struct Message: Decodable {
        let text: String?
        init(from decoder: Decoder) throws {
            text = try? decoder.singleValueContainer().decode(String.self)
        }
    }

    /// Runs `work` on a thread of its own with a large stack (signing and
    /// the device's protocols nest deeply; Swift's own threads have 512 KB).
    nonisolated private static func onCoreThread<T: Sendable>(_ work: @escaping @Sendable () -> T) async -> T {
        await withCheckedContinuation { continuation in
            let thread = Thread { continuation.resume(returning: work()) }
            thread.stackSize = 16 << 20
            thread.qualityOfService = .userInitiated
            thread.start()
        }
    }

    nonisolated private static func send(_ request: Data) -> Result<Data, Failure> {
        let text = String(data: request, encoding: .utf8) ?? "{}"
        guard let answer = selo_call(text) else { return .failure(Failure(text: "Selo could not read the answer.")) }
        defer { selo_free(answer) }
        return decode(Data(String(cString: answer).utf8))
    }

    /// The core's envelope: {"ok": true, "value": …} or {"ok": false, "error": "…"}.
    nonisolated static func decode(_ data: Data) -> Result<Data, Failure> {
        guard let answer = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let ok = answer["ok"] as? Bool else {
            return .failure(Failure(text: "Selo could not read the answer."))
        }
        guard ok else { return .failure(Failure(text: answer["error"] as? String ?? "Something failed.")) }
        let value = answer["value"] ?? NSNull()
        guard let data = try? JSONSerialization.data(withJSONObject: value, options: .fragmentsAllowed) else {
            return .failure(Failure(text: "Selo could not read the answer."))
        }
        return .success(data)
    }

    fileprivate func handle(_ text: String) {
        guard let event = try? JSONSerialization.jsonObject(with: Data(text.utf8)) as? [String: Any] else { return }
        if event["kind"] as? String == "keepAlive" {
            let on = event["on"] as? Bool == true
            KeepAlive.set(on)
            if on, let returnTo {
                self.returnTo = nil
                UIApplication.shared.open(returnTo)
            }
            return
        }
        if event["kind"] as? String == "notify" {
            // Seen over Settings while the user pairs.
            let content = UNMutableNotificationContent()
            content.title = event["title"] as? String ?? ""
            content.body = event["body"] as? String ?? ""
            content.interruptionLevel = .timeSensitive
            UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil))
            return
        }
        guard task != nil else { return }
        let id = (event["id"] as? NSNumber)?.uint64Value ?? 0
        switch event["kind"] as? String {
        case "step":
            (step, percent) = (event["text"] as? String ?? "", nil)
        case "progress":
            (step, percent) = (event["text"] as? String ?? "", event["percent"] as? Int)
        case "ask":
            question = Question(id: id, kind: .choice(title: event["title"] as? String ?? "",
                                                      message: event["message"] as? String ?? "",
                                                      options: event["options"] as? [String] ?? []))
        case "code":
            let ways = (event["ways"] as? [[String: String]] ?? []).map { Question.Way(value: $0["value"] ?? "", label: $0["label"] ?? "") }
            question = Question(id: id, kind: .code(message: event["message"] as? String ?? "", ways: ways))
        case "open":
            guard let url = URL(string: event["url"] as? String ?? "") else {
                selo_answer(id, nil)
                return
            }
            question = Question(id: id, kind: .open(message: event["message"] as? String ?? "",
                                                    label: event["label"] as? String ?? "Open", url: url))
        default:
            break
        }
    }
}

/// The core's events, on its thread: handed to the main actor in order.
private func coreEvent(_ event: UnsafePointer<CChar>?) {
    guard let event else { return }
    let text = String(cString: event)
    DispatchQueue.main.async { MainActor.assumeIsolated { Core.shared.handle(text) } }
}
