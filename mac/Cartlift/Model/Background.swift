import Foundation

/// Does work that may wait for a disk. Swift has only a few threads for its own tasks, and a drive that doesn't
/// answer would keep them all, so this has threads of its own.
func inBackground<T: Sendable>(_ work: @escaping @Sendable () -> T) async -> T {
    await withCheckedContinuation { continuation in
        DispatchQueue.global(qos: .userInitiated).async { continuation.resume(returning: work()) }
    }
}
