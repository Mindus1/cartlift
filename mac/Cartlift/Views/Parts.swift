import SwiftUI

/// A sentence with the sign of its tone, so that the color isn't all there is.
struct NoteView: View {
    let note: Note

    init(_ note: Note) { self.note = note }

    var body: some View {
        if let symbol = note.tone.symbol {
            Label { Text(note.text) } icon: { Image(systemName: symbol).foregroundStyle(note.tone.color) }
                .labelStyle(.titleAndIcon)
        } else {
            Text(note.text).foregroundStyle(.secondary)
        }
    }
}

extension Tone {
    var symbol: String? {
        switch self {
        case .neutral: nil
        case .good: "checkmark.circle.fill"
        case .warning: "exclamationmark.triangle.fill"
        case .bad: "xmark.octagon.fill"
        }
    }

    var color: Color {
        switch self {
        case .neutral: .secondary
        case .good: .green
        case .warning: .yellow
        case .bad: .red
        }
    }
}

/// An empty page, on which files can be dropped.
struct DropArea: View {
    @Environment(AppModel.self) private var model
    let title: String
    let hint: String
    var offersFolders = false

    var body: some View {
        ContentUnavailableView {
            Label(title, systemImage: "square.and.arrow.down")
        } description: {
            Text(hint)
        } actions: {
            if offersFolders {
                Button(model.labels.addFolder) { model.isAddingFolder = true }
                    .accessibilityIdentifier("add-folder")
            }
            Button(model.labels.addFiles) { model.isAddingFiles = true }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

extension View {
    /// The look of the main button. Disabled it would be blue on blue, so then it looks like any other.
    @ViewBuilder
    func mainButton(isEnabled: Bool) -> some View {
        if isEnabled { buttonStyle(.borderedProminent) } else { disabled(true) }
    }
}

/// Shown where packages are needed and no keys are there.
struct MissingKeys: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        if let trouble = model.keys?.trouble {
            GroupBox {
                HStack(alignment: .firstTextBaseline) {
                    Image(systemName: "key.fill").foregroundStyle(.secondary)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(model.labels.noKeysTitle).fontWeight(.semibold)
                        Text(trouble).foregroundStyle(.secondary)
                    }
                    Spacer()
                    SettingsLink { Text(model.labels.openSettings) }
                }
                .padding(6)
            }
        }
    }
}

/// The folder for results, and what is free there.
struct SaveTo: View {
    @Environment(AppModel.self) private var model
    let folder: String
    let space: Space?
    let isLocked: Bool
    let onChange: (URL) -> Void
    @State private var isChoosing = false

    var body: some View {
        LabeledContent(model.labels.saveTo) {
            HStack {
                Image(nsImage: NSWorkspace.shared.icon(forFile: existing))
                    .resizable()
                    .frame(width: 16, height: 16)
                    .accessibilityHidden(true)
                Text((folder as NSString).abbreviatingWithTildeInPath)
                    .lineLimit(1)
                    .truncationMode(.middle)
                    .help(folder)
                Button(model.labels.change) { isChoosing = true }
                    .disabled(isLocked)
                    .accessibilityLabel("\(model.labels.saveTo): \(model.labels.change)")
                Spacer()
                if let note = space?.note { NoteView(note).font(.callout) }
            }
        }
        .fileImporter(isPresented: $isChoosing, allowedContentTypes: [.folder]) {
            if case let .success(url) = $0 { onChange(url) }
        }
        .fileDialogDefaultDirectory(URL(filePath: existing))
    }

    /// The folder is only made when there is something to put into it.
    private var existing: String {
        var url = URL(filePath: folder)
        while !FileManager.default.fileExists(atPath: url.path) && url.pathComponents.count > 1 { url.deleteLastPathComponent() }
        return url.path
    }
}

/// What is chosen below the files, in the material that macOS has for bars.
struct BottomBar<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        VStack(spacing: 0) {
            Divider()
            VStack(alignment: .leading, spacing: 12) { content }
                .padding(.horizontal, 20)
                .padding(.vertical, 14)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .background(.bar)
    }
}
