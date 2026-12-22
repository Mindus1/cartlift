import Foundation
import Observation

/// Files that each become one result, for converting and for lowering the firmware.
@MainActor
@Observable
final class FileListModel {
    let page: Page
    private(set) var paths: [String] = []
    private(set) var states: [String: FileState] = [:]
    /// How the last job ended for each file, until something changes.
    private(set) var ends: [String: Note] = [:]
    private(set) var isChecking = false
    private(set) var space: Space?
    private(set) var folder: String

    // Converting.
    var target = Target.nsp { didSet { if target != oldValue { check() } } }
    var level = 18.0 { didSet { if level != oldValue { forgetEnds() } } }

    // Lowering the firmware.
    private(set) var firmwares: [FirmwareChoice] = []
    var generation: UInt8? { didSet { if generation != oldValue { forgetEnds() } } }
    var lowersRequiredVersion = true { didSet { forgetEnds() } }

    private let core: Core
    @ObservationIgnored private var adding: Task<Void, Never>?
    @ObservationIgnored private var checking: Task<Void, Never>?
    private var isAdding = false

    init(core: Core, page: Page) {
        self.core = core
        self.page = page
        folder = core.folder(page: page)
        askDisk()
    }

    /// NUP and NX are made from folders with an extracted game.
    var takesFolders: Bool { page == .convert && (target == .nup || target == .nx) }

    /// Files that something can be made of. None while that isn't known.
    var ready: [String] {
        isChecking || isAdding ? [] : paths.filter { states[$0]?.fits == true }
    }

    var canStart: Bool { !ready.isEmpty && (page == .convert || generation != nil) }

    func work(for files: [String]) -> FileWork {
        page == .convert
            ? .convert(files: files, target: target, level: UInt8(level))
            : .firmware(files: files, generation: generation ?? 0, lowersRequiredVersion: lowersRequiredVersion)
    }

    /// A firmware without keys can't be chosen. The choice stays if it still can be.
    func offer(_ choices: [FirmwareChoice]) {
        firmwares = choices
        if !choices.contains(where: { $0.generation == generation }) { generation = choices.first?.generation }
    }

    func add(_ urls: [URL]) {
        let before = adding
        let added = urls.map { $0.path(percentEncoded: false) }
        isAdding = true
        adding = Task {
            await before?.value
            let (core, known) = (core, paths)
            let fresh = await Task.detached { core.newFiles(known: known, added: added, opensFolders: false) }.value
            isAdding = false
            paths += fresh.filter { !paths.contains($0) }
            check()
        }
    }

    func remove(_ removed: Set<String>) {
        paths.removeAll { removed.contains($0) }
        check()
    }

    func removeAll() {
        paths = []
        check()
    }

    func forgetEnds() {
        ends = [:]
    }

    /// The results are there now, so another start would replace them.
    func note(_ files: [FileEnd]) {
        ends = Dictionary(files.map { ($0.path, $0.note) }, uniquingKeysWith: { first, _ in first })
        look()
    }

    private func check() {
        forgetEnds()
        look()
    }

    /// Looks at all files again.
    private func look() {
        let (core, work) = (core, work(for: paths))
        isChecking = !paths.isEmpty
        checking?.cancel()
        checking = Task {
            let states = await Task.detached { core.preview(work: work) }.value
            guard !Task.isCancelled else { return }
            self.states = Dictionary(states.map { ($0.path, $0) }, uniquingKeysWith: { first, _ in first })
            isChecking = false
        }
    }

    // MARK: The folder

    func setFolder(_ url: URL) {
        let (core, page, path) = (core, page, url.path(percentEncoded: false))
        folder = path
        Task {
            await Task.detached { core.setFolder(page: page, folder: path) }.value
            askDisk()
            check()
        }
    }

    func askDisk() {
        let (core, page) = (core, page)
        Task { space = await Task.detached { core.space(page: page, needed: nil) }.value }
    }
}
