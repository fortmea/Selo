import Foundation
import Testing
@testable import Selo

struct ReminderTests {
    private func app(_ expires: UInt64) -> AppItem {
        AppItem(bundleId: "a\(expires)", name: "A", version: "1", expires: expires, kind: "", iconURL: "", update: nil,
                readsPairing: false, takesCertificate: false)
    }

    @Test func twoDaysBeforeTheFirstEnd() {
        let now = Date(timeIntervalSince1970: 1_000_000)
        let date = Reminder.date(for: [app(2_000_000), app(1_500_000), app(0)], now: now)
        #expect(date == Date(timeIntervalSince1970: 1_500_000 - 2 * 86_400))
    }

    @Test func nothingWhenTooLateOrUnknown() {
        let now = Date(timeIntervalSince1970: 1_000_000)
        #expect(Reminder.date(for: [app(1_000_000 + 86_400)], now: now) == nil)
        #expect(Reminder.date(for: [app(0)], now: now) == nil)
    }

    @Test func daysLeft() {
        let now = Date(timeIntervalSince1970: 1_000_000)
        #expect(app(1_000_000 + 3 * 86_400 + 5).daysLeft(now: now) == 3)
        #expect(app(1_000_000 - 5).daysLeft(now: now) == -1)
        #expect(app(0).daysLeft(now: now) == nil)
    }
}
