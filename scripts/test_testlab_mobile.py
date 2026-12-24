"""Phase 4 Task 4.5: Android mobile E2E CLI, provider wiring, and assertion tests."""
import contextlib
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac

TESTLAB_DIR = os.path.join(ac.ROOT, "scripts", "testlab")
sys.path.insert(0, TESTLAB_DIR)

import mobile_e2e as ME  # noqa: E402
import providers.android_emulator as AE  # noqa: E402
import providers.apple_local as AL  # noqa: E402

CLI = os.path.join(TESTLAB_DIR, "mobile_e2e.py")
SCENARIO = os.path.join(TESTLAB_DIR, "scenarios", "mobile_android.json")
RECORD = os.path.join(TESTLAB_DIR, "provisioning", "record_android_license.sh")
VERSIONS = os.path.join(TESTLAB_DIR, "provisioning", "android_versions.env")


def _versions():
    out = {}
    for line in Path(VERSIONS).read_text(encoding="utf-8").splitlines():
        if "=" in line and not line.lstrip().startswith("#"):
            key, value = line.split("=", 1)
            out[key.strip()] = value.strip()
    return out


def _good_state():
    return {
        "url": "https://appassets.androidplatform.net/index.html",
        "ready": "complete",
        "texts": ["0", "a", "b"],
        "hasButton": True,
        "state": {"worker": {"sum": 3}},
        "bridge": True,
        "unifiedRuntime": True,
    }


def _expect():
    return {
        "initial_texts": ["0", "a", "b"],
        "tapped_texts": ["1", "a", "b"],
        "storage_key": "probe",
        "storage_value": "persist",
    }


class MobileE2eCliTest(unittest.TestCase):
    def test_missing_or_unknown_platform_return_blocked_exit_3(self):
        for args, platform in (
            ([], None),
            (["--platform", "windows"], "windows"),
        ):
            proc = subprocess.run(
                [sys.executable, CLI, *args],
                cwd=ac.ROOT,
                capture_output=True,
                text=True,
                timeout=30,
            )
            self.assertEqual(proc.returncode, 3, args[0] if args else "none")
            report = json.loads(proc.stdout)
            self.assertEqual(report["status"], "blocked")
            self.assertEqual(report.get("platform"), platform)

    def test_ios_blocked_without_apple_tooling(self):
        blocked = {"status": "blocked", "reason": "APPLE_PROVIDER_UNAVAILABLE"}
        buf = io.StringIO()
        with mock.patch.object(AL, "provider_state", return_value=blocked):
            with contextlib.redirect_stdout(buf):
                rc = ME.main(["--platform", "ios"])
        self.assertEqual(rc, 3)
        report = json.loads(buf.getvalue())
        self.assertEqual(report["status"], "blocked")
        self.assertEqual(report["platform"], "ios")
        self.assertEqual(report["reason"], "APPLE_PROVIDER_UNAVAILABLE")

    def test_ios_delegates_when_provider_available(self):
        available = {
            "status": "available", "reason": None, "blockers": [],
            "device_udid": "UDID-1", "runtime": "iOS-18-3",
        }
        captured = {}

        def fake_run(cmd, **kwargs):
            captured["cmd"] = cmd
            return subprocess.CompletedProcess(cmd, 0)

        with mock.patch.object(AL, "provider_state", return_value=available):
            with mock.patch.object(ME.subprocess, "run", side_effect=fake_run):
                rc = ME.main(["--platform", "ios"])
        self.assertEqual(rc, 0)
        cmd = captured["cmd"]
        self.assertEqual(cmd[cmd.index("--provider") + 1], "apple-local")
        self.assertEqual(cmd[cmd.index("--scenario") + 1], "mobile-ios")

    def test_android_blocked_when_sdk_missing_never_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            env = {
                "PATH": os.environ.get("PATH", ""),
                "HOME": tmp,
                "ANDROID_SDK_ROOT": os.path.join(tmp, "missing-sdk"),
                "OMNILET_ROOT": tmp,
            }
            proc = subprocess.run(
                [sys.executable, CLI, "--platform", "android"],
                cwd=ac.ROOT,
                env=env,
                capture_output=True,
                text=True,
                timeout=60,
            )
            self.assertEqual(proc.returncode, 3, proc.stderr + proc.stdout)
            report = json.loads(proc.stdout)
            self.assertEqual(report["status"], "blocked")
            self.assertEqual(report["provider"], "android-emulator")


