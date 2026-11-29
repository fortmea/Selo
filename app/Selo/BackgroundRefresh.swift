import AppIntents
import BackgroundTasks

/// Refreshing without opening Selo: iOS wakes it now and then (background
/// app refresh) and it refreshes when an app ends within two days; the
/// Shortcuts action "Refresh Apps" does it on demand or in an automation
/// (for example when charging). Either needs LocalDevVPN connected.
enum BackgroundRefresh {
    static let identifier = "io.github.fortmea.Selo.refresh"

    static func register() {
        BGTaskScheduler.shared.register(forTaskWithIdentifier: identifier, using: nil) { bgTask in
            schedule()
            let task = Handed(task: bgTask)
            let work = Task { @MainActor in
                let due = await Core.shared.value(["op": "apps"], as: [AppItem].self)
                if case .success(let apps) = due, apps.contains(where: { ($0.daysLeft(now: Date()) ?? 99) < 2 }) {
                    _ = await Core.shared.value(["op": "refresh"], as: String.self)
                }
                task.task.setTaskCompleted(success: true)
            }
            bgTask.expirationHandler = {
                selo_cancel()
                work.cancel()
            }
        }
        schedule()
    }

    /// iOS's task, handed to the main actor (it is only completed there).
    private struct Handed: @unchecked Sendable {
        let task: BGTask
    }

    /// The next wake-up, in about six hours.
    static func schedule() {
        let request = BGAppRefreshTaskRequest(identifier: identifier)
        request.earliestBeginDate = Date(timeIntervalSinceNow: 6 * 3600)
        try? BGTaskScheduler.shared.submit(request)
    }
}

/// Shortcuts: "Refresh Apps in Selo".
struct RefreshAppsIntent: AppIntent {
    static let title: LocalizedStringResource = "Refresh Apps"
    static let description = IntentDescription("Refreshes the apps Selo installed, so they keep opening. LocalDevVPN must be connected.")

    @MainActor
    func perform() async throws -> some IntentResult & ProvidesDialog {
        switch await Core.shared.value(["op": "refresh"], as: String.self) {
        case .success(let text): return .result(dialog: "\(text)")
        case .failure(let failure): return .result(dialog: "\(failure.text)")
        }
    }
}

struct SeloShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(intent: RefreshAppsIntent(), phrases: ["Refresh apps in \(.applicationName)"],
                    shortTitle: "Refresh Apps", systemImageName: "arrow.clockwise")
    }
}
