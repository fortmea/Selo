import SwiftUI

/// The running task: its steps and progress, the core's questions, then
/// what came of it.
struct TaskView: View {
    @Environment(\.openURL) private var openURL
    let core: Core
    @State private var code = ""

    var body: some View {
        NavigationStack {
            Form {
                if let outcome = core.outcome {
                    Section {
                        Label(outcome.failed ? "Did not work" : "Done",
                              systemImage: outcome.failed ? "exclamationmark.triangle.fill" : "checkmark.circle.fill")
                            .foregroundStyle(outcome.failed ? .orange : .green)
                            .font(.headline)
                        Text(outcome.text)
                    }
                } else if let question = core.question {
                    questionView(question)
                } else {
                    Section {
                        if let percent = core.percent {
                            ProgressView(value: Double(percent), total: 100) { Text(core.step) }
                        } else {
                            HStack {
                                ProgressView()
                                Text(core.step.isEmpty ? "Starting…" : core.step)
                            }
                        }
                    } footer: {
                        Text("Keep Selo open until it ends. Stop ends it; what the device already did stays done.")
                    }
                }
            }
            .navigationTitle(core.task ?? "")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                if core.outcome != nil {
                    ToolbarItem(placement: .confirmationAction) { Button("Done") { core.dismiss() } }
                } else if let question = core.question {
                    ToolbarItem(placement: .cancellationAction) { Button("Cancel") { core.answer(question, with: nil) } }
                } else {
                    ToolbarItem(placement: .cancellationAction) { Button("Stop", role: .destructive) { core.cancel() } }
                }
            }
        }
        .interactiveDismissDisabled()
    }

    @ViewBuilder
    private func questionView(_ question: Core.Question) -> some View {
        switch question.kind {
        case let .choice(title, message, options):
            Section {
                ForEach(options, id: \.self) { option in
                    Button(option) { core.answer(question, with: option) }
                }
            } header: {
                Text(title)
            } footer: {
                Text(message)
            }
        case let .code(message, ways):
            Section {
                TextField("Code", text: $code)
                    .keyboardType(.numberPad)
                    .textContentType(.oneTimeCode)
                Button("Send") {
                    core.answer(question, with: code.replacingOccurrences(of: " ", with: ""))
                    code = ""
                }
                .disabled(code.count < 6)
            } header: {
                Text("Verification code")
            } footer: {
                Text(message)
            }
            if !ways.isEmpty {
                Section("Get a code another way") {
                    ForEach(ways, id: \.self) { way in
                        Button(way.label) { core.answer(question, with: way.value) }
                    }
                }
            }
        case let .open(message, label, url):
            Section {
                Button(label) {
                    openURL(url) { opened in core.answer(question, with: opened ? "opened" : nil) }
                }
            } footer: {
                Text(message)
            }
        }
    }
}