class AppleProviderTest(unittest.TestCase):
    def _devices_json(self, devices):
        return json.dumps({"devices": {"com.apple.CoreSimulator.SimRuntime.iOS-18-3": devices}})

    def test_apple_local_provider_state_blocked_on_non_darwin(self):
        state = AL.provider_state(system="Linux")
        self.assertEqual(state["status"], "blocked")
        self.assertEqual(state["reason"], "APPLE_PROVIDER_UNAVAILABLE")

    def test_available_with_darwin_tools(self):
        devices = [{"name": "iPhone 16", "udid": "UDID-16", "isAvailable": True, "state": "Shutdown"}]
        fake = subprocess.CompletedProcess([], 0, stdout=self._devices_json(devices), stderr="")
        with mock.patch.object(AL.subprocess, "run", return_value=fake):
            state = AL.provider_state(
                system="Darwin",
                which=lambda name, path=None: "/usr/bin/" + name,
                preferred_device="iPhone 16",
                preferred_runtime="iOS-18-3",
            )
        self.assertEqual(state["status"], "available")
        self.assertEqual(state["device_udid"], "UDID-16")
        self.assertEqual(state["runtime"], "iOS-18-3")

    def test_apple_local_provider_state_blocks_missing_simulator(self):
        fake = subprocess.CompletedProcess([], 0, stdout=self._devices_json([]), stderr="")
        with mock.patch.object(AL.subprocess, "run", return_value=fake):
            state = AL.provider_state(
                system="Darwin",
                which=lambda name, path=None: "/usr/bin/" + name,
                preferred_device="iPhone 16",
                preferred_runtime="iOS-18-3",
            )
        self.assertEqual(state["status"], "blocked")
        self.assertEqual(state["reason"], "APPLE_SIMULATOR_MISSING")

    def test_device_log_renders_android_marker_text(self):
        lines = [
            json.dumps({"type": "event", "kind": 6, "message": '{"path":"/worker","data":{"sum":3}}'}),
            json.dumps({"type": "lifecycle", "marker": "foreground"}),
            json.dumps({"type": "lifecycle", "marker": "background"}),
            json.dumps({"type": "lifecycle", "marker": "destroyed"}),
        ]
        text = AL.device_log(lines)
        self.assertIn("event kind=6", text)
        self.assertIn("/worker", text)
        self.assertIn("event kind=2 msg=foreground", text)
        self.assertIn("event kind=3 msg=background", text)
        self.assertIn("event kind=4 msg=destroyed", text)

    def test_origin_parameterized_for_ios(self):
        state = {
            "url": "omnilet://appassets/index.html",
            "ready": "complete",
            "texts": ["0", "a", "b"],
            "hasButton": True,
            "state": {},
            "bridge": True,
            "unifiedRuntime": True,
        }
        expect = {"origin": "omnilet://appassets", "initial_texts": ["0", "a", "b"]}
        self.assertTrue(ME.assert_initial_state(state, expect))
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_initial_state(state, {"initial_texts": ["0", "a", "b"]})


