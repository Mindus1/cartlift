import SwiftUI

/// Which row it is. A file can have several, and rows of different games mustn't be taken for each other.
private struct RowID: Hashable {
    let card: String
    let number: Int
    let path: String
}

struct ExtractView: View {
    @Environment(AppModel.self) private var model
    @State private var selection = Set<RowID>()
    @FocusState private var hasFocus: Bool

    private var extract: ExtractModel { model.extract }
    private var isLocked: Bool { model.isLocked(.extract) }

    var body: some View {
        if extract.isEmpty {
            VStack {
                MissingKeys().padding([.top, .horizontal], 20)
                DropArea(title: model.labels.dropFiles, hint: model.labels.dropHintExtract)
            }
        } else {
            VStack(spacing: 0) {
                MissingKeys().padding([.top, .horizontal], 20)
                files
                BottomBar { options }
            }
        }
    }

    private var files: some View {
        List(selection: $selection) {
            ForEach(extract.games?.cards ?? [], id: \.id) { card in
                Section {
                    ForEach(rows(of: card), id: \.id) { GameRowView(row: $0.row) }
                    ForEach(notes(of: card), id: \.id) { NoteView($0.note).selectionDisabled() }
                } header: {
                    GameHeader(card: card)
                }
            }
            if let others = extract.games?.others, !others.isEmpty {
                Section {
                    ForEach(others, id: \.rowID) { file in
                        VStack(alignment: .leading, spacing: 2) {
                            Text(file.name).lineLimit(1).truncationMode(.middle).help(file.name)
                            NoteView(file.note).font(.callout)
                        }
                    }
                }
            }
            if extract.isReading && extract.isSlow {
                Section {
                    HStack {
                        ProgressView().controlSize(.small)
                        Text(model.labels.readingFiles).foregroundStyle(.secondary)
                    }
                    .selectionDisabled()
                }
            }
        }
        .contextMenu(forSelectionType: RowID.self) { chosen in
            Button(model.labels.showInFinder) { showInFinder(chosen.map(\.path)) }.disabled(chosen.isEmpty)
            Divider()
            Button(model.labels.remove) { remove(chosen) }.disabled(isLocked || chosen.isEmpty)
            Button(model.labels.removeAll) { extract.removeAll() }.disabled(isLocked)
        }
        .onDeleteCommand { remove(selection) }
        .focused($hasFocus)
        // macOS 27 leaves the focus in the sidebar when a row is clicked.
        .onChange(of: selection) { if !selection.isEmpty { hasFocus = true } }
        .accessibilityLabel(model.labels.title(of: .extract))
        .accessibilityIdentifier("files")
    }

    @ViewBuilder
    private var options: some View {
        @Bindable var extract = extract
        if let games = extract.games, !games.cards.isEmpty {
            let choices: [Binding<Bool>] = [$extract.parts.exefs, $extract.parts.romfs, $extract.parts.control, $extract.parts.dlc]
            VStack(alignment: .leading, spacing: 6) {
                Text(model.labels.whatToExtract).font(.headline)
                HStack(alignment: .top, spacing: 24) {
                    ForEach(Array(zip(games.parts, choices).enumerated()), id: \.offset) { index, item in
                        let (part, choice) = item
                        Toggle(isOn: part.isPossible ? choice : .constant(false)) {
                            Text(part.label)
                            Text(part.hint)
                        }
                        .toggleStyle(.checkbox)
                        .disabled(!part.isPossible || isLocked)
                        .accessibilityIdentifier("part-\(index)")
                    }
                }
            }
        }
        SaveTo(folder: extract.folder, isLocked: isLocked) { extract.folder.set($0, needed: extract.games?.needed) }
    }

    private func rows(of card: GameCard) -> [(id: RowID, row: GameRow)] {
        card.rows.enumerated().map { (RowID(card: card.id, number: $0.offset, path: $0.element.path), $0.element) }
    }

    private func notes(of card: GameCard) -> [(id: RowID, note: Note)] {
        // Counted on from the rows, so that they aren't taken for each other either.
        card.notes.enumerated().map { (RowID(card: card.id, number: card.rows.count + $0.offset, path: ""), $0.element) }
    }

    /// A row stands for its file.
    private func remove(_ rows: Set<RowID>) {
        guard !isLocked else { return }
        extract.remove(Set(rows.map(\.path)))
        selection = []
    }
}

extension OtherFile {
    fileprivate var rowID: RowID { RowID(card: "", number: 0, path: path) }
}

private struct GameHeader: View {
    let card: GameCard

    var body: some View {
        HStack(spacing: 12) {
            icon
                .frame(width: 48, height: 48)
                .clipShape(.rect(cornerRadius: 9))
                .accessibilityHidden(true)
            VStack(alignment: .leading, spacing: 2) {
                if let name = card.name {
                    Text(name).font(.headline).foregroundStyle(.primary).lineLimit(1).help(name).accessibilityAddTraits(.isHeader)
                }
                HStack(spacing: 10) {
                    Text(card.id).monospaced().textSelection(.enabled)
                    if let version = card.version { Text(version) }
                }
                .font(.callout)
                .foregroundStyle(.secondary)
            }
        }
        .padding(.vertical, 6)
    }

    @ViewBuilder
    private var icon: some View {
        if let data = card.icon, let image = NSImage(data: data) {
            Image(nsImage: image).resizable().scaledToFill()
        } else {
            Image(systemName: "gamecontroller").font(.title2).foregroundStyle(.secondary)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(.quaternary)
        }
    }
}

private struct GameRowView: View {
    let row: GameRow

    var body: some View {
        HStack {
            Text(row.label).frame(width: 150, alignment: .leading).lineLimit(1)
            Text(row.place)
                .foregroundStyle(row.isSameFile ? .secondary : .primary)
                .lineLimit(1)
                .truncationMode(.middle)
                .help(row.path)
            Spacer()
            if let hint = row.hint { Text(hint).foregroundStyle(.secondary) }
        }
    }
}
