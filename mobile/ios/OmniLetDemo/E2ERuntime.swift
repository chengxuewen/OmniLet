#if DEBUG
import UIKit
import WebKit

final class E2ERuntime: NSObject {
    static var isEnabled: Bool {
        ProcessInfo.processInfo.environment["OMNILET_E2E"] == "1"
    }

    static let pageStateJS = "(function(){var b=document.querySelector('#app button');var r=b?b.getBoundingClientRect():null;return JSON.stringify({url:location.href,ready:document.readyState,texts:Array.from(document.querySelectorAll('#app span')).map(function(e){return e.textContent}),hasButton:!!b,state:window.__omniletState||null,bridge:!!(window.OmniLetBridge&&window.OmniLetBridge.storageGet&&window.OmniLetBridge.storageSet),unifiedRuntime:!!(window.OmniletRuntime&&typeof window.OmniletRuntime.applyFrame==='function'),buttonRect:r?{x:r.x,y:r.y,width:r.width,height:r.height}:null});})()"

    private weak var webView: WKWebView?
    private var bridge: OmniLetBridge?
    private let fileURL: URL
    private let queue = DispatchQueue(label: "omnilet.e2e.events")
    private var probeCount = 0
    private var engineName = "unknown"
    private weak var rectLabel: UILabel?

    init?(webView: WKWebView, bridge: OmniLetBridge) {
        guard E2ERuntime.isEnabled,
              let support = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first else {
            return nil
        }
        self.webView = webView
        self.bridge = bridge
        let dir = support.appendingPathComponent("omnilet-e2e", isDirectory: true)
        self.fileURL = dir.appendingPathComponent("events.jsonl")
        super.init()
        do {
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            try Data().write(to: fileURL)
        } catch {
            return nil
        }
    }

    func install(in hostView: UIView) {
        let stack = UIStackView()
        stack.axis = .horizontal
        stack.spacing = 4
        stack.translatesAutoresizingMaskIntoConstraints = false
        let items: [(String, String, Selector)] = [
            ("Probe", "omnilet-e2e-probe", #selector(onProbe)),
            ("StoreWrite", "omnilet-e2e-storage-write", #selector(onStorageWrite)),
            ("StoreRead", "omnilet-e2e-storage-read", #selector(onStorageRead)),
            ("Destroy", "omnilet-e2e-destroy", #selector(onDestroy)),
        ]
        for (title, identifier, action) in items {
            let button = UIButton(type: .system)
            button.setTitle(title, for: .normal)
            button.accessibilityIdentifier = identifier
            button.addTarget(self, action: action, for: .touchUpInside)
            button.titleLabel?.font = UIFont.systemFont(ofSize: 11)
            stack.addArrangedSubview(button)
        }
        let label = UILabel()
        label.accessibilityIdentifier = "omnilet-e2e-button-rect"
        label.text = "{}"
        label.font = UIFont.systemFont(ofSize: 8)
        label.textColor = .darkGray
        rectLabel = label
        stack.addArrangedSubview(label)
        hostView.addSubview(stack)
        NSLayoutConstraint.activate([
            stack.leadingAnchor.constraint(equalTo: hostView.safeAreaLayoutGuide.leadingAnchor, constant: 4),
            stack.topAnchor.constraint(equalTo: hostView.safeAreaLayoutGuide.topAnchor, constant: 4),
        ])
    }

    private func append(_ object: [String: Any]) {
        guard let data = try? JSONSerialization.data(withJSONObject: object),
              let line = String(data: data, encoding: .utf8) else {
            return
        }
        queue.sync {
            if let handle = try? FileHandle(forWritingTo: self.fileURL) {
                handle.seekToEndOfFile()
                handle.write(Data((line + "\n").utf8))
                try? handle.close()
            }
        }
    }

    func recordEvent(kind: UInt32, message: String) {
        if kind == 1, let data = message.data(using: .utf8),
           let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
           let engine = obj["engine"] as? String {
            engineName = engine
        }
        append(["type": "event", "kind": Int(kind), "message": message])
    }

    func recordLifecycle(_ marker: String) {
        append(["type": "lifecycle", "marker": marker])
    }

    private func phaseName() -> String {
        let phase: String
        if probeCount == 0 { phase = "initial" } else if probeCount == 1 { phase = "tapped" } else { phase = "final" }
        probeCount += 1
        return phase
    }

    @objc private func onProbe() {
        guard let webView = webView else { return }
        let phase = phaseName()
        webView.evaluateJavaScript(E2ERuntime.pageStateJS) { [weak self] result, _ in
            guard let self = self, let text = result as? String,
                  let data = text.data(using: .utf8),
                  let state = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
                return
            }
            self.append(["type": "state", "phase": phase, "state": state, "engine": self.engineName])
            if let rect = state["buttonRect"] as? [String: Any],
               let rectData = try? JSONSerialization.data(withJSONObject: rect),
               let rectText = String(data: rectData, encoding: .utf8) {
                self.rectLabel?.text = rectText
            }
        }
    }

    @objc private func onStorageWrite() {
        guard let webView = webView else { return }
        webView.callAsyncJavaScript(
            "await window.OmniLetBridge.storageSet('probe', 'persist'); return 'persist';",
            arguments: [:], in: nil, in: .page
        ) { [weak self] result in
            switch result {
            case .success(let value):
                self?.append(["type": "storage", "op": "set", "key": "probe", "value": value as? String ?? ""])
            case .failure(let error):
                self?.append(["type": "storage", "op": "set", "key": "probe", "value": NSNull(), "error": error.localizedDescription])
            }
        }
    }

    @objc private func onStorageRead() {
        guard let webView = webView else { return }
        webView.callAsyncJavaScript(
            "return await window.OmniLetBridge.storageGet('probe');",
            arguments: [:], in: nil, in: .page
        ) { [weak self] result in
            switch result {
            case .success(let value):
                self?.append(["type": "storage", "op": "get", "key": "probe", "value": value as? String ?? ""])
            case .failure(let error):
                self?.append(["type": "storage", "op": "get", "key": "probe", "value": NSNull(), "error": error.localizedDescription])
            }
        }
    }

    @objc private func onDestroy() {
        _ = bridge?.destroy()
        recordLifecycle("destroyed")
    }
}
#else
final class E2ERuntime {
    static var isEnabled: Bool { false }
}
#endif
