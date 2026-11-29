import AVFoundation

/// Keeps Selo running behind another app while it serves that app's JIT
/// requests (the debugger's connection lives in Selo): silence played with
/// the audio background mode, mixed with whatever else plays.
@MainActor
enum KeepAlive {
    private static var engine: AVAudioEngine?

    static func set(_ on: Bool) {
        on ? start() : stop()
    }

    private static func start() {
        guard engine == nil else { return }
        let session = AVAudioSession.sharedInstance()
        try? session.setCategory(.playback, options: .mixWithOthers)
        try? session.setActive(true)
        let engine = AVAudioEngine()
        let player = AVAudioPlayerNode()
        let format = engine.outputNode.inputFormat(forBus: 0)
        guard format.sampleRate > 0,
              let silence = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(format.sampleRate)) else { return }
        silence.frameLength = silence.frameCapacity
        engine.attach(player)
        engine.connect(player, to: engine.mainMixerNode, format: format)
        do {
            try engine.start()
        } catch {
            return
        }
        player.scheduleBuffer(silence, at: nil, options: .loops)
        player.play()
        self.engine = engine
    }

    private static func stop() {
        engine?.stop()
        engine = nil
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
}
