import Foundation
import Observation

struct LogLine: Identifiable {
    let id: Int
    let note: Note
}

/// The running or the last job.
@MainActor
@Observable
final class JobModel {
    let page: Page
    private(set) var progress: JobProgress?
    private(set) var log: [LogLine] = []
    var showsLog = false

    @ObservationIgnored private var job: RunningJob?
    @ObservationIgnored private var isCancelled = false
    @ObservationIgnored private var watching: Task<Void, Never>?

    var end: JobEnd? { progress?.end }
    var isRunning: Bool { end == nil }

    init(page: Page, begin: @escaping @Sendable () -> RunningJob, onEnd: @escaping @MainActor (JobEnd) -> Void) {
        self.page = page
        watching = Task {
            let job = await Task.detached(operation: begin).value
            self.job = job
            if isCancelled { job.cancel() }
            while true {
                let progress = job.progress()
                if progress.logLength > UInt32(log.count) {
                    let known = log.count
                    log += job.log(from: UInt32(known)).enumerated().map { LogLine(id: known + $0.offset, note: $0.element) }
                }
                self.progress = progress
                Dock.show(progress.end == nil ? progress.fraction : nil)
                if let end = progress.end {
                    onEnd(end)
                    return
                }
                try? await Task.sleep(for: .milliseconds(100))
            }
        }
    }

    func cancel() {
        isCancelled = true
        job?.cancel()
    }

    func untilEnd() async {
        await watching?.value
    }
}
