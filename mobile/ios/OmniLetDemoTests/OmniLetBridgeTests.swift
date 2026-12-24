import XCTest
@testable import OmniLetDemo

final class OmniLetBridgeTests: XCTestCase {
    func testAbiVersionIsOne() {
        XCTAssertEqual(OmniLetBridge.abiVersion(), 1)
    }

    func testCreateRejectsMissingDataDir() {
        let missing = "/definitely/not/here/omnilet-ios-tests"
        XCTAssertThrowsError(try OmniLetBridge(dataDir: missing))
    }

    func testCreateDestroysCleanlyWithTempDataDir() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("omnilet-bridge-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let bridge = try OmniLetBridge(dataDir: dir.path)
        XCTAssertEqual(bridge.destroy(), 0)
    }

    func testProbeScriptIncludesButtonRect() {
        XCTAssertTrue(E2ERuntime.pageStateJS.contains("buttonRect"))
        XCTAssertTrue(E2ERuntime.pageStateJS.contains("getBoundingClientRect"))
    }
}
