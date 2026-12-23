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
    let folder: SaveFolder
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
    /// How many times files are on their way.
    private var arriving = 0
    /// Goes up when everything is read again. An answer from before doesn't count any more.
    @ObservationIgnored private var round = 0
    /// Whether the list is being worked through.
    @ObservationIgnored var isLocked: @MainActor () -> Bool = { false }

    init(core: Core) {
        self.core = core
        folder = SaveFolder(core: core, page: .extract)
    }

    var isEmpty: Bool { files.isEmpty && !(arriving > 0 && isSlow) }
    var isReading: Bool { arriving > 0 || files.contains { $0.found == nil } }
    var scanned: [ScannedFile] { files.compactMap(\.found) }
    var canStart: Bool { games?.hasWork == true && !isReading && !folder.isChanging && folder.space?.isTooSmall != true }

    func add(_ urls: [URL]) {
        let before = adding
        let added = urls.map { $0.path(percentEncoded: false) }
        arriving += 1
        startPatience()
        adding = Task {
            // What was dropped before is still coming.
            await before?.value
            let (core, known) = (core, files.map(\.path))
            let fresh = await inBackground { core.newFiles(known: known, added: added, opensFolders: true) }
            arriving -= 1
            guard !isLocked() else { return }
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
        round += 1
        for index in files.indices { files[index].found = nil }
        files.map(\.path).forEach(read)
        sortOut()
    }

    private func read(_ path: String) {
        let (core, round) = (core, round)
        startPatience()
        Task {
            let found = await inBackground { core.scan(path: path) }
            guard round == self.round, let index = files.firstIndex(where: { $0.path == path }) else { return }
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
            let games = await inBackground { core.games(files: scanned, parts: parts) }
            guard !Task.isCancelled else { return }
            self.games = games
            folder.ask(needed: games.needed)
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
}
