import XCTest
@testable import OmniLetDemo

final class PackageSchemeHandlerTests: XCTestCase {
    private func makeRoot() throws -> URL {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("omnilet-scheme-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        try Data("<html></html>".utf8).write(to: root.appendingPathComponent("index.html"))
        return root
    }

    func testTraversalDenied() throws {
        let root = try makeRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        XCTAssertNil(PackageSchemeHandler.resolve(packageRoot: root, requestPath: "/../secret.txt"))
        XCTAssertNil(PackageSchemeHandler.resolve(packageRoot: root, requestPath: "/..%2fsecret.txt"))
        XCTAssertNil(PackageSchemeHandler.resolve(packageRoot: root, requestPath: "/%2e%2e/secret.txt"))
    }

    func testValidAssetServedWithMime() throws {
        let root = try makeRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let resolved = PackageSchemeHandler.resolve(packageRoot: root, requestPath: "/index.html")
        XCTAssertEqual(resolved?.lastPathComponent, "index.html")
        XCTAssertEqual(PackageSchemeHandler.mimeType(for: "index.html"), "text/html")
        let defaultResolved = PackageSchemeHandler.resolve(packageRoot: root, requestPath: "/")
        XCTAssertEqual(defaultResolved?.lastPathComponent, "index.html")
    }
}
