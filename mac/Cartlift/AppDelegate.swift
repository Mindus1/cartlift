import AppKit
import SwiftUI

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private var isAsking = false

    #if DEBUG
    /// Tests want to see both looks, whatever the system has.
    func applicationWillFinishLaunching(_ notification: Notification) {
        if let name = ProcessInfo.processInfo.environment["CARTLIFT_APPEARANCE"] {
            NSApp.appearance = NSAppearance(named: name == "dark" ? .darkAqua : .aqua)
        }
    }
    #endif

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }

    /// Files from the Dock or from "Open With".
    func application(_ application: NSApplication, open urls: [URL]) {
        AppModel.shared.add(urls)
    }

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        let model = AppModel.shared
        guard let job = model.job, job.isRunning else { return .terminateNow }
        guard !isAsking else { return .terminateCancel }
        isAsking = true
        let alert = NSAlert()
        alert.messageText = model.labels.quitTitle
        alert.informativeText = model.labels.quitText
        alert.addButton(withTitle: model.labels.quitConfirm).hasDestructiveAction = true
        alert.addButton(withTitle: model.labels.quitKeep).keyEquivalent = "\u{1b}"
        let answer = { (response: NSApplication.ModalResponse) in
            self.isAsking = false
            guard response == .alertFirstButtonReturn else {
                sender.reply(toApplicationShouldTerminate: false)
                return
            }
            job.cancel()
            Task {
                // It removes unfinished files first.
                await job.untilEnd()
                sender.reply(toApplicationShouldTerminate: true)
            }
        }
        if let window = sender.windows.first(where: { $0.isVisible && $0.canBecomeMain }) {
            // There is nothing left to ask about when the job ends by itself.
            Task {
                await job.untilEnd()
                if alert.window.sheetParent != nil { window.endSheet(alert.window, returnCode: .alertSecondButtonReturn) }
            }
            alert.beginSheetModal(for: window, completionHandler: answer)
        } else {
            answer(alert.runModal())
        }
        return .terminateLater
    }
}

/// Closing the window ends the app, so during a job it asks the same question before the window is gone.
struct WindowGuard: NSViewRepresentable {
    func makeNSView(context: Context) -> NSView { GuardView() }
    func updateNSView(_ view: NSView, context: Context) {}

    private final class GuardView: NSView {
        private var guardian: Guardian?

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            guard let window, guardian == nil else { return }
            let guardian = Guardian(original: window.delegate)
            window.delegate = guardian
            self.guardian = guardian
        }
    }

    /// Passes everything on to the delegate that SwiftUI has, except for one question.
    private final class Guardian: NSObject, NSWindowDelegate {
        private weak var original: (any NSWindowDelegate)?

        init(original: (any NSWindowDelegate)?) {
            self.original = original
        }

        func windowShouldClose(_ sender: NSWindow) -> Bool {
            if AppModel.shared.job?.isRunning == true {
                NSApp.terminate(nil)
                return false
            }
            return original?.windowShouldClose?(sender) ?? true
        }

        override func responds(to selector: Selector!) -> Bool {
            super.responds(to: selector) || original?.responds(to: selector) == true
        }

        override func forwardingTarget(for selector: Selector!) -> Any? {
            original?.responds(to: selector) == true ? original : super.forwardingTarget(for: selector)
        }
    }
}

/// The icon in the Dock with a bar while a job runs.
@MainActor
enum Dock {
    static func show(_ fraction: Double?) {
        let tile = NSApp.dockTile
        if let fraction {
            let view = tile.contentView as? ProgressTile ?? ProgressTile()
            view.fraction = fraction
            tile.contentView = view
        } else {
            tile.contentView = nil
        }
        tile.display()
    }

    private final class ProgressTile: NSView {
        var fraction = 0.0

        override func draw(_ dirtyRect: NSRect) {
            NSApp.applicationIconImage.draw(in: bounds)
            let track = NSRect(x: bounds.width * 0.14, y: bounds.height * 0.12, width: bounds.width * 0.72, height: bounds.height * 0.08)
            let shape = { (rect: NSRect) in NSBezierPath(roundedRect: rect, xRadius: rect.height / 2, yRadius: rect.height / 2) }
            NSColor.black.withAlphaComponent(0.55).setFill()
            shape(track.insetBy(dx: -2, dy: -2)).fill()
            var done = track
            done.size.width = max(track.height, track.width * fraction)
            NSColor.white.setFill()
            shape(done).fill()
        }
    }
}
