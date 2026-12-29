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
    private let sectionTitles = ["Layout", "Text", "Buttons", "Lists", "State", "Input", "Updates"]
    private var selectedSection = 0
    private var galleryShellEnabled = false
    private var appBarView: UIView!
    private var navBackgroundView: UIView!
    private var brandLabel: UILabel!
    private var nativeButton: UIButton!
    private var webButton: UIButton!
    private var moreButton: UIButton!
    private var sectionButtons: [UIButton] = []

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
        webView.scrollView.contentInsetAdjustmentBehavior = .never
        webView.scrollView.bounces = false
        view.addSubview(webView)
        buildGalleryShell()
        injectScripts(into: configuration.userContentController)
        injectMobileViewport(into: configuration.userContentController)
        injectMobileStyles(into: configuration.userContentController)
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

    private func injectMobileViewport(into controller: WKUserContentController) {
        let source = """
        (function () {
          function ensureMeta() {
            if (document.querySelector('meta[name="viewport"]')) return;
            var meta = document.createElement('meta');
            meta.setAttribute('name', 'viewport');
            meta.setAttribute('content', 'width=device-width, initial-scale=1, viewport-fit=cover');
            (document.head || document.documentElement).appendChild(meta);
          }
          ensureMeta();
          if (document.readyState === 'loading') {
            document.addEventListener('DOMContentLoaded', ensureMeta);
          }
        })();
        """
        controller.addUserScript(
            WKUserScript(source: source, injectionTime: .atDocumentStart, forMainFrameOnly: true)
        )
    }

    private func injectMobileStyles(into controller: WKUserContentController) {
        let css = #"""
        html, body {
          margin: 0;
          padding: 0;
          width: 100%;
          height: 100%;
          overflow: hidden;
          background: #f5f7fa;
          -webkit-text-size-adjust: 100%;
        }
        body {
          font-family: -apple-system, "Noto Sans CJK SC", "Noto Sans", sans-serif;
        }
        .omnilet-root {
          display: flex;
          flex-direction: column;
          width: 100%;
          height: 100%;
          max-width: 100%;
          padding: 0 env(safe-area-inset-right, 0px) env(safe-area-inset-bottom, 0px) env(safe-area-inset-left, 0px);
          gap: 0;
          box-sizing: border-box;
          background-color: #f5f7fa;
        }
        .omnilet-menu {
          flex: 0 0 auto;
          display: flex;
          flex-direction: row;
          align-items: center;
          width: 100%;
          height: auto;
          min-height: 52px;
          padding: calc(8px + env(safe-area-inset-top, 0px)) 12px 8px 12px;
          gap: 8px;
          box-sizing: border-box;
          flex-wrap: wrap;
          overflow: visible;
          background-color: #1f2937;
        }
        .omnilet-menu::-webkit-scrollbar { display: none; }
        .omnilet-menu-title {
          flex: 0 0 auto;
          width: auto;
          height: auto;
          font-size: 15px;
          white-space: nowrap;
        }
        .omnilet-menu-btn {
          flex: 0 0 auto;
          width: auto;
          min-width: 64px;
          height: 36px;
          padding: 8px 12px;
          align-items: center;
          justify-content: center;
          white-space: nowrap;
          font-size: 14px;
          border-radius: 6px;
          box-sizing: border-box;
        }
        .omnilet-content {
          flex: 1 1 auto;
          display: flex;
          flex-direction: column;
          width: 100%;
          height: auto;
          min-height: 0;
          padding: 12px;
          gap: 10px;
          box-sizing: border-box;
          overflow-y: auto;
          -webkit-overflow-scrolling: touch;
          background-color: #f5f7fa;
        }
        .omnilet-heading {
          flex: 0 0 auto;
          width: 100%;
          height: auto;
          font-size: 20px;
          line-height: 1.25;
        }
        .omnilet-section {
          flex: 1 0 auto;
          width: 100%;
          height: auto;
          min-height: 0;
          padding: 12px;
          gap: 10px;
          box-sizing: border-box;
          border-radius: 10px;
        }
        .omnilet-caption,
        .omnilet-line,
        .omnilet-state-line,
        .omnilet-text-lg,
        .omnilet-text-md,
        .omnilet-text-sm,
        .omnilet-label-light,
        .omnilet-label-dark,
        .omnilet-panel-text,
        .omnilet-list-name,
        .omnilet-update-text {
          flex: 0 0 auto;
          width: 100%;
          height: auto;
        }
        .omnilet-text-lg { font-size: 26px; line-height: 1.2; }
        .omnilet-text-md { font-size: 19px; line-height: 1.3; }
        .omnilet-box-row {
          flex: 0 0 auto;
          width: 100%;
          height: auto;
          min-height: 0;
          flex-direction: row;
          align-items: stretch;
          padding: 10px;
          gap: 10px;
          box-sizing: border-box;
          border-radius: 8px;
        }
        .omnilet-box-a,
        .omnilet-box-b {
          flex: 1 1 0;
          min-width: 0;
          width: auto;
          height: 88px;
          padding: 12px;
          box-sizing: border-box;
          border-radius: 6px;
        }
        .omnilet-box-col {
          flex: 0 0 auto;
          width: 100%;
          height: auto;
          padding: 10px;
          gap: 10px;
          box-sizing: border-box;
          border-radius: 8px;
        }
        .omnilet-box-c,
        .omnilet-box-d {
          width: 100%;
          height: auto;
          box-sizing: border-box;
          padding: 12px;
          border-radius: 6px;
        }
        .omnilet-box-c { min-height: 60px; }
        .omnilet-box-d { min-height: 80px; }
        .omnilet-action-row {
          flex: 0 0 auto;
          width: 100%;
          height: auto;
          flex-direction: row;
          flex-wrap: wrap;
          gap: 10px;
        }
        .omnilet-action-btn,
        .omnilet-action-btn2,
        .omnilet-action-btn3 {
          flex: 1 1 28%;
          width: auto;
          min-width: 96px;
          height: 46px;
          padding: 10px 12px;
          align-items: center;
          justify-content: center;
          border-radius: 6px;
          box-sizing: border-box;
          white-space: nowrap;
        }
        .omnilet-panel,
        .omnilet-list-row,
        .omnilet-update-card,
        .omnilet-field {
          width: 100%;
          height: auto;
          box-sizing: border-box;
          border-radius: 6px;
        }
        .omnilet-panel { min-height: 40px; padding: 10px; }
        .omnilet-list-row {
          min-height: 44px;
          padding: 6px 8px;
          align-items: center;
        }
        .omnilet-list-name {
          flex: 1 1 auto;
          width: auto;
          min-width: 0;
        }
        .omnilet-list-del {
          flex: 0 0 auto;
          width: auto;
          min-width: 72px;
          height: 34px;
          padding: 8px 10px;
          align-items: center;
          justify-content: center;
          border-radius: 5px;
        }
        .omnilet-field {
          min-height: 44px;
          padding: 10px 12px;
          font-size: 16px;
        }
        .omnilet-update-card {
          min-height: 60px;
          padding: 12px;
        }
        .omnilet-update-text { font-size: 22px; }
        @media (orientation: landscape) and (max-height: 500px) {
          .omnilet-menu {
            min-height: 42px;
            padding: calc(4px + env(safe-area-inset-top, 0px)) 10px 4px 10px;
            gap: 6px;
          }
          .omnilet-menu-btn {
            height: 32px;
            padding: 6px 10px;
            font-size: 13px;
          }
          .omnilet-content { padding: 8px; gap: 8px; }
          .omnilet-heading { font-size: 17px; }
          .omnilet-section { padding: 10px; gap: 8px; }
          .omnilet-box-row { padding: 8px; gap: 8px; }
          .omnilet-box-a, .omnilet-box-b { height: 64px; padding: 8px; }
          .omnilet-box-col { padding: 8px; gap: 8px; }
          .omnilet-box-c, .omnilet-box-d { min-height: 44px; padding: 8px; }
          .omnilet-action-row { gap: 8px; }
          .omnilet-action-btn, .omnilet-action-btn2, .omnilet-action-btn3 {
            height: 40px;
            padding: 8px 10px;
          }
        }

        @media (max-width: 520px) {
          .omnilet-menu {
            display: grid;
            grid-template-columns: repeat(4, minmax(0, 1fr));
            gap: 6px;
            padding: calc(6px + env(safe-area-inset-top, 0px)) 10px 8px 10px;
          }
          .omnilet-menu-title {
            grid-column: 1 / -1;
            width: auto;
            height: auto;
            font-size: 14px;
            line-height: 1.2;
          }
          .omnilet-menu-btn {
            width: 100%;
            min-width: 0;
            height: 34px;
            padding: 6px 4px;
            font-size: 13px;
            flex: none;
          }
          .omnilet-menu-btn:last-child {
            grid-column: span 2;
          }
        }

        /* Mobile shell owns app bar and section navigation. */
        .omnilet-menu { display: none !important; }
        """#
        let encoded = (try? JSONEncoder().encode([css]))
            .flatMap { String(data: $0, encoding: .utf8) }
            .map { String($0.dropFirst().dropLast()) } ?? "\"\""
        let source = """
        (function () {
          if (document.getElementById('omnilet-mobile-style')) return;
          var style = document.createElement('style');
          style.id = 'omnilet-mobile-style';
          style.textContent = \(encoded);
          (document.head || document.documentElement).appendChild(style);
        })();
        """
        controller.addUserScript(
            WKUserScript(source: source, injectionTime: .atDocumentEnd, forMainFrameOnly: true)
        )
    }

    override var preferredStatusBarStyle: UIStatusBarStyle { .lightContent }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        if !galleryShellEnabled {
            webView.frame = view.bounds
            return
        }
        layoutGalleryShell()
    }

    private func uiColor(_ hex: UInt32) -> UIColor {
        UIColor(
            red: CGFloat((hex >> 16) & 0xFF) / 255.0,
            green: CGFloat((hex >> 8) & 0xFF) / 255.0,
            blue: CGFloat(hex & 0xFF) / 255.0,
            alpha: 1.0
        )
    }

    private func stylePill(_ button: UIButton, background: UInt32, text: UIColor, active: Bool, fontSize: CGFloat) {
        button.backgroundColor = uiColor(background)
        button.setTitleColor(text, for: .normal)
        button.titleLabel?.font = .systemFont(ofSize: fontSize, weight: active ? .semibold : .medium)
        button.layer.cornerRadius = 8
        button.clipsToBounds = true
    }

    private func buildGalleryShell() {
        appBarView = UIView()
        appBarView.backgroundColor = uiColor(0x111827)
        appBarView.isHidden = true
        view.addSubview(appBarView)

        navBackgroundView = UIView()
        navBackgroundView.backgroundColor = uiColor(0xE5E7EB)
        navBackgroundView.isHidden = true
        view.addSubview(navBackgroundView)

        brandLabel = UILabel()
        brandLabel.text = "HMI Gallery"
        brandLabel.textColor = .white
        brandLabel.font = .systemFont(ofSize: 15, weight: .semibold)
        brandLabel.isHidden = true
        view.addSubview(brandLabel)

        nativeButton = UIButton(type: .custom)
        nativeButton.setTitle("Native", for: .normal)
        nativeButton.setTitleColor(UIColor.white.withAlphaComponent(0.45), for: .normal)
        nativeButton.titleLabel?.font = .systemFont(ofSize: 13, weight: .medium)
        nativeButton.backgroundColor = uiColor(0x374151)
        nativeButton.layer.cornerRadius = 8
        nativeButton.clipsToBounds = true
        nativeButton.addTarget(self, action: #selector(showGalleryInfo), for: .touchUpInside)
        nativeButton.isHidden = true
        view.addSubview(nativeButton)

        webButton = UIButton(type: .custom)
        webButton.setTitle("Web", for: .normal)
        webButton.setTitleColor(.white, for: .normal)
        webButton.titleLabel?.font = .systemFont(ofSize: 13, weight: .semibold)
        webButton.backgroundColor = uiColor(0x2563EB)
        webButton.layer.cornerRadius = 8
        webButton.clipsToBounds = true
        webButton.isHidden = true
        view.addSubview(webButton)

        moreButton = UIButton(type: .custom)
        moreButton.setTitle("⋯", for: .normal)
        moreButton.setTitleColor(.white, for: .normal)
        moreButton.titleLabel?.font = .systemFont(ofSize: 18, weight: .bold)
        moreButton.backgroundColor = uiColor(0x374151)
        moreButton.layer.cornerRadius = 15
        moreButton.clipsToBounds = true
        moreButton.addTarget(self, action: #selector(showGalleryInfo), for: .touchUpInside)
        moreButton.isHidden = true
        view.addSubview(moreButton)

        for (index, title) in sectionTitles.enumerated() {
            let button = UIButton(type: .custom)
            button.setTitle(title, for: .normal)
            button.tag = index
            button.addTarget(self, action: #selector(sectionTapped(_:)), for: .touchUpInside)
            button.isHidden = true
            view.addSubview(button)
            sectionButtons.append(button)
        }
    }

    private func enableGalleryShell() {
        galleryShellEnabled = true
        appBarView.isHidden = false
        navBackgroundView.isHidden = false
        brandLabel.isHidden = false
        nativeButton.isHidden = false
        webButton.isHidden = false
        moreButton.isHidden = false
        sectionButtons.forEach { $0.isHidden = false }
        updateSectionStyles(isTablet: false, short: false)
        view.setNeedsLayout()
    }

    private func layoutMetrics() -> (width: CGFloat, contentTop: CGFloat, height: CGFloat, isTablet: Bool, short: Bool) {
        let bounds = view.bounds
        let topSafe = view.safeAreaInsets.top
        let leftSafe = view.safeAreaInsets.left
        let rightSafe = view.safeAreaInsets.right
        let width = max(0, bounds.width - leftSafe - rightSafe)
        let contentHeight = max(0, bounds.height - topSafe)
        let isTablet = width >= 600 && contentHeight >= 500
        let short = contentHeight < 500
        let appBarHeight: CGFloat = isTablet ? 52 : (short ? 40 : 48)
        return (width, topSafe + appBarHeight, bounds.height - (topSafe + appBarHeight), isTablet, short)
    }

    private func updateSectionStyles(isTablet: Bool, short: Bool) {
        guard galleryShellEnabled else { return }
        for (index, button) in sectionButtons.enumerated() {
            let active = index == selectedSection
            if isTablet {
                stylePill(button, background: active ? 0x2563EB : 0x374151, text: .white, active: active, fontSize: 14)
            } else {
                stylePill(
                    button,
                    background: active ? 0x2563EB : 0xE5E7EB,
                    text: active ? .white : uiColor(0x111827),
                    active: active,
                    fontSize: short ? 12 : 13
                )
            }
        }
    }

    private func layoutGalleryShell() {
        let bounds = view.bounds
        let topSafe = view.safeAreaInsets.top
        let leftSafe = view.safeAreaInsets.left
        let rightSafe = view.safeAreaInsets.right
        let metrics = layoutMetrics()
        let width = metrics.width
        let contentTop = metrics.contentTop
        let contentHeight = metrics.height
        let isTablet = metrics.isTablet
        let short = metrics.short
        let appBarHeight: CGFloat = isTablet ? 52 : (short ? 40 : 48)
        updateSectionStyles(isTablet: isTablet, short: short)

        appBarView.frame = CGRect(x: 0, y: 0, width: bounds.width, height: topSafe + appBarHeight)
        let buttonHeight: CGFloat = min(32, appBarHeight - 8)
        let centerY = topSafe + (appBarHeight - buttonHeight) / 2
        let moreSize: CGFloat = 30
        let moreX = leftSafe + width - 12 - moreSize
        let webWidth: CGFloat = 54
        let nativeWidth: CGFloat = 62
        let webX = moreX - 8 - webWidth
        let nativeX = webX - 6 - nativeWidth
        brandLabel.frame = CGRect(x: leftSafe + 12, y: topSafe + (appBarHeight - 20) / 2, width: max(60, nativeX - leftSafe - 20), height: 20)
        nativeButton.frame = CGRect(x: nativeX, y: centerY, width: nativeWidth, height: buttonHeight)
        webButton.frame = CGRect(x: webX, y: centerY, width: webWidth, height: buttonHeight)
        moreButton.frame = CGRect(x: moreX, y: topSafe + (appBarHeight - moreSize) / 2, width: moreSize, height: moreSize)
        moreButton.layer.cornerRadius = moreSize / 2

        if isTablet {
            let sidebarWidth: CGFloat = 164
            navBackgroundView.backgroundColor = uiColor(0x1F2937)
            navBackgroundView.frame = CGRect(x: leftSafe, y: contentTop, width: sidebarWidth, height: contentHeight)
            webView.frame = CGRect(x: leftSafe + sidebarWidth, y: contentTop, width: width - sidebarWidth, height: contentHeight)
            for (index, button) in sectionButtons.enumerated() {
                button.frame = CGRect(x: leftSafe + 12, y: contentTop + 12 + CGFloat(index) * 48, width: sidebarWidth - 24, height: 40)
            }
        } else if short {
            let navHeight: CGFloat = 42
            navBackgroundView.backgroundColor = uiColor(0xF5F7FA)
            navBackgroundView.frame = CGRect(x: leftSafe, y: contentTop, width: width, height: navHeight)
            webView.frame = CGRect(x: leftSafe, y: contentTop + navHeight, width: width, height: contentHeight - navHeight)
            let pad: CGFloat = 8
            let gap: CGFloat = 4
            let buttonWidth = (width - 2 * pad - 6 * gap) / 7
            for (index, button) in sectionButtons.enumerated() {
                button.frame = CGRect(x: leftSafe + pad + CGFloat(index) * (buttonWidth + gap), y: contentTop + 5, width: buttonWidth, height: 32)
            }
        } else {
            let navHeight: CGFloat = 86
            navBackgroundView.backgroundColor = uiColor(0xF5F7FA)
            navBackgroundView.frame = CGRect(x: leftSafe, y: contentTop, width: width, height: navHeight)
            webView.frame = CGRect(x: leftSafe, y: contentTop + navHeight, width: width, height: contentHeight - navHeight)
            let pad: CGFloat = 8
            let gap: CGFloat = 6
            let row0Width = (width - 2 * pad - 3 * gap) / 4
            let row1Width = (width - 2 * pad - 2 * gap) / 3
            for (index, button) in sectionButtons.enumerated() {
                if index < 4 {
                    button.frame = CGRect(x: leftSafe + pad + CGFloat(index) * (row0Width + gap), y: contentTop + 8, width: row0Width, height: 32)
                } else {
                    let col = index - 4
                    button.frame = CGRect(x: leftSafe + pad + CGFloat(col) * (row1Width + gap), y: contentTop + 8 + 32 + 6, width: row1Width, height: 32)
                }
            }
        }
    }

    @objc private func sectionTapped(_ sender: UIButton) {
        selectSection(sender.tag)
    }

    private func selectSection(_ index: Int) {
        guard index >= 0 && index < sectionTitles.count else { return }
        selectedSection = index
        let metrics = layoutMetrics()
        updateSectionStyles(isTablet: metrics.isTablet, short: metrics.short)
        guard galleryShellEnabled && pageReady else { return }
        let label = sectionTitles[index]
        guard let data = try? JSONSerialization.data(withJSONObject: [label]),
              let encoded = String(data: data, encoding: .utf8) else { return }
        let literal = String(encoded.dropFirst().dropLast())
        let js = "(function(){var label=\(literal);var buttons=Array.prototype.slice.call(document.querySelectorAll('button'));var target=buttons.find(function(b){return (b.textContent||'').trim()===label;});if(target){target.click();return 'ok';}return 'missing';})()"
        webView.evaluateJavaScript(js, completionHandler: nil)
    }

    @objc private func showGalleryInfo() {
        let alert = UIAlertController(
            title: "Gallery controls",
            message: "Backend: CPU/Skia (mobile host)\nEngine: WKWebView\nNative: desktop only (mobile HMI host pending)",
            preferredStyle: .actionSheet
        )
        alert.addAction(UIAlertAction(title: "OK", style: .default))
        if let popover = alert.popoverPresentationController {
            popover.sourceView = moreButton
            popover.sourceRect = moreButton.bounds
        }
        present(alert, animated: true)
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
        if let data = try? Data(contentsOf: packageDir.appendingPathComponent("manifest.json")),
           let manifest = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
           (manifest["appId"] as? String) == "dev.omnilet.gallery" {
            enableGalleryShell()
        }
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
        if galleryShellEnabled {
            selectSection(selectedSection)
        }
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
