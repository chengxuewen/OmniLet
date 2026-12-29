import AppKit
import ApplicationServices
import Carbon
import Foundation
import CoreGraphics

func emit(_ object: [String: Any]) {
    if let data = try? JSONSerialization.data(withJSONObject: object, options: []),
       let text = String(data: data, encoding: .utf8) {
        print(text)
    }
}

func fail(_ code: String, _ status: Int32 = 1) -> Never {
    emit(["error": code])
    exit(status)
}

let axTrusted = AXIsProcessTrusted()

func requireAx() {
    if !axTrusted {
        fail("AX_TRUSTED_MISSING", 3)
    }
}

func sourceId(_ source: TISInputSource) -> String? {
    guard let raw = TISGetInputSourceProperty(source, kTISPropertyInputSourceID) else {
        return nil
    }
    let value = Unmanaged<CFString>.fromOpaque(raw).takeUnretainedValue()
    return value as String
}

func currentSourceId() -> String? {
    guard let source = TISCopyCurrentKeyboardInputSource()?.takeRetainedValue() else {
        return nil
    }
    return sourceId(source)
}

func allSources(includeAll: Bool) -> [TISInputSource] {
    guard let list = TISCreateInputSourceList(nil, includeAll)?.takeRetainedValue() else {
        return []
    }
    return list as! [TISInputSource]
}

func sourceIds(includeAll: Bool) -> [String] {
    var ids: [String] = []
    for source in allSources(includeAll: includeAll) {
        if let id = sourceId(source), !ids.contains(id) {
            ids.append(id)
        }
    }
    return ids
}

func findSource(_ id: String) -> TISInputSource? {
    for source in allSources(includeAll: true) {
        if sourceId(source) == id {
            return source
        }
    }
    return nil
}

func stateFileURL() -> URL {
    let dir = FileManager.default.temporaryDirectory
    return dir.appendingPathComponent("omnilet-macos-input-original-\(getuid()).txt")
}

func saveOriginal(_ id: String) {
    if !FileManager.default.fileExists(atPath: stateFileURL().path) {
        try? id.write(to: stateFileURL(), atomically: true, encoding: .utf8)
    }
}

func readOriginal() -> String? {
    try? String(contentsOf: stateFileURL(), encoding: .utf8)
}

func keyCode(_ name: String) -> CGKeyCode? {
    let map: [String: CGKeyCode] = [
        "a": 0, "s": 1, "d": 2, "f": 3, "h": 4, "g": 5, "z": 6, "x": 7,
        "c": 8, "v": 9, "b": 11, "q": 12, "w": 13, "e": 14, "r": 15,
        "y": 16, "t": 17, "1": 18, "2": 19, "3": 20, "4": 21, "6": 22,
        "5": 23, "9": 25, "7": 26, "8": 28, "0": 29, "o": 31, "u": 32,
        "i": 34, "p": 35, "return": 36, "l": 37, "j": 38, "k": 40,
        "n": 45, "m": 46, "tab": 48, "space": 49, "backspace": 51,
        "escape": 53, "delete": 117, "left": 123, "right": 124,
        "down": 125, "up": 126, "home": 115, "end": 119, "period": 47,
        "comma": 43, "minus": 27,
    ]
    return map[name.lowercased()]
}

func postKey(_ code: CGKeyCode, flags: CGEventFlags) {
    let source = CGEventSource(stateID: .hidSystemState)
    guard let down = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: true),
          let up = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: false) else {
        fail("EVENT_POST_FAILED")
    }
    down.flags = flags
    up.flags = flags
    down.post(tap: .cghidEventTap)
    usleep(20_000)
    up.post(tap: .cghidEventTap)
    usleep(20_000)
}

func frontmostWindowBounds() -> CGRect? {
    let options: CGWindowListOption = [.optionOnScreenOnly, .excludeDesktopElements]
    guard let list = CGWindowListCopyWindowInfo(options, kCGNullWindowID) as? [[String: Any]] else {
        return nil
    }
    let envPid = ProcessInfo.processInfo.environment["OMNILET_MACOS_WINDOW_PID"].flatMap { pid_t($0) }
    let frontPid = envPid ?? NSWorkspace.shared.frontmostApplication?.processIdentifier
    for entry in list {
        if let pid = entry[kCGWindowOwnerPID as String] as? pid_t,
           let frontPid = frontPid, pid != frontPid {
            continue
        }
        if envPid == nil {
            guard let layer = entry[kCGWindowLayer as String] as? Int, layer == 0 else {
                continue
            }
        }
        guard let boundsDict = entry[kCGWindowBounds as String] as? [String: Any],
              let x = boundsDict["X"] as? CGFloat,
              let y = boundsDict["Y"] as? CGFloat,
              let w = boundsDict["Width"] as? CGFloat,
              let h = boundsDict["Height"] as? CGFloat,
              w > 100, h > 100 else {
            continue
        }
        return CGRect(x: x, y: y, width: w, height: h)
    }
    return nil
}

