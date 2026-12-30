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

    static let viewportMetaContent =
        "width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover"

    static func injectViewportMeta(into html: String) -> String {
        var cleaned = html
        if let regex = try? NSRegularExpression(
            pattern: "<meta[^>]*name=[\"']viewport[\"'][^>]*>",
            options: [.caseInsensitive]
        ) {
            let range = NSRange(cleaned.startIndex..<cleaned.endIndex, in: cleaned)
            cleaned = regex.stringByReplacingMatches(in: cleaned, options: [], range: range, withTemplate: "")
        }
        let head = "<meta name=\"viewport\" content=\"\(viewportMetaContent)\">\n"
        if let range = cleaned.range(of: "</head>", options: .caseInsensitive) {
            var out = cleaned
            out.insert(contentsOf: head, at: range.lowerBound)
            return out
        }
        return head + cleaned
    }

    static func mimeType(for path: String) -> String {
        let lower = path.lowercased()
        if lower.hasSuffix(".html") || lower.hasSuffix(".htm") { return "text/html" }
        if lower.hasSuffix(".js") { return "application/javascript" }
        if lower.hasSuffix(".css") { return "text/css" }
        if lower.hasSuffix(".json") { return "application/json" }
        if lower.hasSuffix(".png") { return "image/png" }
        if lower.hasSuffix(".svg") { return "image/svg+xml" }
        if lower.hasSuffix(".otf") { return "font/otf" }
        return "application/octet-stream"
    }

    static let bundledFontRelativePaths: Set<String> = [
        "omnilet-fonts/NotoSansCJKsc-Regular.otf",
        "omnilet-fonts/NotoSansCJKsc-Bold.otf",
    ]

    private func bundledFontData(relativePath: String) -> Data? {
        guard PackageSchemeHandler.bundledFontRelativePaths.contains(relativePath),
              let url = Bundle.main.resourceURL?.appendingPathComponent(relativePath) else {
            return nil
        }
        return try? Data(contentsOf: url)
    }

    private func respond(_ task: WKURLSchemeTask, status: Int, reason: String, body: Data, mime: String) {
        let url = task.request.url ?? URL(string: "omnilet://appassets/")!
        let contentType = mime.hasPrefix("text/") || mime == "application/javascript" || mime == "application/json"
            ? "\(mime); charset=utf-8"
            : mime
        let headers = ["Content-Type": contentType, "Content-Length": "\(body.count)"]
        let response = HTTPURLResponse(url: url, statusCode: status, httpVersion: "HTTP/1.1", headerFields: headers)!
        task.didReceive(response)
        task.didReceive(body)
        task.didFinish()
    }

    func webView(_ webView: WKWebView, start urlSchemeTask: WKURLSchemeTask) {
        let path = urlSchemeTask.request.url?.path ?? "/"
        let decoded = path.removingPercentEncoding ?? path
        let relative = decoded.hasPrefix("/") ? String(decoded.dropFirst()) : decoded
        if PackageSchemeHandler.bundledFontRelativePaths.contains(relative) {
            guard let font = bundledFontData(relativePath: relative) else {
                respond(urlSchemeTask, status: 404, reason: "Not Found", body: Data("Not Found".utf8), mime: "text/plain")
                return
            }
            respond(urlSchemeTask, status: 200, reason: "OK", body: font, mime: "font/otf")
            return
        }
        guard let resolved = PackageSchemeHandler.resolve(packageRoot: packageRoot, requestPath: path) else {
            respond(urlSchemeTask, status: 403, reason: "Forbidden", body: Data("Forbidden".utf8), mime: "text/plain")
            return
        }
        guard let data = try? Data(contentsOf: resolved), FileManager.default.fileExists(atPath: resolved.path) else {
            respond(urlSchemeTask, status: 404, reason: "Not Found", body: Data("Not Found".utf8), mime: "text/plain")
            return
        }
        let mime = PackageSchemeHandler.mimeType(for: resolved.path)
        var body = data
        if mime == "text/html", let html = String(data: data, encoding: .utf8) {
            body = Data(PackageSchemeHandler.injectViewportMeta(into: html).utf8)
        }
        respond(urlSchemeTask, status: 200, reason: "OK", body: body, mime: mime)
    }

    func webView(_ webView: WKWebView, stop urlSchemeTask: WKURLSchemeTask) {}
}
