import Foundation
import WebKit

final class PackageSchemeHandler: NSObject, WKURLSchemeHandler {
    static let scheme = "omnilet"
    static let host = "appassets"

    private let packageRoot: URL

    init(packageRoot: URL) {
        self.packageRoot = packageRoot.standardizedFileURL.resolvingSymlinksInPath()
    }

    static func resolve(packageRoot: URL, requestPath: String) -> URL? {
        let decoded = requestPath.removingPercentEncoding ?? requestPath
        let relative = decoded.hasPrefix("/") ? String(decoded.dropFirst()) : decoded
        if relative.split(separator: "/").contains("..") {
            return nil
        }
        let root = packageRoot.standardizedFileURL.resolvingSymlinksInPath()
        let name = relative.isEmpty ? "index.html" : relative
        let candidate = root.appendingPathComponent(name).standardizedFileURL
        guard candidate.path.hasPrefix(root.path + "/") else {
            return nil
        }
        return candidate
    }

    static func mimeType(for path: String) -> String {
        let lower = path.lowercased()
        if lower.hasSuffix(".html") || lower.hasSuffix(".htm") { return "text/html" }
        if lower.hasSuffix(".js") { return "application/javascript" }
        if lower.hasSuffix(".css") { return "text/css" }
        if lower.hasSuffix(".json") { return "application/json" }
        if lower.hasSuffix(".png") { return "image/png" }
        if lower.hasSuffix(".svg") { return "image/svg+xml" }
        return "application/octet-stream"
    }

    private func respond(_ task: WKURLSchemeTask, status: Int, reason: String, body: Data, mime: String) {
        let url = task.request.url ?? URL(string: "omnilet://appassets/")!
        let headers = ["Content-Type": mime, "Content-Length": "\(body.count)"]
        let response = HTTPURLResponse(url: url, statusCode: status, httpVersion: "HTTP/1.1", headerFields: headers)!
        task.didReceive(response)
        task.didReceive(body)
        task.didFinish()
    }

    func webView(_ webView: WKWebView, start urlSchemeTask: WKURLSchemeTask) {
        let path = urlSchemeTask.request.url?.path ?? "/"
        guard let resolved = PackageSchemeHandler.resolve(packageRoot: packageRoot, requestPath: path) else {
            respond(urlSchemeTask, status: 403, reason: "Forbidden", body: Data("Forbidden".utf8), mime: "text/plain")
            return
        }
        guard let data = try? Data(contentsOf: resolved), FileManager.default.fileExists(atPath: resolved.path) else {
            respond(urlSchemeTask, status: 404, reason: "Not Found", body: Data("Not Found".utf8), mime: "text/plain")
            return
        }
        respond(urlSchemeTask, status: 200, reason: "OK", body: data, mime: PackageSchemeHandler.mimeType(for: resolved.path))
    }

    func webView(_ webView: WKWebView, stop urlSchemeTask: WKURLSchemeTask) {}
}
