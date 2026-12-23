import SwiftUI

struct SettingsView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        let labels = model.labels
        Form {
            Section {
                KeyRow(name: "prod.keys", file: model.keys?.prod, choose: { choose(prod: $0) }, forget: nil)
                KeyRow(
                    name: "title.keys", file: model.keys?.title, choose: { choose(title: $0) },
                    forget: model.keys?.title.path == nil ? nil : { model.choose(prod: model.keys?.prod.path, title: nil) })
            } header: {
                Text(labels.keys)
            } footer: {
                Text(labels.keysHint).foregroundStyle(.secondary).frame(maxWidth: .infinity, alignment: .leading)
            }
            Section(labels.updates) { AutomaticUpdates(updates: model.updates) }
        }
        .formStyle(.grouped)
        .frame(width: 520)
        .fixedSize(horizontal: false, vertical: true)
    }

    private func choose(prod url: URL) {
        model.choose(prod: url.path(percentEncoded: false), title: model.keys?.title.path)
    }

    private func choose(title url: URL) {
        model.choose(prod: model.keys?.prod.path, title: url.path(percentEncoded: false))
    }
}

private struct KeyRow: View {
    @Environment(AppModel.self) private var model
    let name: String
    let file: KeyFile?
    let choose: (URL) -> Void
    let forget: (() -> Void)?
    @State private var isChoosing = false

    var body: some View {
        LabeledContent {
            HStack {
                if let forget {
                    Button(model.labels.remove, action: forget).accessibilityIdentifier("forget-\(name)")
                }
                Button(file?.path == nil ? model.labels.choose : model.labels.change) { isChoosing = true }
                    .accessibilityIdentifier("choose-\(name)")
            }
        } label: {
            Text(verbatim: name)
            if let path = file?.path {
                Text((path as NSString).abbreviatingWithTildeInPath).lineLimit(1).truncationMode(.middle).help(path)
            }
            if let note = file?.note { NoteView(note) }
        }
        .fileImporter(isPresented: $isChoosing, allowedContentTypes: [.data]) {
            if case let .success(url) = $0 { choose(url) }
        }
        // The usual places begin with a dot.
        .fileDialogBrowserOptions(.includeHiddenFiles)
    }
}

private struct AutomaticUpdates: View {
    @Environment(AppModel.self) private var model
    @ObservedObject var updates: Updates

    var body: some View {
        Toggle(isOn: Binding(get: { updates.isAutomatic }, set: { updates.isAutomatic = $0 })) {
            Text(model.labels.updatesAutomatic)
            Text(model.labels.updatesAutomaticHint)
        }
        .accessibilityIdentifier("automatic-updates")
        LabeledContent("Cartlift \(Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "")") {
            CheckForUpdatesButton(updates: updates, title: model.labels.checkForUpdates)
        }
    }
}
