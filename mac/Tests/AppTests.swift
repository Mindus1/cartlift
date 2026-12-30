import XCTest

/// Uses the app as somebody would, with invented games, and takes pictures of what there is to see.
@MainActor
final class AppTests: XCTestCase {
    private var folder: URL!
    private var app: XCUIApplication!

    private var demo: URL { URL(filePath: ProcessInfo.processInfo.environment["CARTLIFT_DEMO"]!) }

    override func setUp() async throws {
        continueAfterFailure = false
        folder = FileManager.default.temporaryDirectory.appending(path: "cartlift-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    }

    override func tearDown() async throws {
        app?.terminate()
        try? FileManager.default.removeItem(at: folder)
    }

    /// Starts the app with settings of its own.
    private func start(files: [String] = [], keys: Bool = true, language: String = "en", dark: Bool = false, usualFolders: Bool = false) throws {
        let folders = ["extracted", "converted", "patched"].map { "\"\($0)\":\"\(folder.appending(path: $0).path)\"" }
        let prod = keys ? "\"prod_keys\":\"\(demo.appending(path: "prod.keys").path)\"," : ""
        let settings = folder.appending(path: "settings.json")
        let own = usualFolders ? "" : "\"folders\":{\(folders.joined(separator: ","))},"
        try "{\(prod)\(own)\"language\":\"english\"}".write(to: settings, atomically: true, encoding: .utf8)
        app = XCUIApplication()
        app.launchEnvironment["CARTLIFT_SETTINGS"] = settings.path
        app.launchEnvironment["CARTLIFT_FILES"] = files.map { demo.appending(path: $0).path }.joined(separator: ":")
        app.launchArguments += ["-AppleLanguages", "(\(language))", "-ApplePersistenceIgnoreState", "YES"]
        app.launchEnvironment["CARTLIFT_APPEARANCE"] = dark ? "dark" : "light"
        app.launch()
        XCTAssert(app.windows.firstMatch.waitForExistence(timeout: 20))
    }

    private func picture(_ name: String, of element: XCUIElement? = nil) {
        let attachment = XCTAttachment(screenshot: (element ?? app.windows.firstMatch).screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }

    private func go(to page: String) {
        app.typeKey(page, modifierFlags: .command)
    }

    /// Whatever shows this text, alone or as part of a longer one.
    private func text(_ part: String) -> XCUIElement {
        app.staticTexts.matching(NSPredicate(format: "label CONTAINS %@ OR value CONTAINS %@", part, part)).firstMatch
    }

    /// On macOS 15 a button in the toolbar is there twice, one inside of the other.
    private func button(_ identifier: String) -> XCUIElement {
        app.buttons.matching(identifier: identifier).firstMatch
    }

    private let games = ["Paper Lanterns [base].nsp", "Paper Lanterns [update 2 and DLC].nsp", "Garden.xci", "Not a game.nsp"]

    func testEmptyPages() throws {
        try start()
        XCTAssert(app.staticTexts["Drop Game Files Here"].waitForExistence(timeout: 5))
        XCTAssertFalse(button("start").isEnabled)
        picture("empty-extract")
        go(to: "2")
        picture("empty-convert")
        go(to: "3")
        picture("empty-firmware")
    }

    func testExtracting() throws {
        try start(files: games)
        XCTAssert(text("Paper Lanterns [base].nsp").waitForExistence(timeout: 20))
        XCTAssert(app.checkBoxes["part-1"].waitForExistence(timeout: 5))
        picture("extract")
        let start = button("start")
        XCTAssert(start.wait(for: \.isEnabled, toEqual: true, timeout: 10))
        start.click()
        XCTAssert(button("show-in-finder").waitForExistence(timeout: 60))
        picture("extract-done")
        let hello = folder.appending(path: "extracted/0100ABCD00002000/romfs/hello.txt")
        XCTAssert(FileManager.default.fileExists(atPath: hello.path))
        button("log").click()
        picture("extract-log")
        button("dismiss").click()
        XCTAssert(button("show-in-finder").waitForNonExistence(timeout: 5))
    }

    func testRemovingAFile() throws {
        try start(files: ["Garden.xci", "Not a game.nsp"])
        let row = text("Garden.xci")
        XCTAssert(row.waitForExistence(timeout: 20))
        row.click()
        app.typeKey(.delete, modifierFlags: [])
        XCTAssert(row.waitForNonExistence(timeout: 5))
        XCTAssert(text("Not a game.nsp").exists)
    }

    func testConverting() throws {
        try start(files: ["Garden.xci", "Paper Lanterns [update 1].nsp", "Not a game.nsp"])
        go(to: "2")
        XCTAssert(text("Garden.xci").waitForExistence(timeout: 20))
        XCTAssertFalse(app.sliders["level"].exists)
        app.radioButtons["NSZ"].click()
        XCTAssert(app.sliders["level"].waitForExistence(timeout: 5))
        XCTAssert(app.staticTexts["Becomes Garden.nsz"].waitForExistence(timeout: 10))
        picture("convert")
        app.typeKey(.return, modifierFlags: .command)
        XCTAssert(button("show-in-finder").waitForExistence(timeout: 60))
        XCTAssert(FileManager.default.fileExists(atPath: folder.appending(path: "converted/Garden.nsz").path))
        XCTAssert(text("The next start replaces Garden.nsz").waitForExistence(timeout: 10))
        picture("convert-done")
    }

    func testFirmware() throws {
        try start(files: ["Garden.xci"], dark: true)
        go(to: "3")
        XCTAssert(app.popUpButtons["firmware"].waitForExistence(timeout: 10))
        XCTAssertEqual(app.popUpButtons["firmware"].value as? String, "12.1.0")
        picture("firmware-dark")
        app.popUpButtons["firmware"].click()
        app.menuItems["4.0.0"].click()
        XCTAssertEqual(app.popUpButtons["firmware"].value as? String, "4.0.0")
    }

    func testCancellingAndQuitting() throws {
        try start(files: ["Paper Lanterns [base].nsp"])
        go(to: "2")
        app.radioButtons["NSZ"].click()
        // The highest level, or a fast Mac is done before it is stopped.
        XCTAssert(app.sliders["level"].waitForExistence(timeout: 5))
        app.sliders["level"].adjust(toNormalizedSliderPosition: 1)
        let start = button("start")
        XCTAssert(start.wait(for: \.isEnabled, toEqual: true, timeout: 20))
        start.click()
        XCTAssert(button("cancel").waitForExistence(timeout: 10))
        picture("job-running")
        // Closing the window asks, and so does quitting.
        app.typeKey("w", modifierFlags: .command)
        let keep = app.sheets.buttons["Keep Working"]
        XCTAssert(keep.waitForExistence(timeout: 5))
        picture("quit-question")
        keep.click()
        XCTAssert(button("cancel").exists)
        // Also from the Dock, where the window has to come back for the question.
        app.typeKey("m", modifierFlags: .command)
        app.typeKey("q", modifierFlags: .command)
        XCTAssert(keep.waitForExistence(timeout: 10))
        // Return doesn't stop anything.
        app.typeKey(.return, modifierFlags: [])
        app.typeKey(.escape, modifierFlags: [])
        XCTAssert(keep.waitForNonExistence(timeout: 5))
        XCTAssert(button("cancel").exists)
        app.typeKey("q", modifierFlags: .command)
        XCTAssert(keep.waitForExistence(timeout: 5))
        app.sheets.buttons["Stop and Quit"].click()
        XCTAssert(app.wait(for: .notRunning, timeout: 30))
        let left = try FileManager.default.subpathsOfDirectory(atPath: folder.path).filter { $0.contains("~cartlift") || $0.hasSuffix(".nsz") }
        XCTAssertEqual(left, [])
    }

    func testSettings() throws {
        try start(dark: false)
        app.typeKey(",", modifierFlags: .command)
        XCTAssert(app.staticTexts["Works for games up to firmware 12.1.0"].waitForExistence(timeout: 10))
        picture("settings", of: app.windows.containing(.button, identifier: "choose-prod.keys").firstMatch)
    }

    func testWithoutKeysInOtherLanguages() throws {
        try start(files: ["Garden.xci"], keys: false, language: "de")
        XCTAssert(text("Garden.xci").waitForExistence(timeout: 20))
        // Why it can't be opened stands below its name.
        XCTAssert(text("prod.keys deiner Konsole").waitForExistence(timeout: 5))
        picture("no-keys-german")
        app.terminate()
        try start(files: games, language: "ja", dark: true)
        XCTAssert(text("Paper Lanterns").waitForExistence(timeout: 20))
        picture("extract-japanese-dark")
    }

    func testAccessibility() throws {
        try start(files: games)
        XCTAssert(text("Paper Lanterns").waitForExistence(timeout: 20))
        var found: [String] = []
        for page in ["1", "2", "3"] {
            go(to: page)
            // The colors are Apple's, and there is a setting for more contrast.
            try app.performAccessibilityAudit(for: .all.subtracting(.contrast)) { issue in
                // Containers of SwiftUI, which VoiceOver passes over.
                let kinds: [XCUIElement.ElementType] = [.group, .touchBar, .other]
                // Apple's own button for the firmware, which `testFirmware` uses.
                let isKnown = issue.element?.elementType == .popUpButton && issue.compactDescription == "Action is missing"
                if let element = issue.element, !kinds.contains(element.elementType), !isKnown {
                    found.append("page \(page): \(issue.compactDescription) \(element.elementType.rawValue) \(element.identifier) \(element.label)")
                }
                return true
            }
        }
        XCTAssertEqual(found, [])
    }

    /// For the README, with nothing in them that only a test has.
    func testPicturesForTheReadme() throws {
        for dark in [false, true] {
            let look = dark ? "dark" : "light"
            try start(files: Array(games.prefix(2)), dark: dark, usualFolders: true)
            XCTAssert(text("Paper Lanterns [base].nsp").waitForExistence(timeout: 20))
            XCTAssert(button("start").wait(for: \.isEnabled, toEqual: true, timeout: 10))
            // Away from everything that has a help tag.
            app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.1, dy: 0.7)).hover()
            sleep(2)
            picture("readme-mac-\(look)")
            app.terminate()
        }
    }

    func testAbout() throws {
        try start()
        app.menuBars.menuBarItems["Cartlift"].click()
        app.menuItems["About Cartlift"].click()
        XCTAssert(app.dialogs.firstMatch.waitForExistence(timeout: 5) || app.windows.count > 1)
        picture("about", of: app.dialogs.firstMatch.exists ? app.dialogs.firstMatch : app.windows.element(boundBy: 0))
    }

    func testMenus() throws {
        try start()
        for menu in ["Cartlift", "File", "View"] {
            app.menuBars.menuBarItems[menu].click()
            picture("menu-\(menu.lowercased())", of: app.menuBars.menuBarItems[menu].menus.firstMatch)
            app.typeKey(.escape, modifierFlags: [])
        }
    }
}
