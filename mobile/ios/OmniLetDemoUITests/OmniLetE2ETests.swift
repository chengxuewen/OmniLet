import XCTest

final class OmniLetE2ETests: XCTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    private func waitForRectLabel(_ app: XCUIApplication) -> String {
        let label = app.staticTexts["omnilet-e2e-button-rect"]
        XCTAssertTrue(label.waitForExistence(timeout: 15))
        let predicate = NSPredicate(format: "label != '{}' AND label BEGINSWITH '{'")
        let expectation = XCTNSPredicateExpectation(predicate: predicate, object: label)
        XCTAssertEqual(XCTWaiter().wait(for: [expectation], timeout: 15), .completed)
        return label.label
    }

    func testFullScenario() {
        let app = XCUIApplication()
        app.launchEnvironment["OMNILET_E2E"] = "1"
        app.launch()

        let probe = app.buttons["omnilet-e2e-probe"]
        XCTAssertTrue(probe.waitForExistence(timeout: 30))
        let webButton = app.webViews.buttons["+1"]
        let buttonExposed = webButton.waitForExistence(timeout: 30)
        probe.tap()
        let rectText = waitForRectLabel(app)

        if buttonExposed {
            webButton.tap()
        } else {
            guard let data = rectText.data(using: .utf8),
                  let rect = try? JSONSerialization.jsonObject(with: data) as? [String: Double],
                  let x = rect["x"], let y = rect["y"],
                  let width = rect["width"], let height = rect["height"] else {
                XCTFail("buttonRect label unparseable: \(rectText)")
                return
            }
            let webView = app.webViews.firstMatch
            XCTAssertTrue(webView.exists)
            let frame = webView.frame
            let nx = (x + width / 2.0) / Double(frame.width)
            let ny = (y + height / 2.0) / Double(frame.height)
            webView.coordinate(withNormalizedOffset: CGVector(dx: nx, dy: ny)).tap()
        }
        Thread.sleep(forTimeInterval: 0.7)

        probe.tap()
        let write = app.buttons["omnilet-e2e-storage-write"]
        let read = app.buttons["omnilet-e2e-storage-read"]
        XCTAssertTrue(write.waitForExistence(timeout: 10))
        write.tap()
        XCTAssertTrue(read.waitForExistence(timeout: 10))
        read.tap()

        XCUIDevice.shared.press(.home)
        _ = app.wait(for: .runningBackground, timeout: 10)
        app.activate()
        XCTAssertTrue(probe.waitForExistence(timeout: 15))
        probe.tap()
        XCTAssertTrue(read.waitForExistence(timeout: 10))
        read.tap()
        Thread.sleep(forTimeInterval: 0.5)

        let destroy = app.buttons["omnilet-e2e-destroy"]
        XCTAssertTrue(destroy.waitForExistence(timeout: 10))
        destroy.tap()
    }
}

final class OmniLetGalleryUITests: XCTestCase {
    private let sectionTitles = ["Layout", "Text", "Buttons", "Lists", "State", "Input", "Updates"]

    override func setUp() {
        super.setUp()
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
    }

    private func modeButton(_ app: XCUIApplication, _ label: String) -> XCUIElement {
        app.buttons["shell-\(label)"]
    }

    private func waitForWebView(_ app: XCUIApplication, timeout: TimeInterval = 15) -> XCUIElement {
        let webView = app.webViews.firstMatch
        XCTAssertTrue(webView.waitForExistence(timeout: timeout))
        let heading = webView.staticTexts.containing(
            NSPredicate(format: "label BEGINSWITH %@", "Gallery section:")
        ).firstMatch
        XCTAssertTrue(heading.waitForExistence(timeout: timeout))
        return webView
    }

    private func tapWebSection(_ webView: XCUIElement, _ label: String,
                               file: StaticString = #filePath, line: UInt = #line) {
        let button = webView.buttons[label]
        XCTAssertTrue(button.waitForExistence(timeout: 10), "web nav \(label)", file: file, line: line)
        button.tap()
        let heading = webView.staticTexts["Gallery section: \(label.lowercased())"]
        XCTAssertTrue(heading.waitForExistence(timeout: 10), "web heading \(label)", file: file, line: line)
        sleep(1)
    }

    private func hmiClass(width: CGFloat, height: CGFloat) -> String {
        if width <= 599 || height <= 479 { return "compact" }
        if width <= 899 { return "medium" }
        return "expanded"
    }