func postMouse(_ point: CGPoint, down: Bool) {
    let type: CGEventType = down ? .leftMouseDown : .leftMouseUp
    guard let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left) else {
        fail("EVENT_POST_FAILED")
    }
    event.post(tap: .cghidEventTap)
}

func postUnicodeText(_ text: String) {
    let utf16 = Array(text.utf16)
    for unit in utf16 {
        var character = unit
        guard let down = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: true),
              let up = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: false) else {
            fail("EVENT_POST_FAILED")
        }
        down.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
        up.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
        down.post(tap: .cghidEventTap)
        up.post(tap: .cghidEventTap)
    }
}

let args = CommandLine.arguments
guard args.count >= 2 else {
    fail("MISSING_COMMAND")
}
let command = args[1]

switch command {
case "status":
    let current = currentSourceId() ?? ""
    let sources = sourceIds(includeAll: false)
    emit([
        "axTrusted": axTrusted,
        "inputSource": current,
        "sources": sources,
    ])

case "click":
    requireAx()
    guard args.count >= 4, let x = Double(args[2]), let y = Double(args[3]) else {
        fail("MISSING_ARGUMENT")
    }
    guard let bounds = frontmostWindowBounds() else {
        fail("WINDOW_NOT_FOUND")
    }
    let env = ProcessInfo.processInfo.environment
    let offsetX = env["OMNILET_MACOS_CONTENT_OFFSET_X"].flatMap(Double.init) ?? 0
    let offsetY = env["OMNILET_MACOS_CONTENT_OFFSET_Y"].flatMap(Double.init) ?? 0
    let point = CGPoint(
        x: bounds.origin.x + CGFloat(offsetX) + CGFloat(x),
        y: bounds.origin.y + CGFloat(offsetY) + CGFloat(y)
    )
    guard let move = CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: point, mouseButton: .left) else {
        fail("EVENT_POST_FAILED")
    }
    move.post(tap: .cghidEventTap)
    usleep(30_000)
    postMouse(point, down: true)
    usleep(30_000)
    postMouse(point, down: false)
    emit(["ok": true])

case "key":
    requireAx()
    guard args.count >= 3, let code = keyCode(args[2]) else {
        fail("MISSING_ARGUMENT")
    }
    postKey(code, flags: [])
    emit(["ok": true])

case "chord":
    requireAx()
    guard args.count >= 4, let code = keyCode(args[3]) else {
        fail("MISSING_ARGUMENT")
    }
    let flags: CGEventFlags
    switch args[2] {
    case "ctrl": flags = .maskControl
    case "cmd": flags = .maskCommand
    case "shift": flags = .maskShift
    default: fail("MISSING_ARGUMENT")
    }
    postKey(code, flags: flags)
    emit(["ok": true])

case "text":
    requireAx()
    guard args.count >= 3 else {
        fail("MISSING_ARGUMENT")
    }
    postUnicodeText(args[2])
    emit(["ok": true])

case "ime-select":
    guard args.count >= 3 else {
        fail("INPUT_SOURCE_MISSING")
    }
    let target = args[2]
    guard let source = findSource(target) else {
        fail("INPUT_SOURCE_MISSING")
    }
    if let previous = currentSourceId() {
        saveOriginal(previous)
    }
    var status = TISSelectInputSource(source)
    if status != noErr {
        // Input methods must be enabled before their modes can be selected.
        if let bundleRaw = TISGetInputSourceProperty(source, kTISPropertyBundleID) {
            let bundleId = Unmanaged<CFString>.fromOpaque(bundleRaw).takeUnretainedValue() as String
            if let parent = findSource(bundleId) {
                _ = TISEnableInputSource(parent)
            }
        }
        _ = TISEnableInputSource(source)
        status = TISSelectInputSource(source)
    }
    if status != noErr {
        fail("INPUT_SOURCE_MISSING")
    }
    emit(["ok": true, "inputSource": target])

case "ime-restore":
    if let original = readOriginal() {
        if let source = findSource(original) {
            let status = TISSelectInputSource(source)
            try? FileManager.default.removeItem(at: stateFileURL())
            if status != noErr {
                fail("INPUT_SOURCE_MISSING")
            }
            emit(["ok": true, "inputSource": original])
        } else {
            try? FileManager.default.removeItem(at: stateFileURL())
            fail("INPUT_SOURCE_MISSING")
        }
    } else {
        emit(["ok": true])
    }

default:
    fail("MISSING_COMMAND")
}