class MobileScenarioWiringTest(unittest.TestCase):
    def test_mobile_ios_scenario_registered(self):
        scenario = os.path.join(TESTLAB_DIR, "scenarios", "mobile-ios.json")
        cfg = json.loads(Path(scenario).read_text(encoding="utf-8"))
        self.assertEqual(cfg["provider"], "apple-local")
        self.assertEqual(cfg["kind"], "mobile-e2e")
        self.assertEqual(cfg["engine"], "jsc")
        self.assertEqual(cfg["fixture"]["mobile"], "ios")
        self.assertEqual(cfg["expect"]["origin"], "omnilet://appassets")
        self.assertEqual(cfg["expect"]["initial_texts"], ["0", "a", "b"])
        self.assertEqual(cfg["expect"]["tapped_texts"], ["1", "a", "b"])
        self.assertEqual(cfg["fixture"]["source"], "compiler/tests/fixtures/counter")
        self.assertIn("apple-local", json.loads(
            Path(os.path.join(TESTLAB_DIR, "environments.json")).read_text(encoding="utf-8"))
            and [e["provider"] for e in json.loads(
                Path(os.path.join(TESTLAB_DIR, "environments.json")).read_text(encoding="utf-8"))["environments"]])

    def test_mobile_android_scenario_exists_and_contract_is_complete(self):
        cfg = json.loads(Path(SCENARIO).read_text(encoding="utf-8"))
        self.assertEqual(cfg["provider"], "android-emulator")
        self.assertEqual(cfg["kind"], "mobile-e2e")
        self.assertEqual(cfg["activity"], "dev.omnilet.demo/.MainActivity")
        self.assertEqual(cfg["flavor"], "lite")
        self.assertEqual(cfg["fixture"]["source"], "compiler/tests/fixtures/counter")
        self.assertEqual(cfg["expect"]["initial_texts"], ["0", "a", "b"])
        self.assertEqual(cfg["expect"]["tapped_texts"], ["1", "a", "b"])
        self.assertEqual(cfg["expect"]["storage_key"], "probe")
        self.assertEqual(cfg["expect"]["storage_value"], "persist")

    def test_mobile_android_standard_scenario_uses_v8_flavor(self):
        scenario = os.path.join(TESTLAB_DIR, "scenarios", "mobile_android_standard.json")
        cfg = json.loads(Path(scenario).read_text(encoding="utf-8"))
        self.assertEqual(cfg["provider"], "android-emulator")
        self.assertEqual(cfg["kind"], "mobile-e2e")
        self.assertEqual(cfg["flavor"], "standard")
        self.assertEqual(cfg["fixture"]["source"], "compiler/tests/fixtures/counter")
        self.assertEqual(cfg["expect"]["initial_texts"], ["0", "a", "b"])
        self.assertEqual(cfg["expect"]["tapped_texts"], ["1", "a", "b"])
        self.assertEqual(cfg["expect"]["storage_key"], "probe")
        self.assertEqual(cfg["expect"]["storage_value"], "persist")

    def test_provider_has_mobile_e2e_and_input_action(self):
        caps = AE.capabilities()
        self.assertIn("input", caps["actions"])
        self.assertTrue(hasattr(AE, "_run_mobile_e2e"))

    def test_missing_license_blocks_provider_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            env = {
                "PATH": os.environ.get("PATH", ""),
                "HOME": tmp,
                "ANDROID_SDK_ROOT": os.path.join(tmp, "sdk"),
                "OMNILET_ROOT": tmp,
            }
            report, code = AE.run_scenario(
                "mobile-android", root=tmp, out_dir=os.path.join(tmp, "out"), env=env)
            self.assertEqual(code, 3)
            self.assertEqual(report["status"], "blocked")
            self.assertIn(report["reason"], (
                "ANDROID_SDK_LICENSE_NOT_ACCEPTED", "ANDROID_EMULATOR_UNAVAILABLE"))

    def test_missing_adb_blocks_with_named_blocker(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            sdk = root / ".tools" / "android-sdk"
            licenses = sdk / "licenses"
            licenses.mkdir(parents=True)
            (licenses / "android-sdk-license").write_text("test license\n", encoding="utf-8")
            avd_home = root / "avd"
            (avd_home / f"{_versions()['ANDROID_AVD_NAME']}.avd").mkdir(parents=True)
            env = {
                "PATH": os.environ.get("PATH", ""),
                "HOME": tmp,
                "ANDROID_SDK_ROOT": str(sdk),
                "ANDROID_AVD_HOME": str(avd_home),
                "OMNILET_ROOT": tmp,
                "OMNILET_LICENSE_ACCEPTED_BY": "Test Human",
            }
            rec = subprocess.run(["bash", RECORD], env=env, capture_output=True, text=True, timeout=30)
            self.assertEqual(rec.returncode, 0, rec.stderr + rec.stdout)
            state = AE.provider_state(root=tmp, env=env, which=lambda _name: None, kvm_ok=True)
            self.assertEqual(state["status"], "blocked")
            self.assertIn("adb missing", " ".join(state["blockers"]))

    def test_build_apk_builds_runtime_and_passes_package_dir(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "runtime").mkdir()
            (root / "runtime" / "package.json").write_text("{}", encoding="utf-8")
            fake_pnpm = root / ".pixi" / "envs" / "default" / "bin" / "pnpm"
            fake_pnpm.parent.mkdir(parents=True)
            fake_pnpm.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            script = root / "scripts" / "build_android_jni.sh"
            script.parent.mkdir(parents=True)
            script.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            gradle = root / ".tools" / "gradle-8.9" / "bin" / "gradle"
            gradle.parent.mkdir(parents=True)
            gradle.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            apk = root / "mobile" / "android" / "app" / "build" / "outputs" / "apk" / "lite" / "debug" / "app-lite-debug.apk"
            apk.parent.mkdir(parents=True)
            apk.write_bytes(b"apk")
            pkg = root / "pkg"
            pkg.mkdir()
            (pkg / "manifest.json").write_text("{}", encoding="utf-8")
            calls = []

            def fake_run(cmd, **kwargs):
                calls.append(cmd)
                from types import SimpleNamespace
                return SimpleNamespace(returncode=0, stdout="ok", stderr="")

            with mock.patch.object(AE, "prepare_env", return_value={"PATH": "/bin"}), \
                    mock.patch.object(AE.shutil, "which", return_value=None), \
                    mock.patch.object(AE.subprocess, "run", side_effect=fake_run):
                got, err = AE.build_apk(root=str(root), env={"PATH": "/bin"}, flavor="lite", package_dir=str(pkg))
            self.assertEqual(err, "")
            self.assertEqual(got, str(apk))
            self.assertTrue(any("--dir" in c and "runtime" in c and "build" in c for c in calls))
            self.assertEqual(len(calls), 3)
            self.assertTrue(any(str(pkg) in str(part) for part in calls[-1]))


class MobileAssertionTest(unittest.TestCase):
    def test_assert_initial_state_fails_on_wrong_state(self):
        ME.assert_initial_state(_good_state(), _expect())
        bad = _good_state()
        bad["texts"] = ["9", "a", "b"]
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_initial_state(bad, _expect())
        bad = _good_state()
        bad["hasButton"] = False
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_initial_state(bad, _expect())

    def test_assert_tapped_state_fails_before_tap(self):
        tapped = _good_state()
        tapped["texts"] = ["1", "a", "b"]
        ME.assert_tapped_state(tapped, _expect())
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_tapped_state(_good_state(), _expect())

    def test_assert_storage_value_fails_on_wrong_or_missing_value(self):
        ME.assert_storage_value("persist", "persist")
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_storage_value("wrong", "persist")
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_storage_value(None, "persist")

    def test_assert_lifecycle_fails_missing_markers(self):
        good = "event kind=1 msg=ready\nevent kind=2 msg=foreground\nevent kind=3 msg=background\nevent kind=4 msg=destroyed\n"
        markers = ME.lifecycle_markers(good)
        self.assertTrue(all(markers[k] for k in ("ready", "foreground", "background", "destroyed")))
        ME.assert_lifecycle(good, ("foreground", "background", "destroyed"))
        bad = "event kind=1 msg=ready\nevent kind=2 msg=foreground\n"
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_lifecycle(bad, ("foreground", "background", "destroyed"))

    def test_assert_worker_marker_fails_on_missing_state_or_log(self):
        good_log = 'event kind=6 msg={"seq":2,"patch":{"schemaVersion":1,"ops":[{"set":{"path":"/worker","value":{"sum":3}}}]}}\n'
        ME.assert_worker_marker(_good_state(), good_log)
        bad_state = _good_state()
        bad_state["state"] = {}
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_worker_marker(bad_state, good_log)
        with self.assertRaises(ME.E2EAssertionError):
            ME.assert_worker_marker(_good_state(), "event kind=6 msg={}\n")

    def test_fixture_assets_flow_is_wired(self):
        gradle = Path(ac.ROOT, "mobile", "android", "app", "build.gradle.kts").read_text(encoding="utf-8")
        view = Path(ac.ROOT, "mobile", "android", "app", "src", "main", "java", "dev",
                    "omnilet", "demo", "ContainerView.java").read_text(encoding="utf-8")
        self.assertIn("omniletPackageDir", gradle)
        self.assertIn("omniletFixtureAssets", gradle)
        self.assertIn('assets.list("package")', view)
        self.assertIn("copyAssetTree", view)

    def test_build_signed_package_rejects_missing_fixture(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ME.E2EAssertionError):
                ME.build_signed_package(
                    ac.ROOT,
                    {"PATH": os.environ.get("PATH", "")},
                    {"source": os.path.join(tmp, "missing-fixture")},
                    os.path.join(tmp, "work"),
                )


if __name__ == "__main__":
    unittest.main()
