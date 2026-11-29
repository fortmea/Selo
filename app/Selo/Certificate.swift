import Foundation
import Security

struct CertificateInfo: Equatable, Sendable {
    let name: String
    let serial: String
    let expires: Date?
}

enum CertificateError: Error, Equatable {
    case wrongPassword
    case unreadable
    case noIdentity
}

enum Certificate {
    /// Opens a .p12 in memory (iOS adds nothing to the keychain) and reads
    /// the certificate that comes with its private key.
    static func open(_ p12: Data, password: String) -> Result<CertificateInfo, CertificateError> {
        var items: CFArray?
        let options = [kSecImportExportPassphrase as String: password] as CFDictionary
        switch SecPKCS12Import(p12 as CFData, options, &items) {
        case errSecSuccess: break
        case errSecAuthFailed, errSecPkcs12VerifyFailure: return .failure(.wrongPassword)
        default: return .failure(.unreadable)
        }
        guard let entries = items as? [[String: Any]],
              let found = entries.first?[kSecImportItemIdentity as String],
              CFGetTypeID(found as CFTypeRef) == SecIdentityGetTypeID() else {
            return .failure(.noIdentity)
        }
        let identity = found as! SecIdentity
        var certificate: SecCertificate?
        guard SecIdentityCopyCertificate(identity, &certificate) == errSecSuccess,
              let certificate else { return .failure(.noIdentity) }
        let serial = (SecCertificateCopySerialNumberData(certificate, nil) as Data?) ?? Data()
        return .success(CertificateInfo(
            name: (SecCertificateCopySubjectSummary(certificate) as String?) ?? "unknown",
            serial: serial.map { String(format: "%02X", $0) }.joined(),
            expires: DER.certificateNotAfter(SecCertificateCopyData(certificate) as Data)))
    }
}
