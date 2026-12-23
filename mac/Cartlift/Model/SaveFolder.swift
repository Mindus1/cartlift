import Foundation
import Observation

/// Where the results of a page go, and how much room there is.
@MainActor
@Observable
final class SaveFolder {
    let page: Page
    private(set) var path: String
    private(set) var space: Space?
    /// The folder itself, or the first one above it that is there already.
    private(set) var existing: String?

    private let core: Core
    /// Changes that Rust doesn't know yet. Until then nothing may start, or it would go to the old folder.
    private var changes = 0
    var isChanging: Bool { changes > 0 }
    @ObservationIgnored private var asking: Task<Void, Never>?
    @ObservationIgnored private var changing: Task<Void, Never>?

    init(core: Core, page: Page) {
        self.core = core
        self.page = page
        path = core.folder(page: page)
        ask(needed: nil)
    }

    func set(_ url: URL, needed: UInt64?, then: @escaping @MainActor () -> Void = {}) {
        path = url.path(percentEncoded: false)
        let (core, page, path, before) = (core, page, path, changing)
        changes += 1
        changing = Task {
            // They have to arrive in their order.
            await before?.value
            await inBackground { core.setFolder(page: page, folder: path) }
            changes -= 1
            ask(needed: needed)
            then()
        }
    }

    /// Only the last answer counts, however long an earlier one takes.
    func ask(needed: UInt64?) {
        let (core, page, path) = (core, page, path)
        asking?.cancel()
        asking = Task {
            let (space, existing) = await inBackground {
                var url = URL(filePath: path)
                while !FileManager.default.fileExists(atPath: url.path) && url.pathComponents.count > 1 { url.deleteLastPathComponent() }
                return (core.space(page: page, needed: needed), url.path)
            }
            guard !Task.isCancelled else { return }
            self.space = space
            self.existing = existing
        }
    }
}
