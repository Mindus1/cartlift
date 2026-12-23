import SwiftUI

/// Files with what becomes of them.
struct FileList: View {
    @Environment(AppModel.self) private var model
    let list: FileListModel
    @State private var selection = Set<String>()
    @FocusState private var hasFocus: Bool

    private var isLocked: Bool { model.isLocked(list.page) }

    var body: some View {
        List(list.paths, id: \.self, selection: $selection) { path in
            VStack(alignment: .leading, spacing: 2) {
                Text(URL(filePath: path).lastPathComponent).lineLimit(1).truncationMode(.middle).help(path)
                NoteView(note(for: path)).font(.callout)
                if list.ends[path]?.tone == .good, !isLocked, !list.isChecking, let again = list.states[path]?.again {
                    Text(again).font(.callout).foregroundStyle(.secondary)
                }
            }
            .padding(.vertical, 2)
        }
        .contextMenu(forSelectionType: String.self) { chosen in
            Button(model.labels.showInFinder) { showInFinder(Array(chosen)) }.disabled(chosen.isEmpty)
            Divider()
            Button(model.labels.remove) { remove(chosen) }.disabled(isLocked || chosen.isEmpty)
            Button(model.labels.removeAll) { list.removeAll() }.disabled(isLocked)
        }
        .onDeleteCommand { remove(selection) }
        .focused($hasFocus)
        // macOS 27 leaves the focus in the sidebar when a row is clicked.
        .onChange(of: selection) { if !selection.isEmpty { hasFocus = true } }
        .accessibilityLabel(model.labels.title(of: list.page))
        .accessibilityIdentifier("files")
    }

    private func note(for path: String) -> Note {
        if let end = list.ends[path] { return end }
        guard !list.isChecking, let state = list.states[path] else { return Note(tone: .neutral, text: model.labels.checking) }
        return state.note
    }

    private func remove(_ paths: Set<String>) {
        guard !isLocked else { return }
        list.remove(paths)
        selection = []
    }
}
