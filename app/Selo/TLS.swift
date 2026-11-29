import Foundation
import Network

/// TLS for the core's connections to Apple, anisette servers, GitHub and
/// sources: Network.framework's, with the system's trust. The core calls
/// these from its own thread and waits (SeloCore.h, `SeloTls`).
enum TLS {
    static let bridge = SeloTls(
        open: { host, port in
            guard let host, let port = NWEndpoint.Port(rawValue: port) else { return 0 }
            return Registry.shared.add(Connection(host: String(cString: host), port: port))
        },
        send: { handle, data, length in
            guard let data, let connection = Registry.shared[handle] else { return -1 }
            return connection.send(Data(bytes: data, count: length))
        },
        recv: { handle, buffer, length, timeout, got in
            guard let buffer, let got, let connection = Registry.shared[handle] else { return -1 }
            return connection.receive(into: buffer, length: length, timeout: timeout, got: got)
        },
        close: { handle in
            Registry.shared.remove(handle)?.cancel()
        })

    /// Open connections by handle.
    final class Registry: @unchecked Sendable {
        static let shared = Registry()
        private let lock = NSLock()
        private var next: Int64 = 1
        private var open: [Int64: Connection] = [:]

        /// The connection's handle once it is ready, else 0.
        func add(_ connection: Connection?) -> Int64 {
            guard let connection else { return 0 }
            return lock.withLock {
                defer { next += 1 }
                open[next] = connection
                return next
            }
        }

        subscript(handle: Int64) -> Connection? {
            lock.withLock { open[handle] }
        }

        func remove(_ handle: Int64) -> Connection? {
            lock.withLock { open.removeValue(forKey: handle) }
        }
    }

    /// One connection, its received bytes kept until the core reads them.
    final class Connection: @unchecked Sendable {
        private let connection: NWConnection
        private let queue = DispatchQueue(label: "io.github.fortmea.Selo.tls")
        private let condition = NSCondition()
        private var buffer = Data()
        private var ended = false
        private var failed = false
        private var receiving = false

        /// Nil when it is not ready within 20 seconds.
        init?(host: String, port: NWEndpoint.Port) {
            connection = NWConnection(host: NWEndpoint.Host(host), port: port, using: .tls)
            let ready = DispatchSemaphore(value: 0)
            let state = StateBox()
            connection.stateUpdateHandler = { new in
                switch new {
                case .ready:
                    state.set(true)
                    ready.signal()
                case .failed, .cancelled:
                    state.set(false)
                    ready.signal()
                default:
                    break
                }
            }
            connection.start(queue: queue)
            guard ready.wait(timeout: .now() + 20) == .success, state.value == true else {
                connection.cancel()
                return nil
            }
            connection.stateUpdateHandler = { [condition] new in
                if case .failed = new {
                    condition.lock()
                    self.failed = true
                    condition.broadcast()
                    condition.unlock()
                }
            }
        }

        func send(_ data: Data) -> Int32 {
            let done = DispatchSemaphore(value: 0)
            let state = StateBox()
            connection.send(content: data, completion: .contentProcessed { error in
                state.set(error == nil)
                done.signal()
            })
            guard done.wait(timeout: .now() + 120) == .success else { return 1 }
            return state.value == true ? 0 : -1
        }

        func receive(into pointer: UnsafeMutablePointer<UInt8>, length: Int, timeout: UInt32,
                     got: UnsafeMutablePointer<Int>) -> Int32 {
            let deadline = timeout == 0 ? Date.distantFuture : Date(timeIntervalSinceNow: Double(timeout) / 1000)
            condition.lock()
            defer { condition.unlock() }
            while buffer.isEmpty && !ended && !failed {
                if !receiving {
                    receiving = true
                    connection.receive(minimumIncompleteLength: 1, maximumLength: 65536) { [self] data, _, complete, error in
                        condition.lock()
                        if let data { buffer.append(data) }
                        if complete { ended = true }
                        if error != nil && data == nil { failed = true }
                        receiving = false
                        condition.broadcast()
                        condition.unlock()
                    }
                }
                if !condition.wait(until: deadline) && buffer.isEmpty && !ended && !failed { return 1 }
            }
            guard !buffer.isEmpty else {
                got.pointee = 0
                return failed ? -1 : 0
            }
            let count = min(length, buffer.count)
            buffer.copyBytes(to: pointer, count: count)
            buffer.removeFirst(count)
            got.pointee = count
            return 0
        }

        /// Ends the connection and lets go of its handlers (they hold it).
        func cancel() {
            connection.stateUpdateHandler = nil
            connection.cancel()
        }
    }

    /// A result set on Network.framework's queue and read after a wait.
    private final class StateBox: @unchecked Sendable {
        private let lock = NSLock()
        private var stored: Bool?
        var value: Bool? { lock.withLock { stored } }
        func set(_ value: Bool) { lock.withLock { if stored == nil { stored = value } } }
    }
}