    private func tapNativeSection(_ app: XCUIApplication, _ label: String,
                                  file: StaticString = #filePath, line: UInt = #line) {
        guard let index = sectionTitles.firstIndex(of: label) else {
            XCTFail("unknown section \(label)", file: file, line: line)
            return
        }
        let hmi = app.descendants(matching: .any)["hmi-view"]
        XCTAssertTrue(hmi.waitForExistence(timeout: 10), file: file, line: line)
        let frame = hmi.frame
        let klass = hmiClass(width: frame.width, height: frame.height)
        let point: CGVector
        if klass == "compact" {
            point = CGVector(dx: (CGFloat(index) + 0.5) / 7.0, dy: 22.0 / max(frame.height, 1))
        } else if klass == "medium" {
            let y = 8.0 + CGFloat(index) * 44.0 + 20.0
            point = CGVector(dx: 40.0 / max(frame.width, 1), dy: y / max(frame.height, 1))
        } else {
            let y = 16.0 + CGFloat(index) * 52.0 + 22.0
            point = CGVector(dx: 90.0 / max(frame.width, 1), dy: y / max(frame.height, 1))
        }
        hmi.coordinate(withNormalizedOffset: point).tap()
        sleep(1)
    }

    private func tapNativeField(_ app: XCUIApplication) {
        let hmi = app.descendants(matching: .any)["hmi-view"]
        XCTAssertTrue(hmi.waitForExistence(timeout: 8))
        let frame = hmi.frame
        let klass = hmiClass(width: frame.width, height: frame.height)
        let y: CGFloat
        let xRatio: CGFloat
        switch klass {
        case "compact":
            y = 44.0 + 8.0 + 24.0 + 6.0 + 8.0 + 20.0
            xRatio = 0.5
        case "medium":
            y = 8.0 + 24.0 + 6.0 + 8.0 + 20.0
            xRatio = (80.0 + (frame.width - 80.0) / 2.0) / max(frame.width, 1)
        default:
            y = 20.0 + 30.0 + 12.0 + 12.0 + 22.0
            xRatio = (180.0 + (frame.width - 180.0) / 2.0) / max(frame.width, 1)
        }
        hmi.coordinate(withNormalizedOffset: CGVector(dx: xRatio, dy: y / max(frame.height, 1))).tap()
    }

    func testGalleryMobileWebRegression() {
        let app = XCUIApplication()
        app.launch()
        addTeardownBlock {
            XCUIDevice.shared.orientation = .portrait
        }
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.buttons["Layout"].waitForExistence(timeout: 15))
        tapWebSection(webView, "Input")

