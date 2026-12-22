import SwiftUI
import UniformTypeIdentifiers

struct MainView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var model = model
        let page = model.page ?? .extract
        NavigationSplitView {
            List(Page.allCases, id: \.self, selection: $model.page) { page in
                Label(model.labels.title(of: page), systemImage: page.symbol)
            }
            .navigationSplitViewColumnWidth(min: 170, ideal: 200, max: 280)
        } detail: {
            VStack(spacing: 0) {
                content(of: page)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .dropDestination(for: URL.self) { urls, _ in
                        guard !model.isLocked else { return false }
                        model.add(urls)
                        return true
                    }
                if let job = model.job {
                    Divider()
                    JobBar(job: job)
                }
            }
            .navigationTitle(model.labels.title(of: page))
            .toolbar { toolbar(of: page) }
        }
        .fileImporter(isPresented: $model.isAddingFiles, allowedContentTypes: contentTypes(of: page), allowsMultipleSelection: true) {
            if case let .success(urls) = $0 { model.add(urls) }
        }
        .background {
            // One view can't have two of them.
            Color.clear.fileImporter(isPresented: $model.isAddingFolder, allowedContentTypes: [.folder], allowsMultipleSelection: true) {
                if case let .success(urls) = $0 { model.add(urls) }
            }
        }
        .onChange(of: page) { model.askDisk() }
        .onReceive(NotificationCenter.default.publisher(for: NSApplication.didBecomeActiveNotification)) { _ in model.askDisk() }
    }

    @ViewBuilder
    private func content(of page: Page) -> some View {
        switch page {
        case .extract: ExtractView()
        case .convert: ConvertView()
        case .firmware: FirmwareView()
        }
    }

    @ToolbarContentBuilder
    private func toolbar(of page: Page) -> some ToolbarContent {
        ToolbarItem {
            Button(model.labels.addFiles, systemImage: "plus") { model.isAddingFiles = true }
                .help(model.labels.addFiles)
                .disabled(model.isLocked)
                .accessibilityIdentifier("add-files")
        }
        ToolbarItem(placement: .primaryAction) {
            Button(title(of: page)) { model.start(page) }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut(.return)
                .disabled(!model.canStart(page))
                .help(model.isWorking && !model.isLocked ? model.labels.busy : title(of: page))
                .accessibilityIdentifier("start")
        }
    }

    private func title(of page: Page) -> String {
        page == .firmware ? model.labels.createCopy : model.labels.title(of: page)
    }

    private func contentTypes(of page: Page) -> [UTType] {
        let endings = switch page {
        case .extract: ["nsp", "nsz", "xci", "xcz", "nup", "nx"]
        case .firmware: ["nsp", "nsz", "xci", "xcz"]
        case .convert:
            switch model.convert.target {
            case .nsp, .nsz: ["nsp", "nsz", "xci", "xcz"]
            case .nup: ["nx"]
            case .nx: ["nup"]
            }
        }
        return endings.compactMap { UTType(filenameExtension: $0) }
    }
}

extension Page {
    var symbol: String {
        switch self {
        case .extract: "shippingbox"
        case .convert: "arrow.left.arrow.right"
        case .firmware: "cpu"
        }
    }
}
