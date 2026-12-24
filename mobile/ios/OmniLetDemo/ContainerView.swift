import UIKit
import WebKit

final class ContainerViewController: UIViewController, WKNavigationDelegate, WKScriptMessageHandlerWithReply {
    private var webView: WKWebView!
    private var bridge: OmniLetBridge?
    private var e2e: E2ERuntime?
    private var schemeHandler: PackageSchemeHandler?
    private var pendingFrames: [String] = []
    private var pageReady = false
    private var packageRoot: URL?
    private var observers: [NSObjectProtocol] = []

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .white
        let configuration = WKWebViewConfiguration()
        configuration.userContentController.addScriptMessageHandler(self, contentWorld: .page, name: "omniletBridge")
        let dirs = prepareDirectories()
        if let dirs = dirs {
            let handler = PackageSchemeHandler(packageRoot: dirs.package)
            schemeHandler = handler
            configuration.setURLSchemeHandler(handler, forURLScheme: PackageSchemeHandler.scheme)
        }
        webView = WKWebView(frame: view.bounds, configuration: configuration)
        webView.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        webView.navigationDelegate = self
        view.addSubview(webView)
        injectScripts(into: configuration.userContentController)
        if let dirs = dirs {
            startContainer(dataDir: dirs.data, packageDir: dirs.package)
        }
        observeLifecycle()
    }

    private func injectScripts(into controller: WKUserContentController) {
        for name in ["omnilet-bridge", "omnilet-runtime"] {
            guard let url = Bundle.main.url(forResource: name, withExtension: "js"),
                  let source = try? String(contentsOf: url, encoding: .utf8) else {
                continue
            }
            controller.addUserScript(WKUserScript(source: source, injectionTime: .atDocumentEnd, forMainFrameOnly: true))
        }
    }

    private func prepareDirectories() -> (data: URL, package: URL)? {
        let fm = FileManager.default
        guard let support = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask).first else {
            return nil
        }
        let appDir = support.appendingPathComponent("omnilet", isDirectory: true)
        let dataDir = appDir.appendingPathComponent("data", isDirectory: true)
        let packageDir = appDir.appendingPathComponent("package", isDirectory: true)
        do {
            try fm.createDirectory(at: dataDir, withIntermediateDirectories: true)
            if let bundled = Bundle.main.resourceURL?.appendingPathComponent("package", isDirectory: true),
               fm.fileExists(atPath: bundled.path) {
                if fm.fileExists(atPath: packageDir.path) {
                    try fm.removeItem(at: packageDir)
                }
                try fm.copyItem(at: bundled, to: packageDir)
            }
        } catch {
            NSLog("OMNILET_START_ERROR %@", error.localizedDescription)
            return nil
        }
        guard fm.fileExists(atPath: packageDir.appendingPathComponent("manifest.json").path) else {
            NSLog("OMNILET_PACKAGE_MISSING %@", packageDir.path)
            return nil
        }
        return (dataDir, packageDir)
    }

    private func startContainer(dataDir: URL, packageDir: URL) {
        let bridge: OmniLetBridge
        do {
            bridge = try OmniLetBridge(dataDir: dataDir.path)
        } catch {
            NSLog("OMNILET_BRIDGE_FAILED %@", error.localizedDescription)
            return
        }
        self.bridge = bridge
        bridge.setEventHandler { [weak self] kind, message in
            self?.handleEvent(kind: kind, message: message)
        }
        #if DEBUG
        if E2ERuntime.isEnabled {
            let runtime = E2ERuntime(webView: webView, bridge: bridge)
            runtime?.install(in: view)
            e2e = runtime
        }
        #endif
        _ = bridge.attachView(Unmanaged.passUnretained(webView).toOpaque())
        packageRoot = packageDir
        let code = bridge.openPackage(packageDir.path)
        NSLog("OMNILET_OPEN code=%d", code)
    }

    private func observeLifecycle() {
        let center = NotificationCenter.default
        observers.append(center.addObserver(forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: .main) { [weak self] _ in
            _ = self?.bridge?.background()
            #if DEBUG
            self?.e2e?.recordLifecycle("background")
            #endif
        })
        observers.append(center.addObserver(forName: UIApplication.willEnterForegroundNotification, object: nil, queue: .main) { [weak self] _ in
            _ = self?.bridge?.foreground()
            #if DEBUG
            self?.e2e?.recordLifecycle("foreground")
            #endif
        })
        observers.append(center.addObserver(forName: UIApplication.willTerminateNotification, object: nil, queue: .main) { [weak self] _ in
            _ = self?.bridge?.destroy()
            #if DEBUG
            self?.e2e?.recordLifecycle("destroyed")
            #endif
        })
    }

    private func handleEvent(kind: UInt32, message: String) {
        #if DEBUG
        e2e?.recordEvent(kind: kind, message: message)
        #endif
        if kind == 1 {
            guard let data = message.data(using: .utf8),
                  let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let entry = obj["entry"] as? String else {
                return
            }
            pageReady = false
            if let url = URL(string: "\(PackageSchemeHandler.scheme)://\(PackageSchemeHandler.host)/\(entry)") {
                webView.load(URLRequest(url: url))
            }
        } else if kind == 6 {
            if pageReady {
                dispatchFrame(message)
            } else {
                pendingFrames.append(message)
            }
        }
    }

    private func dispatchFrame(_ message: String) {
        guard let data = try? JSONSerialization.data(withJSONObject: [message]),
              let array = String(data: data, encoding: .utf8) else {
            return
        }
        let literal = String(array.dropFirst().dropLast())
        webView.evaluateJavaScript("window.__omniletOnFrame && window.__omniletOnFrame(\(literal))", completionHandler: nil)
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        pageReady = true
        let frames = pendingFrames
        pendingFrames.removeAll()
        frames.forEach(dispatchFrame)
    }

    func userContentController(_ userContentController: WKUserContentController,
                               didReceive message: WKScriptMessage,
                               replyHandler: @escaping (Any?, String?) -> Void) {
        guard let body = message.body as? [String: Any], let op = body["op"] as? String else {
            replyHandler(NSNull(), "invalid bridge message")
            return
        }
        let bridge = self.bridge
        switch op {
        case "storageGet":
            let key = body["key"] as? String ?? ""
            let value = bridge?.storageGet(key)
            replyHandler(value ?? NSNull(), nil)
        case "storageSet":
            let key = body["key"] as? String ?? ""
            let value = body["value"] as? String ?? ""
            let code = bridge?.storageSet(key, value: value) ?? -1
            replyHandler(NSNumber(value: code), code == 0 ? nil : "storageSet failed")
        case "postEvent":
            let json = body["json"] as? String ?? ""
            let code = bridge?.postEventJSON(json) ?? -1
            replyHandler(NSNumber(value: code), nil)
        default:
            replyHandler(NSNull(), "unknown bridge op")
        }
    }

    deinit {
        observers.forEach { NotificationCenter.default.removeObserver($0) }
        _ = bridge?.destroy()
    }
}

@main
final class AppDelegate: UIResponder, UIApplicationDelegate {
    var window: UIWindow?

    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        let window = UIWindow(frame: UIScreen.main.bounds)
        window.rootViewController = ContainerViewController()
        window.makeKeyAndVisible()
        self.window = window
        return true
    }
}
