import Foundation
import UserNotifications

/// One reminder, two days before the first app ends, to open Selo and
/// refresh (LocalDevVPN has to be connected, so Selo cannot do it unseen).
enum Reminder {
    static let identifier = "io.github.fortmea.Selo.refresh"

    /// When the reminder should come for these apps; nil when none ends or
    /// the time has passed.
    static func date(for apps: [AppItem], now: Date) -> Date? {
        guard let first = apps.compactMap(\.ends).min() else { return nil }
        let date = first.addingTimeInterval(-2 * 86_400)
        return date > now ? date : nil
    }

    static func schedule(for apps: [AppItem]) async {
        let center = UNUserNotificationCenter.current()
        center.removePendingNotificationRequests(withIdentifiers: [identifier])
        guard let date = date(for: apps, now: Date()),
              (try? await center.requestAuthorization(options: [.alert, .sound])) == true else { return }
        let content = UNMutableNotificationContent()
        content.title = "Refresh your apps"
        content.body = "Some apps end in two days. Connect LocalDevVPN, open Selo and tap Refresh All."
        let parts = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute], from: date)
        let request = UNNotificationRequest(identifier: identifier, content: content,
                                            trigger: UNCalendarNotificationTrigger(dateMatching: parts, repeats: false))
        try? await center.add(request)
    }
}
