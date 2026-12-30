"""Phase 4 Task 4.1: TL-1 Android emulator provider and license gate tests."""
import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import agent_common as ac

TESTLAB_DIR = os.path.join(ac.ROOT, "scripts", "testlab")
sys.path.insert(0, TESTLAB_DIR)

SPEC = importlib.util.spec_from_file_location(
    "testlab_mod_android", os.path.join(TESTLAB_DIR, "testlab.py"))
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)

import providers.android_emulator as AE  # noqa: E402

PROVISION = os.path.join(ac.ROOT, "scripts", "testlab", "provisioning", "provision_android.sh")
RECORD = os.path.join(ac.ROOT, "scripts", "testlab", "provisioning", "record_android_license.sh")
VERSIONS = os.path.join(ac.ROOT, "scripts", "testlab", "provisioning", "android_versions.env")
SCENARIO = os.path.join(ac.ROOT, "scripts", "testlab", "scenarios", "android_smoke.json")


def _versions():
    out = {}
    for line in Path(VERSIONS).read_text(encoding="utf-8").splitlines():
        if "=" in line and not line.lstrip().startswith("#"):
            key, value = line.split("=", 1)
            out[key.strip()] = value.strip()
    return out


def _create_sdk_licenses(root):
    sdk = Path(root) / ".tools" / "android-sdk"
    licenses = sdk / "licenses"
    licenses.mkdir(parents=True, exist_ok=True)
    (licenses / "android-sdk-license").write_text("test android sdk license text\n", encoding="utf-8")
    (licenses / "android-sdk-preview-license").write_text("test preview license text\n", encoding="utf-8")
    return sdk


def _run_script(script, args, env):
    return subprocess.run(["bash", script, *args], env=env, capture_output=True, text=True, timeout=30)


