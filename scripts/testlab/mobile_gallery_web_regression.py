#!/usr/bin/env python3
"""Mobile gallery Web regression: Input/keyboard + rotation on an Android emulator.

Assumes the gallery demo APK (dev.omnilet.demo, package dev.omnilet.gallery) is installed.
Writes a JSON report to --out when given; exits non-zero on assertion failure.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time
import xml.etree.ElementTree as ET

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import mobile_e2e as ME  # noqa: E402

SECTION_TITLES = ["Layout", "Text", "Buttons", "Lists", "State", "Input", "Updates"]


class RegressionError(RuntimeError):
    pass


def find_adb(explicit):
    if explicit:
        return explicit
    if os.environ.get("ADB"):
        return os.environ["ADB"]
    found = shutil.which("adb")
    if found:
        return found
    for candidate in (
        os.path.expanduser("~/Library/Android/sdk/platform-tools/adb"),
        os.path.join(os.getcwd(), ".tools/android-sdk/platform-tools/adb"),
    ):
        if os.path.isfile(candidate):
            return candidate
    raise RegressionError("adb not found")


class Android:
    def __init__(self, adb, serial):
        self.adb = adb
        self.serial = serial
        self.env = os.environ.copy()
        self.env["ANDROID_SERIAL"] = serial

    def shell(self, *args, timeout=15):
        proc = subprocess.run(
            [self.adb, "-s", self.serial, "shell", *args],
            env=self.env, capture_output=True, text=True, timeout=timeout)
        return proc.returncode, (proc.stdout or "") + (proc.stderr or "")

    def run(self, *args, timeout=15):
        rc, out = self.shell(*args, timeout=timeout)
        if rc != 0:
            raise RegressionError("adb shell %s failed: %s" % (" ".join(args), out[-300:]))
        return out

    def dump_nodes(self):
        self.run("uiautomator", "dump", "/sdcard/omnilet_ui.xml", timeout=20)
        xml = self.run("cat", "/sdcard/omnilet_ui.xml")
        root = ET.fromstring(xml)
        nodes = []
        for node in root.iter("node"):
            bounds = node.attrib.get("bounds", "")
            m = re.match(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", bounds)
            if not m:
                continue
            x1, y1, x2, y2 = (int(v) for v in m.groups())
            nodes.append({
                "text": node.attrib.get("text", ""),
                "class": node.attrib.get("class", ""),
                "x1": x1, "y1": y1, "x2": x2, "y2": y2,
            })
        return nodes

    def find_text(self, nodes, text):
        for node in nodes:
            if node["text"] == text:
                return node
        return None

    def find_webview(self, nodes):
        for node in nodes:
            if node["class"] == "android.webkit.WebView":
                return node
        raise RegressionError("WebView node not found in uiautomator dump")

    def root_size(self):
        nodes = self.dump_nodes()
        if not nodes:
            raise RegressionError("empty uiautomator dump")
        root = nodes[0]
        return root["x2"] - root["x1"], root["y2"] - root["y1"]

    def density(self):
        out = self.run("wm", "density")
        m = re.search(r"(?:Override |Physical )density:\s*(\d+)", out)
        if not m:
            raise RegressionError("cannot parse wm density: " + out)
        return int(m.group(1)) / 160.0

    def tap(self, x, y):
        self.run("input", "tap", str(int(x)), str(int(y)))

    def screenshot_digest(self):
        proc = subprocess.run(
            [self.adb, "-s", self.serial, "exec-out", "screencap", "-p"],
            env=self.env, capture_output=True, timeout=30)
        if proc.returncode != 0 or not proc.stdout:
            raise RegressionError("screenshot failed")
        return hashlib.sha256(proc.stdout).hexdigest()

    def wait_orientation(self, landscape, timeout=15.0):
        deadline = time.time() + timeout
        while time.time() < deadline:
            try:
                w, h = self.root_size()
            except (ET.ParseError, RegressionError):
                time.sleep(0.5)
                continue
            if (w > h) == landscape:
                return w, h
            time.sleep(0.5)
        raise RegressionError("orientation did not change to %s" % ("landscape" if landscape else "portrait"))


def wait_js(client, expression, expected, timeout=10.0):
    deadline = time.time() + timeout
    last = None
    while time.time() < deadline:
        last = client.evaluate(expression)
        if last == expected:
            return last
        time.sleep(0.25)
    raise RegressionError("JS wait failed: %s expected %r got %r" % (expression, expected, last))


def keyboard_shown(android, timeout=5.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        _, out = android.shell("dumpsys", "input_method")
        if "mInputShown=true" in out:
            return True
        time.sleep(0.25)
    return False


def input_shown(android):
    _, out = android.shell("dumpsys", "input_method")
    return "mInputShown=true" in out


def keyboard_hidden(android, timeout=5.0):
    deadline = time.time() + timeout
    while time.time() < deadline:
        _, out = android.shell("dumpsys", "input_method")
        if "mInputShown=false" in out:
            return True
        time.sleep(0.25)
    return False


def menu_visible_labels(client):
    raw = client.evaluate(
        "(()=>{var out=[];Array.from(document.querySelectorAll('.omnilet-menu-btn')).forEach(function(b){"
        "var r=b.getBoundingClientRect();if(r.width>0&&r.height>0&&r.right>0&&r.bottom>0&&r.left<window.innerWidth&&r.top<window.innerHeight){"
        "out.push((b.textContent||'').trim());}});return JSON.stringify(out);})()")
    try:
        return json.loads(raw) if raw else []
    except Exception:
        return []


def tap_web_menu(android, client, label):
    raw = client.evaluate(
        "(()=>{var bs=Array.from(document.querySelectorAll('.omnilet-menu-btn'));"
        "var b=bs.find(function(x){return (x.textContent||'').trim()===" + json.dumps(label) + ";});"
        "if(!b)return 'null';var r=b.getBoundingClientRect();var v=window.visualViewport;"
        "return JSON.stringify({x:r.left+r.width/2,y:r.top+r.height/2,"
        "innerWidth:window.innerWidth,innerHeight:window.innerHeight,scale:v?v.scale:1});})()")
    if not raw or raw == "null":
        raise RegressionError("menu button not found in page: " + label)
    rect = json.loads(raw)
    webview = android.find_webview(android.dump_nodes())
    sx = (webview["x2"] - webview["x1"]) / float(rect["innerWidth"])
    sy = (webview["y2"] - webview["y1"]) / float(rect["innerHeight"])
    android.tap(webview["x1"] + rect["x"] * sx, webview["y1"] + rect["y"] * sy)


def native_class(image_node, density):
    w = (image_node["x2"] - image_node["x1"]) / density
    h = (image_node["y2"] - image_node["y1"]) / density
    if w <= 599 or h <= 479:
        return "compact"
    if w <= 899:
        return "medium"
    return "expanded"


def tap_native_section(android, image_node, density, label):
    idx = SECTION_TITLES.index(label)
    klass = native_class(image_node, density)
    if klass == "compact":
        width = image_node["x2"] - image_node["x1"]
        x = image_node["x1"] + (4.0 + (idx + 0.5) * width * 0.12 + idx * 2.0) * density
        y = image_node["y1"] + 52.0 * density
    elif klass == "medium":
        x = image_node["x1"] + 40.0 * density
        y = image_node["y1"] + (8.0 + 56.0 + 4.0 + idx * 40.0 + 18.0) * density
    else:
        x = image_node["x1"] + 90.0 * density
        y = image_node["y1"] + (16.0 + 28.0 + 8.0 + 30.0 + 8.0 + idx * 40.0 + 18.0) * density
    android.tap(x, y)


def native_blur_point(image_node, density):
    klass = native_class(image_node, density)
    w = (image_node["x2"] - image_node["x1"]) / density
    if klass == "compact":
        x = image_node["x1"] + 0.5 * (image_node["x2"] - image_node["x1"])
        y = image_node["y1"] + (76.0 + 8.0 + 10.0) * density
    elif klass == "medium":
        x = image_node["x1"] + (80.0 + (w - 80.0) / 2.0) * density
        y = image_node["y1"] + (8.0 + 10.0) * density
    else:
        x = image_node["x1"] + (180.0 + (w - 180.0) / 2.0) * density
        y = image_node["y1"] + (20.0 + 10.0) * density
    return x, y


def native_field_point(image_node, density):
    klass = native_class(image_node, density)
    w = (image_node["x2"] - image_node["x1"]) / density
    if klass == "compact":
        x = image_node["x1"] + 0.5 * (image_node["x2"] - image_node["x1"])
        y = image_node["y1"] + 142.0 * density
    elif klass == "medium":
        x = image_node["x1"] + (80.0 + (w - 80.0) / 2.0) * density
        y = image_node["y1"] + 66.0 * density
    else:
        x = image_node["x1"] + (180.0 + (w - 180.0) / 2.0) * density
        y = image_node["y1"] + 96.0 * density
    return x, y


def run(android, package, out_dir):
    steps = []

    def record(name, ok, detail=None):
        steps.append({"name": name, "ok": bool(ok), "detail": detail})

    android.run("settings", "put", "system", "accelerometer_rotation", "0")
    android.run("settings", "put", "system", "user_rotation", "0")
    time.sleep(0.8)
    home_w, home_h = android.root_size()
    home_landscape = home_w > home_h
    android.wait_orientation(home_landscape)
    android.run("am", "force-stop", package)
    android.run("am", "start", "-n", package + "/dev.omnilet.demo.MainActivity", timeout=20)
    webview = None
    deadline = time.time() + 20.0
    while time.time() < deadline:
        time.sleep(0.5)
        try:
            nodes = android.dump_nodes()
            webview = android.find_webview(nodes)
            break
        except (ET.ParseError, RegressionError):
            continue
    if webview is None:
        raise RegressionError("WebView node not found after launch")
    record("launch_webview", True, {"bounds": [webview["x1"], webview["y1"], webview["x2"], webview["y2"]]})

    client = ME.connect_webview(android.adb, android.env, package, timeout=30)
    try:
        wait_js(client, "document.readyState", "complete", timeout=20)
        wait_js(client, "!!document.querySelector('.omnilet-heading')", True, timeout=15)
        heading = client.evaluate("(document.querySelector('.omnilet-heading')||{}).textContent || ''")
        record("initial_heading", "Gallery section:" in heading, heading)

        tap_web_menu(android, client, "Input")
        wait_js(client, "(document.querySelector('.omnilet-heading')||{}).textContent || ''",
                "Gallery section: input", timeout=10)
        wait_js(client, "!!document.querySelector('input.omnilet-field')", True, timeout=10)
        record("section_input", True)

        rect_raw = client.evaluate(
            "(()=>{var e=document.querySelector('input.omnilet-field');if(!e)return 'null';"
            "var r=e.getBoundingClientRect();var v=window.visualViewport;"
            "return JSON.stringify({x:r.left+r.width/2,y:r.top+r.height/2,"
            "innerWidth:window.innerWidth,innerHeight:window.innerHeight,"
            "scale:v?v.scale:1});})()")
        if not rect_raw or rect_raw == "null":
            raise RegressionError("input field not found in page")
        rect = json.loads(rect_raw)
        web_bounds = android.dump_nodes()
        webview = android.find_webview(web_bounds)
        scale_x = (webview["x2"] - webview["x1"]) / float(rect["innerWidth"])
        scale_y = (webview["y2"] - webview["y1"]) / float(rect["innerHeight"])
        tap_x = webview["x1"] + rect["x"] * scale_x
        tap_y = webview["y1"] + rect["y"] * scale_y
        android.tap(tap_x, tap_y)
        shown = keyboard_shown(android, timeout=6.0)
        record("keyboard_shown", shown, {"tap": [round(tap_x), round(tap_y)]})
        if not shown:
            raise RegressionError("soft keyboard did not appear after tapping input")

        android.run("input", "text", "abc")
        wait_js(client, "document.querySelector('input.omnilet-field').value", "abc", timeout=10)
        echo = client.evaluate("(()=>{var lines=Array.from(document.querySelectorAll('.omnilet-line'));"
                               "return lines.map(function(n){return n.textContent;}).join(' | ');})()")
        record("input_text", "Echo: input=abc" in echo or "input=abc" in echo, echo)

        second_raw = client.evaluate(
            "(()=>{var e=document.querySelectorAll('input.omnilet-field')[1];if(!e)return 'null';"
            "var r=e.getBoundingClientRect();var v=window.visualViewport;"
            "return JSON.stringify({x:r.left+r.width/2,y:r.top+r.height/2,"
            "innerWidth:window.innerWidth,innerHeight:window.innerHeight,"
            "scale:v?v.scale:1});})()")
        if not second_raw or second_raw == "null":
            raise RegressionError("second input field not found in page")
        second = json.loads(second_raw)
        web_bounds = android.dump_nodes()
        webview = android.find_webview(web_bounds)
        scale_x = (webview["x2"] - webview["x1"]) / float(second["innerWidth"])
        scale_y = (webview["y2"] - webview["y1"]) / float(second["innerHeight"])
        second_tap_x = webview["x1"] + second["x"] * scale_x
        second_tap_y = webview["y1"] + second["y"] * scale_y
        android.tap(second_tap_x, second_tap_y)
        wait_js(client, "document.activeElement === document.querySelectorAll('input.omnilet-field')[1]",
                True, timeout=10)
        record("second_input_focus", True, {"tap": [round(second_tap_x), round(second_tap_y)]})
        second_keyboard = keyboard_shown(android, timeout=5.0)
        record("second_keyboard_shown", second_keyboard)
        if not second_keyboard:
            raise RegressionError("soft keyboard did not stay after tapping second input")
        android.run("input", "text", "xyz")
        wait_js(client, "document.querySelectorAll('input.omnilet-field')[1].value", "xyz", timeout=10)
        first_value = client.evaluate("document.querySelectorAll('input.omnilet-field')[0].value")
        record("second_input_text", first_value == "abc", {"first": first_value, "second": "xyz"})
        if first_value != "abc":
            raise RegressionError("first input value lost after focus switch")

        client.evaluate("document.activeElement && document.activeElement.blur()")
        time.sleep(0.4)
        if input_shown(android):
            android.run("input", "keyevent", "4")
        hidden = keyboard_hidden(android, timeout=4.0)
        record("keyboard_dismissed", hidden)
        if not hidden:
            raise RegressionError("soft keyboard did not dismiss")

        android.run("settings", "put", "system", "user_rotation", "1")
        android.wait_orientation(not home_landscape)
        time.sleep(0.8)
        nodes_land = android.dump_nodes()
        visible_land = menu_visible_labels(client)
        missing = [t for t in SECTION_TITLES if t not in visible_land]
        web_land = android.find_webview(nodes_land)
        web_land_width = web_land["x2"] - web_land["x1"]
        web_land_height = web_land["y2"] - web_land["y1"]
        swapped_landscape = web_land_width > web_land_height
        swapped_ok = (not missing and swapped_landscape == (not home_landscape)
                      and min(web_land_width, web_land_height) >= 150)
        record("rotation_swapped", swapped_ok, {
            "missing_sections": missing,
            "home_landscape": home_landscape,
            "webview": [web_land["x1"], web_land["y1"], web_land["x2"], web_land["y2"]],
        })
        if not swapped_ok:
            raise RegressionError("rotated layout assertion failed")
        value_land = client.evaluate("document.querySelector('input.omnilet-field').value")
        record("rotation_state_preserved", value_land == "abc", value_land)

        android.run("settings", "put", "system", "user_rotation", "0")
        android.wait_orientation(home_landscape)
        time.sleep(0.8)
        nodes_port = android.dump_nodes()
        visible_port = menu_visible_labels(client)
        missing_port = [t for t in SECTION_TITLES if t not in visible_port]
        value_port = client.evaluate("document.querySelector('input.omnilet-field').value")
        record("rotation_home", not missing_port and value_port == "abc",
               {"missing_sections": missing_port, "value": value_port})
        if missing_port or value_port != "abc":
            raise RegressionError("home orientation restoration failed")

        native_btn = android.find_text(nodes_port, "Native")
        if not native_btn:
            raise RegressionError("shell Native button not found")
        android.tap((native_btn["x1"] + native_btn["x2"]) / 2,
                    (native_btn["y1"] + native_btn["y2"]) / 2)
        time.sleep(1.0)
        native_nodes = android.dump_nodes()
        if android.find_text(native_nodes, "Native unavailable"):
            raise RegressionError("Native switch failed with unavailable alert")
        image_visible = any(n["class"] == "android.widget.ImageView" for n in native_nodes)
        web_hidden = not any(n["class"] == "android.webkit.WebView" for n in native_nodes)
        record("native_mode", image_visible and web_hidden,
               {"image": image_visible, "web_hidden": web_hidden})
        if not (image_visible and web_hidden):
            raise RegressionError("Native frame did not replace WebView")
        density = android.density()
        image_node = next(n for n in native_nodes if n["class"] == "android.widget.ImageView")
        field_x, field_y = native_field_point(image_node, density)
        android.tap(field_x, field_y)
        native_kb = keyboard_shown(android, timeout=6.0)
        record("native_keyboard_shown", native_kb, {"tap": [round(field_x), round(field_y)]})
        if not native_kb:
            raise RegressionError("Native input did not show keyboard")
        typed_before = android.screenshot_digest()
        android.run("input", "text", "abc")
        time.sleep(1.0)
        typed_after = android.screenshot_digest()
        record("native_input_text", typed_before != typed_after)
        if typed_before == typed_after:
            raise RegressionError("Native input text did not update frame")
        blur_x, blur_y = native_blur_point(image_node, density)
        android.tap(blur_x, blur_y)
        native_kb_hidden = keyboard_hidden(android, timeout=4.0)
        record("native_keyboard_dismissed", native_kb_hidden)
        if not native_kb_hidden:
            raise RegressionError("Native keyboard did not dismiss on blur")
        native_nodes = android.dump_nodes()
        native_before = android.screenshot_digest()
        tap_native_section(android, image_node, density, "Text")
        time.sleep(0.8)
        native_after = android.screenshot_digest()
        record("native_section_tap", native_before != native_after)

        android.run("settings", "put", "system", "user_rotation", "1")
        android.wait_orientation(not home_landscape)
        time.sleep(0.8)
        land_nodes = android.dump_nodes()
        if android.find_text(land_nodes, "Native unavailable"):
            raise RegressionError("Native rotation failed with unavailable alert")
        land_image = next((n for n in land_nodes if n["class"] == "android.widget.ImageView"), None)
        land_ok = (land_image is not None and
                   (land_image["x2"] - land_image["x1"]) > (land_image["y2"] - land_image["y1"]))
        record("native_rotation_swapped", land_ok,
               {"image": bool(land_image), "landscape": land_ok})
        android.run("settings", "put", "system", "user_rotation", "0")
        android.wait_orientation(home_landscape)
        time.sleep(0.8)

        port_nodes = android.dump_nodes()
        web_btn = android.find_text(port_nodes, "Web")
        if not web_btn:
            raise RegressionError("shell Web button not found")
        android.tap((web_btn["x1"] + web_btn["x2"]) / 2,
                    (web_btn["y1"] + web_btn["y2"]) / 2)
        time.sleep(0.8)
        port_nodes = android.dump_nodes()
        web_back = any(n["class"] == "android.webkit.WebView" for n in port_nodes)
        record("web_return", web_back)
        if not web_back:
            raise RegressionError("WebView did not return after Web toggle")
        tap_web_menu(android, client, "Input")
        time.sleep(0.6)
        value_back = client.evaluate("(document.querySelector('input.omnilet-field')||{}).value")
        record("native_web_state_preserved", value_back == "abc", value_back)
        if value_back != "abc":
            raise RegressionError("Web input state lost after Native round trip")
    finally:
        client.close()

    report = {
        "schema_version": 1,
        "status": "pass" if all(step["ok"] for step in steps) else "fail",
        "platform": "android",
        "package": package,
        "steps": steps,
    }
    if out_dir:
        os.makedirs(out_dir, exist_ok=True)
        with open(os.path.join(out_dir, "report.json"), "w") as handle:
            json.dump(report, handle, indent=2, sort_keys=True)
    return report


def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument("--adb")
    parser.add_argument("--serial", default=os.environ.get("ANDROID_SERIAL", "emulator-5554"))
    parser.add_argument("--package", default="dev.omnilet.demo")
    parser.add_argument("--out")
    args = parser.parse_args(argv)
    try:
        report = run(Android(find_adb(args.adb), args.serial), args.package, args.out)
    except Exception as exc:  # noqa: BLE001 - emit structured failure
        report = {"schema_version": 1, "status": "fail", "platform": "android", "error": str(exc)}
        if args.out:
            os.makedirs(args.out, exist_ok=True)
            with open(os.path.join(args.out, "report.json"), "w") as handle:
                json.dump(report, handle, indent=2, sort_keys=True)
        print(json.dumps(report, indent=2, sort_keys=True))
        return 1
    print(json.dumps(report, indent=2, sort_keys=True))
    return 0 if report["status"] == "pass" else 1


if __name__ == "__main__":
    sys.exit(main())
