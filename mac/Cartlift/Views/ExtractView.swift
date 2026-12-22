import SwiftUI

struct ExtractView: View {
    @Environment(AppModel.self) private var model
    @State private var selection = Set<String>()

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
                    ForEach(Array(card.rows.enumerated()), id: \.offset) { number, row in
                        GameRowView(row: row).tag("\(card.id)/\(number)/\(row.path)")
                    }
                    ForEach(Array(card.notes.enumerated()), id: \.offset) { NoteView($0.element).selectionDisabled() }
                } header: {
                    GameHeader(card: card)
                }
            }
            if let others = extract.games?.others, !others.isEmpty {
                Section {
                    ForEach(others, id: \.path) { file in
                        VStack(alignment: .leading, spacing: 2) {
                            Text(file.name).lineLimit(1).truncationMode(.middle).help(file.name)
                            NoteView(file.note).font(.callout)
                        }
                        .tag("other/0/\(file.path)")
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
        .contextMenu(forSelectionType: String.self) { chosen in
            Button(model.labels.remove) { remove(chosen) }.disabled(isLocked || chosen.isEmpty)
            Button(model.labels.removeAll) { extract.removeAll() }.disabled(isLocked)
        }
        .onDeleteCommand { remove(selection) }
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
        SaveTo(folder: extract.folder, space: extract.space, isLocked: isLocked) { extract.setFolder($0) }
    }

    /// A row stands for its file. The path comes after the second slash.
    private func remove(_ tags: Set<String>) {
        guard !isLocked else { return }
        extract.remove(Set(tags.compactMap { $0.split(separator: "/", maxSplits: 2).last.map(String.init) }))
        selection = []
    }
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
                    Text(name).font(.headline).foregroundStyle(.primary).lineLimit(1).help(name)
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
        .accessibilityElement(children: .combine)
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