class AndroidProviderTest(unittest.TestCase):
    def test_capabilities_declared_with_build_deploy(self):
        caps = AE.capabilities()
        self.assertEqual(caps["platform"], "android")
        for action in ("build", "deploy", "run", "screenshot", "device-log", "reset"):
            self.assertIn(action, caps["actions"])

    def test_task_4_2_android_sources_and_install_smoke_scenario_exist(self):
        root = Path(ac.ROOT)
        for rel in (
            "crates/omnilet-abi/src/lib.rs",
            "crates/omnilet-abi/include/omnilet.h",
            "crates/omnilet-android-jni/src/lib.rs",
            "scripts/build_android_jni.sh",
            "mobile/android/settings.gradle.kts",
            "mobile/android/app/build.gradle.kts",
            "mobile/android/app/src/main/AndroidManifest.xml",
            "mobile/android/app/src/main/java/dev/omnilet/demo/MainActivity.java",
            "mobile/android/app/src/main/java/dev/omnilet/demo/ContainerView.java",
            "mobile/android/app/src/main/java/dev/omnilet/demo/OmniLetJni.java",
            "mobile/android/app/src/main/assets/omnilet-bridge.js",
        ):
            self.assertTrue((root / rel).is_file(), rel)
        scenario = json.loads(Path(os.path.join(
            TESTLAB_DIR, "scenarios", "android_install_smoke.json")).read_text(encoding="utf-8"))
        self.assertEqual(scenario["kind"], "install-smoke")
        self.assertEqual(scenario["activity"], "dev.omnilet.demo/.MainActivity")

    def test_scenario_file_matches_pinned_avd(self):
        self.assertTrue(os.path.isfile(SCENARIO))
        cfg = json.loads(Path(SCENARIO).read_text(encoding="utf-8"))
        self.assertEqual(cfg["provider"], "android-emulator")
        self.assertEqual(cfg["kind"], "emulator-boot")
        self.assertEqual(cfg["avd"], _versions()["ANDROID_AVD_NAME"])

    def test_doctor_blocks_without_kvm_tools_avd_license(self):
        with tempfile.TemporaryDirectory() as tmp:
            env = {"PATH": os.environ.get("PATH", ""), "HOME": tmp,
                   "ANDROID_AVD_HOME": os.path.join(tmp, "avd")}
            report = MOD.collect_report(
                which=lambda _name: None, kvm_ok=False, system="Linux", root=tmp, env=env)
            entry = report["providers"]["android-emulator"]
            self.assertEqual(entry["status"], "blocked")
            text = " ".join(entry["blockers"]).lower()
            for needle in ("kvm", "adb", "emulator", "avd", "license"):
                self.assertIn(needle, text)
            self.assertNotEqual(report["status"], "ready")

    def test_doctor_ready_requires_matching_license_and_avd(self):
        with tempfile.TemporaryDirectory() as tmp:
            sdk = _create_sdk_licenses(tmp)
            avd_home = Path(tmp) / "avd"
            (avd_home / f"{_versions()['ANDROID_AVD_NAME']}.avd").mkdir(parents=True)
            env = {
                "PATH": os.environ.get("PATH", ""),
                "HOME": tmp,
                "ANDROID_SDK_ROOT": str(sdk),
                "ANDROID_AVD_HOME": str(avd_home),
                "OMNILET_ROOT": tmp,
                "OMNILET_LICENSE_ACCEPTED_BY": "Test Human",
            }
            rec = _run_script(RECORD, [], env)
            self.assertEqual(rec.returncode, 0, rec.stderr + rec.stdout)
            report = MOD.collect_report(
                which=lambda name: f"/fake/{name}", kvm_ok=True, system="Linux", root=tmp, env=env)
            entry = report["providers"]["android-emulator"]
            self.assertEqual(entry["status"], "available", entry)
            self.assertEqual(report["status"], "ready", report["blockers"])

    def test_doctor_finds_adb_and_emulator_from_sdk_root(self):
        with tempfile.TemporaryDirectory() as tmp:
            sdk = _create_sdk_licenses(tmp)
            avd_home = Path(tmp) / "avd"
            (avd_home / f"{_versions()['ANDROID_AVD_NAME']}.avd").mkdir(parents=True)
            for rel in ("platform-tools/adb", "emulator/emulator"):
                path = sdk / rel
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
                path.chmod(0o755)
            env = {
                "PATH": os.environ.get("PATH", ""),
                "HOME": tmp,
                "ANDROID_SDK_ROOT": str(sdk),
                "ANDROID_AVD_HOME": str(avd_home),
                "OMNILET_ROOT": tmp,
                "OMNILET_LICENSE_ACCEPTED_BY": "Test Human",
            }
            rec = _run_script(RECORD, [], env)
            self.assertEqual(rec.returncode, 0, rec.stderr + rec.stdout)
            report = MOD.collect_report(
                which=lambda _name: None, kvm_ok=True, system="Linux", root=tmp, env=env)
            entry = report["providers"]["android-emulator"]
            self.assertEqual(entry["status"], "available", entry)

    def test_missing_or_mismatched_license_gives_named_reason(self):
        with tempfile.TemporaryDirectory() as tmp:
            sdk = _create_sdk_licenses(tmp)
            avd_home = Path(tmp) / "avd"
            (avd_home / f"{_versions()['ANDROID_AVD_NAME']}.avd").mkdir(parents=True)
            env = {
                "PATH": os.environ.get("PATH", ""),
                "HOME": tmp,
                "ANDROID_SDK_ROOT": str(sdk),
                "ANDROID_AVD_HOME": str(avd_home),
                "OMNILET_ROOT": tmp,
            }
            report, code = AE.run_scenario(
                "android-smoke", root=tmp, out_dir=os.path.join(tmp, "out"), env=env)
            self.assertEqual(code, 3)
            self.assertEqual(report["status"], "blocked")
            self.assertEqual(report["reason"], "ANDROID_SDK_LICENSE_NOT_ACCEPTED")

            # Mismatch after a valid record is written.
            env["OMNILET_LICENSE_ACCEPTED_BY"] = "Test Human"
            rec = _run_script(RECORD, [], env)
            self.assertEqual(rec.returncode, 0, rec.stderr + rec.stdout)
            (sdk / "licenses" / "android-sdk-license").write_text("changed\n", encoding="utf-8")
            report2, code2 = AE.run_scenario(
                "android-smoke", root=tmp, out_dir=os.path.join(tmp, "out2"), env=env)
            self.assertEqual(code2, 3)
            self.assertEqual(report2["reason"], "ANDROID_SDK_LICENSE_NOT_ACCEPTED")

    def test_cli_blocked_report_exit_3_before_provisioning(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = os.path.join(tmp, "out")
            env = {"PATH": os.environ.get("PATH", ""), "HOME": tmp, "OMNILET_ROOT": tmp,
                   "ANDROID_SDK_ROOT": os.path.join(tmp, "missing-sdk")}
            proc = subprocess.run(
                [sys.executable, os.path.join(TESTLAB_DIR, "testlab.py"), "run",
                 "--provider", "android-emulator", "--scenario", "android-smoke",
                 "--out-dir", out],
                cwd=ac.ROOT, env=env, capture_output=True, text=True, timeout=30)
            self.assertEqual(proc.returncode, 3, proc.stderr + proc.stdout)
            report = json.loads(proc.stdout)
            self.assertEqual(report["status"], "blocked")
            self.assertEqual(report["provider"], "android-emulator")
            self.assertTrue(os.path.isfile(os.path.join(out, "report.json")))


class LicenseProvisioningTest(unittest.TestCase):
    def test_record_requires_human_name_and_never_auto_accepts(self):
        text = Path(PROVISION).read_text(encoding="utf-8")
        self.assertNotIn("--licenses", text)
        self.assertNotIn("yes |", text)
        with tempfile.TemporaryDirectory() as tmp:
            sdk = _create_sdk_licenses(tmp)
            env = {
                "PATH": os.environ.get("PATH", ""),
                "HOME": tmp,
                "ANDROID_SDK_ROOT": str(sdk),
                "OMNILET_ROOT": tmp,
                "OMNILET_LICENSE_ACCEPTED_BY": "",
            }
            rec = _run_script(RECORD, [], env)
            self.assertNotEqual(rec.returncode, 0)
            record_path = Path(tmp) / "docs" / "plans" / "mvp-roadmap" / "evidence" / "phase4" / "android-sdk-license.txt"
            self.assertFalse(record_path.exists())

    def test_provision_check_only_refuses_missing_and_bad_record(self):
        with tempfile.TemporaryDirectory() as tmp:
            sdk = _create_sdk_licenses(tmp)
            base_env = {
                "PATH": os.environ.get("PATH", ""),
                "HOME": tmp,
                "ANDROID_SDK_ROOT": str(sdk),
                "OMNILET_ROOT": tmp,
            }
            missing = _run_script(PROVISION, ["--check-only"], base_env)
            self.assertNotEqual(missing.returncode, 0)
            self.assertIn("ANDROID_SDK_LICENSE_NOT_ACCEPTED", missing.stderr + missing.stdout)

            env = dict(base_env, OMNILET_LICENSE_ACCEPTED_BY="Test Human")
            rec = _run_script(RECORD, [], env)
            self.assertEqual(rec.returncode, 0, rec.stderr + rec.stdout)
            ok = _run_script(PROVISION, ["--check-only"], env)
            self.assertEqual(ok.returncode, 0, ok.stderr + ok.stdout)

            (sdk / "licenses" / "android-sdk-license").write_text("changed\n", encoding="utf-8")
            bad = _run_script(PROVISION, ["--check-only"], env)
            self.assertNotEqual(bad.returncode, 0)
            self.assertIn("ANDROID_SDK_LICENSE_NOT_ACCEPTED", bad.stderr + bad.stdout)


class AndroidChecksumTest(unittest.TestCase):
    def _run(self, xml_text, payload):
        with tempfile.TemporaryDirectory() as tmp:
            xml = Path(tmp) / "repository2-3.xml"
            artifact = Path(tmp) / "tools.zip"
            xml.write_text(xml_text, encoding="utf-8")
            artifact.write_bytes(payload)
            helper = os.path.join(
                ac.ROOT, "scripts", "testlab", "provisioning", "android_checksum.py")
            return subprocess.run(
                [sys.executable, helper, "verify", str(xml),
                 "commandlinetools-linux-11076708_latest.zip", str(artifact)],
                capture_output=True, text=True, timeout=30)

    def test_uses_manifest_declared_sha1_and_bites_on_mismatch(self):
        import hashlib
        payload = b"fake commandline tools payload\n"
        digest = hashlib.sha1(payload).hexdigest()
        xml_text = (
            "<sdk-repository><remotePackage path=\"cmdline-tools;12.0\">"
            "<archives><archive><complete><url>commandlinetools-linux-11076708_latest.zip</url>"
            f"<checksum type=\"sha1\">{digest}</checksum></complete></archive></archives>"
            "</remotePackage></sdk-repository>"
        )
        ok = self._run(xml_text, payload)
        self.assertEqual(ok.returncode, 0, ok.stderr + ok.stdout)
        self.assertIn("sha1", ok.stdout)
        bad = self._run(xml_text, payload + b"tampered")
        self.assertNotEqual(bad.returncode, 0)
        self.assertIn("checksum mismatch", bad.stderr.lower())

    def test_provision_uses_checksum_helper(self):
        self.assertIn("android_checksum.py", Path(PROVISION).read_text(encoding="utf-8"))


class AndroidEngineFlavorTest(unittest.TestCase):
    def test_task_4_3_fixtures_and_mobile_lite_scenario_exist(self):
        root = Path(ac.ROOT)
        fixture = root / "scripts" / "testlab" / "fixtures" / "engine_matrix" / "business_api.js"
        expected = root / "scripts" / "testlab" / "fixtures" / "engine_matrix" / "expected.json"
        self.assertTrue(fixture.is_file())
        self.assertTrue(expected.is_file())
        self.assertEqual(expected.read_text(encoding="utf-8"), '{"counter":2,"echo":"ok","storage":"v"}')
        self.assertIn("storageGet", fixture.read_text(encoding="utf-8"))
        scenario = json.loads((root / "scripts" / "testlab" / "scenarios" / "mobile_lite.json").read_text(encoding="utf-8"))
        self.assertEqual(scenario["provider"], "android-emulator")
        self.assertEqual(scenario["kind"], "install-smoke")
        self.assertEqual(scenario["flavor"], "lite")
        self.assertIn("lite-engine=ok", scenario["expected_markers"])

    def test_flavor_maps_to_compile_time_engine(self):
        self.assertEqual(AE.engine_feature("standard"), "v8")
        self.assertEqual(AE.engine_feature("lite"), "lite")
        script = (Path(ac.ROOT) / "scripts" / "build_android_jni.sh").read_text(encoding="utf-8")
        self.assertIn("V8_PREBUILT_UNAVAILABLE", script)
        self.assertIn("RQUICKJS_ANDROID_BUILD_FAILED", script)
        self.assertIn("BINDGEN_SYSROOT", script)
        self.assertIn("CLANG_RESOURCE_INCLUDE", script)
        self.assertIn("--with-hmi", script)
        self.assertIn("Failed to fetch the V8 prebuilt artifact", script)
        gradle = (Path(ac.ROOT) / "mobile" / "android" / "app" / "build.gradle.kts").read_text(encoding="utf-8")
        self.assertIn('create("standard")', gradle)
        self.assertIn('create("lite")', gradle)

    def test_build_apk_uses_flavor_specific_script_and_gradle_task(self):
        from unittest import mock
        from types import SimpleNamespace
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            script = root / "scripts" / "build_android_jni.sh"
            script.parent.mkdir(parents=True)
            script.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            gradle = root / ".tools" / "gradle-8.9" / "bin" / "gradle"
            gradle.parent.mkdir(parents=True)
            gradle.write_text("#!/bin/sh\nexit 0\n", encoding="utf-8")
            apk = root / "mobile" / "android" / "app" / "build" / "outputs" / "apk" / "lite" / "debug" / "app-lite-debug.apk"
            apk.parent.mkdir(parents=True)
            apk.write_bytes(b"apk")
            calls = []

            def fake_run(cmd, **kwargs):
                calls.append(cmd)
                return SimpleNamespace(returncode=0, stdout="ok", stderr="")

            with mock.patch.object(AE, "prepare_env", return_value={}), \
                    mock.patch.object(AE.subprocess, "run", side_effect=fake_run):
                got, err = AE.build_apk(root=str(root), env={}, flavor="lite")
            self.assertEqual(err, "")
            self.assertEqual(got, str(apk))
            self.assertIn("--flavor", calls[0])
            self.assertIn("lite", calls[0])
            self.assertIn(":app:assembleLiteDebug", calls[1])

    def test_planted_missing_engine_returns_blocked(self):
        from unittest import mock
        with tempfile.TemporaryDirectory() as tmp:
            for reason in ("V8_PREBUILT_UNAVAILABLE: no android prebuilt",
                           "RQUICKJS_ANDROID_BUILD_FAILED: cargo failed"):
                with mock.patch.object(AE, "build_apk", return_value=(None, reason)):
                    report, code = AE._run_install_smoke(
                        {"name": "mobile-lite", "flavor": "lite"}, tmp, {}, root=tmp)
                self.assertEqual(code, 3)
                self.assertEqual(report["status"], "blocked")
                self.assertTrue(report["reason"].startswith(reason.split(":")[0]))


class AndroidJavaTest(unittest.TestCase):
    def test_java_fallback_wired_for_sdkmanager_and_wrapper(self):
        provision = Path(PROVISION).read_text(encoding="utf-8")
        wrapper_path = Path(PROVISION).with_name("sdkmanager.sh")
        wrapper = wrapper_path.read_text(encoding="utf-8")
        for text in (provision, wrapper):
            self.assertIn(".pixi/envs/default/bin/java", text)
        self.assertTrue(os.access(str(wrapper_path), os.X_OK))


if __name__ == "__main__":
    unittest.main()
