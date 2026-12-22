import SwiftUI

@main
struct CartliftApp: App {
    @NSApplicationDelegateAdaptor private var delegate: AppDelegate
    private let model = AppModel.shared

    var body: some Scene {
        Window("Cartlift", id: "main") {
            MainView()
                .environment(model)
                .frame(minWidth: 760, minHeight: 560)
                .background(WindowGuard())
        }
        .defaultSize(width: 980, height: 680)
        .commands { MainCommands(model: model) }

        Settings {
            SettingsView().environment(model)
        }
    }
}

private struct MainCommands: Commands {
    @Bindable var model: AppModel

    private var labels: Labels { model.labels }

    var body: some Commands {
        CommandGroup(after: .appInfo) {
            CheckForUpdatesButton(updates: model.updates, title: labels.checkForUpdates)
        }
        CommandGroup(replacing: .newItem) {
            Button(labels.addFiles) { model.isAddingFiles = true }
                .keyboardShortcut("o")
                .disabled(model.isLocked)
            Button(labels.addFolder) { model.isAddingFolder = true }
                .keyboardShortcut("o", modifiers: [.command, .shift])
                .disabled(model.isLocked || !model.takesFolders)
            Divider()
            Button(labels.showInFinder) { model.showResult() }
                .keyboardShortcut("r", modifiers: [.command, .shift])
                .disabled(model.job?.end?.show == nil)
        }
        CommandGroup(before: .sidebar) {
            ForEach(Array(Page.allCases.enumerated()), id: \.element) { index, page in
                Button(labels.title(of: page)) { model.page = page }
                    .keyboardShortcut(KeyEquivalent(Character("\(index + 1)")))
            }
            Divider()
        }
        SidebarCommands()
        CommandGroup(replacing: .help) {
            Link(labels.help, destination: URL(string: "https://github.com/Mindus1/cartlift#readme")!)
        }
    }
}
