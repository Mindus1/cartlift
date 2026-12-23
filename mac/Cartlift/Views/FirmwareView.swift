import SwiftUI

struct FirmwareView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var list = model.firmware
        let labels = model.labels
        let isLocked = model.isLocked(.firmware)
        VStack(spacing: 0) {
            VStack(alignment: .leading, spacing: 12) {
                MissingKeys()
                Text(labels.firmwareAbout).fixedSize(horizontal: false, vertical: true)
                Label {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(labels.firmwareSignature)
                        Text(labels.firmwareCrash)
                        Text(labels.firmwareUntested)
                    }
                } icon: {
                    Image(systemName: Tone.warning.symbol!).foregroundStyle(.yellow)
                }
                .font(.callout)
                .fixedSize(horizontal: false, vertical: true)
                HStack(alignment: .firstTextBaseline, spacing: 24) {
                    Picker(labels.firmwareTarget, selection: $list.generation) {
                        if list.firmwares.isEmpty { Text(labels.nothingToChoose).tag(UInt8?.none) }
                        ForEach(list.firmwares, id: \.generation) { Text(verbatim: $0.name).tag(UInt8?.some($0.generation)) }
                    }
                    .fixedSize()
                    .disabled(list.firmwares.isEmpty)
                    .accessibilityIdentifier("firmware")
                    Toggle(isOn: $list.lowersRequiredVersion) {
                        Text(labels.lowerRequired)
                        Text(labels.lowerRequiredHint)
                    }
                    .toggleStyle(.checkbox)
                    .accessibilityIdentifier("lower-required")
                }
                if list.firmwares.isEmpty && model.keys?.trouble == nil && model.keys != nil {
                    NoteView(Note(tone: .warning, text: labels.firmwareNoKeys))
                }
            }
            .disabled(isLocked)
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
            Divider()
            if list.paths.isEmpty {
                DropArea(title: labels.dropFiles, hint: labels.dropHintPackages)
            } else {
                FileList(list: list)
                BottomBar {
                    SaveTo(folder: list.folder, space: list.space, isLocked: isLocked) { list.setFolder($0) }
                }
            }
        }
    }
}
