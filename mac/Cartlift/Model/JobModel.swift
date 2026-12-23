import Foundation
import Observation

/// The running or the last job.
@MainActor
@Observable
final class JobModel {
    let page: Page
    /// Changes ten times a second, so only the bar at the bottom looks at it.
    private(set) var progress: JobProgress?
    /// Set once. Everything else in the window depends on this.
    private(set) var end: JobEnd?
    private(set) var log = ""
    var showsLog = false

    @ObservationIgnored private var job: RunningJob?
    @ObservationIgnored private var isCancelled = false
    @ObservationIgnored private var watching: Task<Void, Never>?

    var isRunning: Bool { end == nil }

    init(page: Page, begin: @escaping @Sendable () -> RunningJob, onEnd: @escaping @MainActor (JobEnd) -> Void) {
        self.page = page
        // The Mac doesn't fall asleep in the middle, also when nobody touches it.
        let activity = ProcessInfo.processInfo.beginActivity(options: .userInitiated, reason: "Cartlift")
        watching = Task {
            defer { ProcessInfo.processInfo.endActivity(activity) }
            let job = await inBackground(begin)
            var known: UInt32 = 0
            self.job = job
            if isCancelled { job.cancel() }
            while true {
                let progress = job.progress()
                if progress.logLength > known {
                    log += job.log(from: known).map { $0.text + "\n" }.joined()
                    known = progress.logLength
                }
                self.progress = progress
                Dock.show(progress.end == nil ? progress.fraction : nil)
                if let end = progress.end {
                    self.end = end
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
