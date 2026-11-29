import Foundation
import Testing
@testable import Selo

struct InstalledIdentityTests {
    private let expiry = Date(timeIntervalSince1970: 1_796_558_400) // 2026-12-06T12:00:00Z

    @Test func profileFromFixture() {
        let profile = InstalledIdentity.profileInfo(from: Fixtures.data("test-profile.mobileprovision"))
        #expect(profile == ProfileInfo(team: "ABCDE12345", expires: expiry))
    }

    @Test func noPlist() {
        #expect(InstalledIdentity.profileInfo(from: Data(repeating: 7, count: 200)) == nil)
    }

    @Test func daysLeft() {
        #expect(InstalledIdentity.daysLeft(until: expiry, now: expiry.addingTimeInterval(-7 * 86_400)) == 7)
        #expect(InstalledIdentity.daysLeft(until: expiry, now: expiry.addingTimeInterval(-86_399)) == 0)
        #expect(InstalledIdentity.daysLeft(until: expiry, now: expiry.addingTimeInterval(3_600)) == 0)
    }

    @Test func simulatorHasNoProfile() {
        let identity = InstalledIdentity.current()
        #expect(identity.identifier == "io.github.fortmea.Selo")
        #expect(identity.profile == nil)
    }
}
