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