        let field = webView.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        field.tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 10))
        field.typeText("abc")
        XCTAssertEqual(field.value as? String, "abc")

        XCUIDevice.shared.orientation = .landscapeLeft
        XCTAssertTrue(webView.buttons["Updates"].waitForExistence(timeout: 10))
        XCTAssertGreaterThan(app.windows.firstMatch.frame.width, app.windows.firstMatch.frame.height)
        XCTAssertEqual(webView.textFields.firstMatch.value as? String, "abc")

        XCUIDevice.shared.orientation = .portrait
        XCTAssertTrue(webView.buttons["Layout"].waitForExistence(timeout: 10))
        XCTAssertEqual(webView.textFields.firstMatch.value as? String, "abc")
    }

    func testGalleryNativeSwitchAndStateRetention() {
        let app = XCUIApplication()
        app.launch()
        addTeardownBlock {
            XCUIDevice.shared.orientation = .portrait
        }
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.buttons["Layout"].waitForExistence(timeout: 15))
        tapWebSection(webView, "Input")
        let field = webView.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        field.tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 10))
        field.typeText("abc")
        XCTAssertEqual(field.value as? String, "abc")

        let nativeButton = modeButton(app, "Native")
        XCTAssertTrue(nativeButton.waitForExistence(timeout: 5))
        nativeButton.tap()
        sleep(2)
        XCTAssertFalse(app.alerts["Native unavailable"].exists)
        var shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "native-input-portrait"
        shot.lifetime = .keepAlways
        add(shot)

        tapNativeSection(app, "Text")
        shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "native-text-portrait"
        shot.lifetime = .keepAlways
        add(shot)

        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(2)
        XCTAssertFalse(app.alerts["Native unavailable"].exists)
        XCTAssertGreaterThan(app.windows.firstMatch.frame.width, app.windows.firstMatch.frame.height)
        shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "native-landscape"
        shot.lifetime = .keepAlways
        add(shot)

        modeButton(app, "Web").tap()
        sleep(1)
        XCTAssertTrue(webView.waitForExistence(timeout: 5))
        tapWebSection(webView, "Input")
        XCTAssertEqual(webView.textFields.firstMatch.value as? String, "abc")
        XCUIDevice.shared.orientation = .portrait
        XCTAssertTrue(webView.buttons["Layout"].waitForExistence(timeout: 10))
    }

    func testGalleryMobileWebInputFocusDoesNotZoom() {
        let app = XCUIApplication()
        app.launch()
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.buttons["Input"].waitForExistence(timeout: 15))
        tapWebSection(webView, "Input")
        let field = webView.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        let before = field.frame
        field.tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 10))
        sleep(1)
        let focused = field.frame
        XCTAssertEqual(focused.width, before.width, accuracy: 1.5)
        XCTAssertEqual(focused.height, before.height, accuracy: 1.5)
        let focusedShot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        focusedShot.name = "web-input-focused"
        focusedShot.lifetime = .keepAlways
        add(focusedShot)
        tapWebSection(webView, "Layout")
        tapWebSection(webView, "Input")
        let restored = webView.textFields.firstMatch
        XCTAssertTrue(restored.waitForExistence(timeout: 10))
        XCTAssertEqual(restored.frame.width, before.width, accuracy: 1.5)
        XCTAssertEqual(restored.frame.height, before.height, accuracy: 1.5)
        let restoredShot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        restoredShot.name = "web-input-restored"
        restoredShot.lifetime = .keepAlways
        add(restoredShot)
    }

    func testGalleryWebChineseTextRenders() {
        let app = XCUIApplication()
        app.launch()
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.staticTexts["Gallery section: layout"].waitForExistence(timeout: 15))
        tapWebSection(webView, "Text")
        let chinese = webView.staticTexts.containing(NSPredicate(format: "label CONTAINS %@", "万应画廊")).firstMatch
        XCTAssertTrue(chinese.waitForExistence(timeout: 15))
    }

    func testGalleryNativeInteractions() {
        let app = XCUIApplication()
        app.launch()
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.buttons["Layout"].waitForExistence(timeout: 15))
        struct Plan {
            let section: String
            let name: String
            let targets: [String]
        }
        let plans = [
            Plan(section: "Buttons", name: "buttons", targets: ["Increment", "Increment", "Echo tap"]),
            Plan(section: "Buttons", name: "buttons-reset", targets: ["Reset"]),
            Plan(section: "Lists", name: "lists", targets: ["Add item", "Toggle panel"]),
            Plan(section: "Lists", name: "lists-remove", targets: ["Remove"]),
            Plan(section: "State", name: "state", targets: ["Reactive +1", "Ref +1"]),
            Plan(section: "State", name: "state-reset", targets: ["Reset"]),
            Plan(section: "Updates", name: "updates", targets: ["Tick update"]),
            Plan(section: "Updates", name: "updates-reset", targets: ["Reset updates"]),
        ]
        func screenshot(_ name: String) {
            let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
            shot.name = name
            shot.lifetime = .keepAlways
            add(shot)
        }
        func webButton(_ label: String) -> XCUIElement {
            let query = webView.buttons.matching(NSPredicate(format: "label == %@", label))
            return query.count > 0 ? query.element(boundBy: 0) : webView.staticTexts.matching(NSPredicate(format: "label == %@", label)).element(boundBy: 0)
        }
        let expectedText: [String: [String]] = [
            "buttons": ["Count: 2", "Echo: tapped"],
            "buttons-reset": ["Count: 0", "Echo: reset"],
            "lists": ["Items: 3"],
            "lists-remove": ["Items: 2"],
            "state": ["Reactive count: 1", "Ref counter: 8", "Computed doubled: 2", "Watch log: 0 -> 1"],
            "state-reset": ["Reactive count: 0", "Ref counter: 0"],
            "updates": ["Updates: 1", "Partial update note: tick 1"],
            "updates-reset": ["Updates: 0", "Partial update note: reset"],
        ]
        var coordinates: [[CGPoint]] = []
        for plan in plans {
            tapWebSection(webView, plan.section)
            var points: [CGPoint] = []
            for target in plan.targets {
                let element = webButton(target)
                XCTAssertTrue(element.waitForExistence(timeout: 5), "web target \(target)")
                points.append(CGPoint(x: element.frame.midX, y: element.frame.midY))
                element.tap()
                sleep(1)
            }
            for text in expectedText[plan.name] ?? [] {
                XCTAssertTrue(webView.staticTexts[text].waitForExistence(timeout: 5), "web text \(text)")
            }
            if plan.name == "lists" {
                XCTAssertFalse(webView.staticTexts["Conditional panel visible"].exists)
            }
            coordinates.append(points)
            screenshot("interactions-web-\(plan.name)")
        }
        modeButton(app, "Native").tap()
        sleep(2)
        XCTAssertFalse(app.alerts["Native unavailable"].exists)
        let appFrame = app.frame
        for (plan, points) in zip(plans, coordinates) {
            tapNativeSection(app, plan.section)
            for point in points {
                let normalized = CGVector(dx: point.x / appFrame.width, dy: point.y / appFrame.height)
                app.coordinate(withNormalizedOffset: normalized).tap()
                sleep(1)
            }
            XCTAssertFalse(app.alerts["Native unavailable"].exists)
            screenshot("interactions-native-\(plan.name)")
        }
    }

    func testGalleryWebInputFocusSwitchKeepsKeyboard() {
        let app = XCUIApplication()
        app.launch()
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.buttons["Input"].waitForExistence(timeout: 15))
        tapWebSection(webView, "Input")
        let first = webView.textFields.element(boundBy: 0)
        let second = webView.textFields.element(boundBy: 1)
        XCTAssertTrue(first.waitForExistence(timeout: 10))
        XCTAssertTrue(second.exists)
        first.tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 10))
        first.typeText("abc")
        XCTAssertEqual(first.value as? String, "abc")
        second.tap()
        sleep(1)
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        second.typeText("xyz")
        sleep(1)
        XCTAssertEqual(second.value as? String, "xyz")
        XCTAssertEqual(first.value as? String, "abc")
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = "web-input-focus-switch"
        shot.lifetime = .keepAlways
        add(shot)
    }

    func testGalleryWebZoomGesturesDoNotZoom() {
        let app = XCUIApplication()
        app.launch()
        addTeardownBlock {
            XCUIDevice.shared.orientation = .portrait
        }
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.buttons["State"].waitForExistence(timeout: 15))
        tapWebSection(webView, "State")
        let button = webView.buttons["Reactive +1"]
        XCTAssertTrue(button.waitForExistence(timeout: 10))
        let heading = webView.staticTexts["Gallery section: state"]
        XCTAssertTrue(heading.waitForExistence(timeout: 5))
        let buttonBefore = button.frame
        let headingBefore = heading.frame

        webView.pinch(withScale: 2.0, velocity: 1.0)
        sleep(1)
        XCTAssertEqual(button.frame.origin.x, buttonBefore.origin.x, accuracy: 1.5)
        XCTAssertEqual(button.frame.origin.y, buttonBefore.origin.y, accuracy: 1.5)
        XCTAssertEqual(button.frame.width, buttonBefore.width, accuracy: 1.5)
        XCTAssertEqual(button.frame.height, buttonBefore.height, accuracy: 1.5)
        XCTAssertEqual(heading.frame.width, headingBefore.width, accuracy: 1.5)
        XCTAssertEqual(heading.frame.height, headingBefore.height, accuracy: 1.5)

        let coordinate = button.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        coordinate.doubleTap()
        sleep(1)
        XCTAssertEqual(button.frame.origin.x, buttonBefore.origin.x, accuracy: 1.5)
        XCTAssertEqual(button.frame.origin.y, buttonBefore.origin.y, accuracy: 1.5)
        XCTAssertEqual(button.frame.width, buttonBefore.width, accuracy: 1.5)
        XCTAssertEqual(button.frame.height, buttonBefore.height, accuracy: 1.5)

        heading.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).doubleTap()
        sleep(1)
        XCTAssertEqual(heading.frame.width, headingBefore.width, accuracy: 1.5)
        XCTAssertEqual(heading.frame.height, headingBefore.height, accuracy: 1.5)

        tapWebSection(webView, "Input")
        let field = webView.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        let fieldBefore = field.frame
        field.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).doubleTap()
        sleep(1)
        XCTAssertEqual(field.frame.origin.x, fieldBefore.origin.x, accuracy: 1.5)
        XCTAssertEqual(field.frame.origin.y, fieldBefore.origin.y, accuracy: 1.5)
        XCTAssertEqual(field.frame.width, fieldBefore.width, accuracy: 1.5)
        XCTAssertEqual(field.frame.height, fieldBefore.height, accuracy: 1.5)

        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = "web-zoom-gestures-after"
        shot.lifetime = .keepAlways
        add(shot)
    }

    func testGalleryWebDoubleTapDoesNotZoom() {
        let app = XCUIApplication()
        app.launch()
        addTeardownBlock {
            XCUIDevice.shared.orientation = .portrait
        }
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.buttons["State"].waitForExistence(timeout: 15))
        tapWebSection(webView, "State")
        let countLabel = webView.staticTexts.containing(NSPredicate(format: "label BEGINSWITH %@", "Reactive count:")).firstMatch
        XCTAssertTrue(countLabel.waitForExistence(timeout: 10))
        let button = webView.buttons["Reactive +1"]
        XCTAssertTrue(button.waitForExistence(timeout: 5))
        let before = button.frame
        let labelBefore = countLabel.label
        let beforeShot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        beforeShot.name = "double-tap-before"
        beforeShot.lifetime = .keepAlways
        add(beforeShot)
        button.doubleTap()
        sleep(1)
        let after = button.frame
        XCTAssertEqual(after.origin.x, before.origin.x, accuracy: 1.5)
        XCTAssertEqual(after.origin.y, before.origin.y, accuracy: 1.5)
        XCTAssertEqual(after.width, before.width, accuracy: 1.5)
        XCTAssertEqual(after.height, before.height, accuracy: 1.5)
        XCTAssertNotEqual(countLabel.label, labelBefore)
        let afterShot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        afterShot.name = "double-tap-after"
        afterShot.lifetime = .keepAlways
        add(afterShot)

        let heading = webView.staticTexts["Gallery section: state"]
        XCTAssertTrue(heading.waitForExistence(timeout: 5))
        let headingBefore = heading.frame
        heading.doubleTap()
        sleep(1)
        let headingAfter = heading.frame
        XCTAssertEqual(headingAfter.origin.x, headingBefore.origin.x, accuracy: 1.5)
        XCTAssertEqual(headingAfter.origin.y, headingBefore.origin.y, accuracy: 1.5)
        XCTAssertEqual(headingAfter.width, headingBefore.width, accuracy: 1.5)
        XCTAssertEqual(headingAfter.height, headingBefore.height, accuracy: 1.5)

        tapWebSection(webView, "Input")
        let field = webView.textFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 10))
        let fieldBefore = field.frame
        field.doubleTap()
        sleep(1)
        let fieldAfter = field.frame
        XCTAssertEqual(fieldAfter.origin.x, fieldBefore.origin.x, accuracy: 1.5)
        XCTAssertEqual(fieldAfter.origin.y, fieldBefore.origin.y, accuracy: 1.5)
        XCTAssertEqual(fieldAfter.width, fieldBefore.width, accuracy: 1.5)
        XCTAssertEqual(fieldAfter.height, fieldBefore.height, accuracy: 1.5)
    }

    func testGalleryNativeInput() {
        let app = XCUIApplication()
        app.launch()
        addTeardownBlock {
            XCUIDevice.shared.orientation = .portrait
        }
        let webView = waitForWebView(app)
        XCTAssertTrue(webView.buttons["Input"].waitForExistence(timeout: 15))
        tapWebSection(webView, "Input")
        let nativeButton = modeButton(app, "Native")
        XCTAssertTrue(nativeButton.waitForExistence(timeout: 5))
        nativeButton.tap()
        sleep(2)
        XCTAssertFalse(app.alerts["Native unavailable"].exists)
        tapNativeField(app)
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 8))
        app.typeText("abc")
        sleep(1)
        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = "native-input-typed"
        shot.lifetime = .keepAlways
        add(shot)
        let screenShot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        screenShot.name = "native-input-screen"
        screenShot.lifetime = .keepAlways
        add(screenShot)
        XCTAssertFalse(app.alerts["Native unavailable"].exists)
    }
}
