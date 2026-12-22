import Foundation
import Observation

/// The files of the Extract page and the games in them.
@MainActor
@Observable
final class ExtractModel {
    struct File: Identifiable {
        let path: String
        /// Nothing while it is being read.
        var found: ScannedFile?
        var id: String { path }
        var name: String { URL(filePath: path).lastPathComponent }
    }

    private(set) var files: [File] = []
    private(set) var games: Games?
    private(set) var space: Space?
    private(set) var folder: String
    /// Reading takes longer than one would wait without noticing.
    private(set) var isSlow = false
    var parts = Parts(exefs: true, romfs: true, control: true, dlc: true) {
        didSet { if parts != oldValue { sortOut() } }
    }
    @ObservationIgnored var hasToReadAgain = false
    @ObservationIgnored var isWaitingForKeys = true

    private let core: Core
    @ObservationIgnored private var adding: Task<Void, Never>?
    @ObservationIgnored private var sorting: Task<Void, Never>?
    @ObservationIgnored private var patience: Task<Void, Never>?
    private var isAdding = false

    init(core: Core) {
        self.core = core
        folder = core.folder(page: .extract)
        askDisk()
    }

    var isEmpty: Bool { files.isEmpty && !(isAdding && isSlow) }
    var isReading: Bool { isAdding || files.contains { $0.found == nil } }
    var scanned: [ScannedFile] { files.compactMap(\.found) }
    var canStart: Bool { games?.hasWork == true && !isReading && space?.isTooSmall != true }

    func add(_ urls: [URL]) {
        let before = adding
        let added = urls.map { $0.path(percentEncoded: false) }
        isAdding = true
        startPatience()
        adding = Task {
            // What was dropped before is still coming.
            await before?.value
            let (core, known) = (core, files.map(\.path))
            let fresh = await Task.detached { core.newFiles(known: known, added: added, opensFolders: true) }.value
            isAdding = false
            // What came in between may be the same.
            files += fresh.filter { path in !files.contains { $0.path == path } }.map { File(path: $0) }
            if !isWaitingForKeys { fresh.forEach(read) }
            sortOut()
        }
    }

    func remove(_ paths: Set<String>) {
        files.removeAll { paths.contains($0.path) }
        sortOut()
    }

    func removeAll() {
        files = []
        sortOut()
    }

    func readAgain() {
        hasToReadAgain = false
        for index in files.indices { files[index].found = nil }
        files.map(\.path).forEach(read)
        sortOut()
    }

    private func read(_ path: String) {
        let core = core
        startPatience()
        Task {
            let found = await Task.detached { core.scan(path: path) }.value
            guard let index = files.firstIndex(where: { $0.path == path }) else { return }
            files[index].found = found
            sortOut()
        }
    }

    private func sortOut() {
        if !isReading {
            patience?.cancel()
            patience = nil
            isSlow = false
        }
        let (core, scanned, parts) = (core, scanned, parts)
        sorting?.cancel()
        sorting = Task {
            let games = await Task.detached { core.games(files: scanned, parts: parts) }.value
            guard !Task.isCancelled else { return }
            self.games = games
            askDisk()
        }
    }

    private func startPatience() {
        guard patience == nil else { return }
        patience = Task {
            try? await Task.sleep(for: .milliseconds(200))
            guard !Task.isCancelled else { return }
            isSlow = isReading
            patience = nil
        }
    }

    // MARK: The folder

    func setFolder(_ url: URL) {
        let (core, path) = (core, url.path(percentEncoded: false))
        folder = path
        Task {
            await Task.detached { core.setFolder(page: .extract, folder: path) }.value
            askDisk()
        }
    }

    func askDisk() {
        let (core, needed) = (core, games?.needed)
        Task { space = await Task.detached { core.space(page: .extract, needed: needed) }.value }
    }
}
