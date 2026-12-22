import AppKit
import Observation

extension Page: CaseIterable {
    public static var allCases: [Page] { [.extract, .convert, .firmware] }
}

extension Labels {
    func title(of page: Page) -> String {
        switch page {
        case .extract: extract
        case .convert: convert
        case .firmware: firmware
        }
    }
}

/// What the window shows. The work itself happens in Rust, away from the main thread.
@MainActor
@Observable
final class AppModel {
    static let shared = AppModel()

    let core: Core
    let labels: Labels
    let updates = Updates()
    let extract: ExtractModel
    let convert: FileListModel
    let firmware: FileListModel

    var page: Page? = .extract
    var isAddingFiles = false
    var isAddingFolder = false
    /// Nothing until they are read for the first time.
    private(set) var keys: KeyState?
    /// The running or the last job.
    private(set) var job: JobModel?

    private init() {
        // Tests bring settings and files of their own.
        #if DEBUG
        let environment = ProcessInfo.processInfo.environment
        #else
        let environment: [String: String] = [:]
        #endif
        core = Core(settingsFile: environment["CARTLIFT_SETTINGS"], language: Bundle.main.preferredLocalizations.first ?? "en")
        labels = core.labels()
        extract = ExtractModel(core: core)
        convert = FileListModel(core: core, page: .convert)
        firmware = FileListModel(core: core, page: .firmware)
        if let files = environment["CARTLIFT_FILES"] {
            let urls = files.split(separator: ":").map { URL(filePath: String($0)) }
            extract.add(urls)
            convert.add(urls)
            firmware.add(urls)
        }
        readKeys { $0.readKeys() }
    }

    var isWorking: Bool { job?.isRunning == true }

    /// While a list is being worked through, it can't be changed.
    func isLocked(_ page: Page) -> Bool { isWorking && job?.page == page }

    var isLocked: Bool { isLocked(page ?? .extract) }

    var takesFolders: Bool {
        page == .convert ? convert.takesFolders : page == .extract
    }

    func add(_ urls: [URL]) {
        guard !isLocked else { return }
        switch page ?? .extract {
        case .extract: extract.add(urls)
        case .convert: convert.add(urls)
        case .firmware: firmware.add(urls)
        }
    }

    // MARK: Keys

    func choose(prod: String?, title: String?) {
        readKeys { $0.setKeys(prod: prod, title: title) }
    }

    private func readKeys(_ read: @escaping @Sendable (Core) -> KeyState) {
        let core = core
        extract.isWaitingForKeys = true
        Task {
            let keys = await Task.detached { read(core) }.value
            self.keys = keys
            firmware.offer(keys.firmwares)
            extract.isWaitingForKeys = false
            // With other keys everything may look different.
            if !isLocked(.extract) { extract.readAgain() } else { extract.hasToReadAgain = true }
        }
    }

    // MARK: Jobs

    func canStart(_ page: Page) -> Bool {
        guard !isWorking else { return false }
        return page == .extract ? extract.canStart : (page == .convert ? convert : firmware).canStart
    }

    func start(_ page: Page) {
        guard canStart(page) else { return }
        let core = core
        let list = page == .convert ? convert : firmware
        let begin: @Sendable () -> RunningJob
        if page == .extract {
            let (files, parts) = (extract.scanned, extract.parts)
            begin = { core.startExtract(files: files, parts: parts) }
        } else {
            let work = list.work(for: list.ready)
            list.forgetEnds()
            begin = { core.startFiles(work: work) }
        }
        job = JobModel(page: page, begin: begin) { [weak self] end in self?.ended(page, end) }
    }

    private func ended(_ page: Page, _ end: JobEnd) {
        if page == .convert { convert.note(end.files) }
        if page == .firmware { firmware.note(end.files) }
        if extract.hasToReadAgain { extract.readAgain() }
        askDisk()
        if !NSApp.isActive { NSApp.requestUserAttention(.informationalRequest) }
    }

    /// Free space changes behind our back.
    func askDisk() {
        extract.askDisk()
        convert.askDisk()
        firmware.askDisk()
    }

    /// Puts the result of the last job away.
    func dismissJob() {
        if !isWorking { job = nil }
    }

    func showResult() {
        guard let path = job?.end?.show else { return }
        NSWorkspace.shared.activateFileViewerSelecting([URL(filePath: path)])
    }
}
