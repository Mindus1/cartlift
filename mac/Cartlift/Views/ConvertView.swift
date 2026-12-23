import SwiftUI

struct ConvertView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var list = model.convert
        let labels = model.labels
        let isLocked = model.isLocked(.convert)
        VStack(spacing: 0) {
            VStack(alignment: .leading, spacing: 10) {
                // Only what is encrypted needs keys, and an NSZ becomes an NSP without them.
                if list.target == .nsz { MissingKeys() }
                Picker(labels.convertTo, selection: $list.target) {
                    Text(verbatim: "NSP").tag(Target.nsp)
                    Text(verbatim: "NSZ").tag(Target.nsz)
                    Text(verbatim: "NUP").tag(Target.nup)
                    Text(verbatim: "NX").tag(Target.nx)
                }
                .pickerStyle(.segmented)
                .fixedSize()
                Text(about(list.target)).foregroundStyle(.secondary)
                if list.target == .nsz { level(list, labels) }
            }
            .disabled(isLocked)
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
            Divider()
            if list.paths.isEmpty {
                DropArea(title: dropTitle(list.target), hint: dropHint(list), offersFolders: list.takesFolders)
            } else {
                FileList(list: list)
                BottomBar {
                    SaveTo(folder: list.folder, isLocked: isLocked) { list.setFolder($0) }
                }
            }
        }
    }

    private func level(_ list: FileListModel, _ labels: Labels) -> some View {
        @Bindable var list = list
        return HStack(spacing: 10) {
            Text(labels.level).accessibilityHidden(true)
            Slider(value: $list.level, in: 1...22, step: 1) { Text(labels.level) }
                .labelsHidden()
                .frame(maxWidth: 300)
                .accessibilityIdentifier("level")
            Text(list.level, format: .number).monospacedDigit().frame(width: 24, alignment: .trailing)
            Text(labels.levelHint).font(.callout).foregroundStyle(.secondary)
        }
    }

    private func about(_ target: Target) -> String {
        switch target {
        case .nsp: model.labels.aboutNsp
        case .nsz: model.labels.aboutNsz
        case .nup: model.labels.aboutNup
        case .nx: model.labels.aboutNx
        }
    }

    private func dropTitle(_ target: Target) -> String {
        switch target {
        case .nsp, .nsz: model.labels.dropFiles
        case .nup: model.labels.dropFolderOrNx
        case .nx: model.labels.dropFolderOrNup
        }
    }

    private func dropHint(_ list: FileListModel) -> String {
        list.takesFolders ? model.labels.dropHintFolder : model.labels.dropHintPackages
    }
}
