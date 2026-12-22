import SwiftUI

/// The running or the last job, at the bottom of every page.
struct JobBar: View {
    @Environment(AppModel.self) private var model
    @Bindable var job: JobModel

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if let end = job.end { ended(end) } else { running }
            if job.showsLog { LogView(lines: job.log) }
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 12)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(.bar)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("job")
    }

    private var running: some View {
        let isCancelling = job.progress?.isCancelling == true
        return HStack(spacing: 12) {
            ProgressView(value: job.progress?.fraction ?? 0) {
                Text(job.progress?.step ?? model.labels.starting).lineLimit(1).truncationMode(.middle)
            }
            .accessibilityIdentifier("progress")
            Text(job.progress?.fraction ?? 0, format: .percent.precision(.fractionLength(0)).rounded(rule: .down))
                .monospacedDigit()
                .foregroundStyle(.secondary)
            logButton
            Button(model.labels.cancel) { job.cancel() }
                .keyboardShortcut(".")
                .disabled(isCancelling)
                .accessibilityIdentifier("cancel")
        }
    }

    @ViewBuilder
    private func ended(_ end: JobEnd) -> some View {
        HStack(spacing: 12) {
            NoteView(end.note).accessibilityIdentifier("end")
            Spacer()
            logButton
            if end.show != nil {
                Button(model.labels.showInFinder) { model.showResult() }.accessibilityIdentifier("show-in-finder")
            }
            Button(model.labels.close, systemImage: "xmark") { model.dismissJob() }
                .labelStyle(.iconOnly)
                .buttonStyle(.borderless)
                .help(model.labels.close)
                .accessibilityIdentifier("dismiss")
        }
        if !job.showsLog && !end.problems.isEmpty {
            VStack(alignment: .leading, spacing: 2) {
                ForEach(Array(end.problems.enumerated()), id: \.offset) { Text($0.element).lineLimit(3) }
                if let hidden = end.hiddenProblems { Text(hidden).foregroundStyle(.secondary) }
            }
            .font(.callout)
            .textSelection(.enabled)
        }
    }

    private var logButton: some View {
        Button(job.showsLog ? model.labels.hideLog : model.labels.showLog) { job.showsLog.toggle() }
            .accessibilityIdentifier("log")
    }
}

/// All lines, following the newest one unless somebody reads further up.
private struct LogView: View {
    let lines: [LogLine]

    var body: some View {
        ScrollView {
            LazyVStack(alignment: .leading, spacing: 2) {
                ForEach(lines) { line in
                    Text(line.note.text)
                        .foregroundStyle(line.note.tone == .neutral ? .secondary : .primary)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
            .font(.callout.monospaced())
            .textSelection(.enabled)
            .padding(8)
        }
        .defaultScrollAnchor(.bottom)
        .frame(height: 140)
        .background(.background, in: .rect(cornerRadius: 6))
        .overlay { RoundedRectangle(cornerRadius: 6).strokeBorder(.separator) }
        .accessibilityIdentifier("log-lines")
    }
}
