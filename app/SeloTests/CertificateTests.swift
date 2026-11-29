import Foundation
import Testing
@testable import Selo

struct CertificateTests {
    @Test func notAfterFromFixture() {
        #expect(DER.certificateNotAfter(Fixtures.data("test-cert.der"))
            == Date(timeIntervalSince1970: 1_893_456_000)) // 2030-01-01T00:00:00Z
    }

    @Test func utcTime() {
        #expect(DER.time(tag: 0x17, Array("491231235959Z".utf8)[...])
            == Date(timeIntervalSince1970: 2_524_607_999)) // 2049-12-31T23:59:59Z
        #expect(DER.time(tag: 0x17, Array("500101000000Z".utf8)[...])
            == Date(timeIntervalSince1970: -631_152_000)) // 1950-01-01T00:00:00Z
    }

    @Test func generalizedTime() {
        #expect(DER.time(tag: 0x18, Array("20500101000000Z".utf8)[...])
            == Date(timeIntervalSince1970: 2_524_608_000)) // 2050-01-01T00:00:00Z
    }

    @Test func truncated() {
        let der = Fixtures.data("test-cert.der")
        #expect(DER.certificateNotAfter(der.prefix(40)) == nil)
        #expect(DER.certificateNotAfter(Data()) == nil)
    }
}
