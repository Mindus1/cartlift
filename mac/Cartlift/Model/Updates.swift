import Combine
import Observation
import Sparkle
import SwiftUI

/// Sparkle looks for new versions, shows its own windows for them and replaces the app.
@MainActor
final class Updates: NSObject, ObservableObject, SPUUpdaterDelegate {
    @Published private(set) var canCheck = false
    private var controller: SPUStandardUpdaterController!

    override init() {
        super.init()
        // Tests don't want to be asked about updates, and without a key there are none.
        #if DEBUG
        let isTest = ProcessInfo.processInfo.environment["CARTLIFT_SETTINGS"] != nil
        #else
        let isTest = false
        #endif
        let key = Bundle.main.object(forInfoDictionaryKey: "SUPublicEDKey") as? String ?? ""
        let starts = !isTest && Data(base64Encoded: key)?.count == 32
        controller = SPUStandardUpdaterController(startingUpdater: starts, updaterDelegate: self, userDriverDelegate: nil)
        controller.updater.publisher(for: \.canCheckForUpdates).assign(to: &$canCheck)
    }

    var isAutomatic: Bool {
        get { controller.updater.automaticallyChecksForUpdates }
        set {
            objectWillChange.send()
            controller.updater.automaticallyChecksForUpdates = newValue
        }
    }

    func check() {
        controller.checkForUpdates(nil)
    }

    /// A job is finished before the app is replaced.
    nonisolated func updater(
        _ updater: SPUUpdater, shouldPostponeRelaunchForUpdate item: SUAppcastItem, untilInvokingBlock installHandler: @escaping () -> Void
    ) -> Bool {
        // Sparkle calls this on the main thread and wants to be called back there.
        nonisolated(unsafe) let install = installHandler
        return MainActor.assumeIsolated {
            guard let job = AppModel.shared.job, job.isRunning else { return false }
            Task {
                await job.untilEnd()
                install()
            }
            return true
        }
    }
}

struct CheckForUpdatesButton: View {
    @ObservedObject var updates: Updates
    let title: String

    var body: some View {
        Button(title) { updates.check() }.disabled(!updates.canCheck)
    }
}
