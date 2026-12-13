"""Audit final aapt output for the offline STS Android game.

This is a packaging policy check, not a malware scanner or Play Protect verdict.
"""
import re
import sys
import unittest
from pathlib import Path


def audit(badging: str, permissions: str, manifest: str) -> None:
    if "application-debuggable" in badging:
        raise ValueError("Release APK is debuggable")
    if not re.search(r"(?m)^\s*package:\s+com\.sts\.survivethestupidity\s*$", permissions):
        raise ValueError("Unexpected or missing package in permission report")
    if re.search(r"(?m)^\s*(?:uses-permission[^:]*|permission(?:-group|-tree)?):", permissions):
        raise ValueError("Offline game must not request or declare Android permissions")
    for name in ("debuggable", "usesCleartextTraffic"):
        if not re.search(rf"(?m)^\s*A: android:{name}\([^)]*\)=\(type 0x12\)0x0\s*$", manifest):
            raise ValueError(f"Expected explicit android:{name}=false")
    elements = re.findall(r"(?m)^\s*E: ([\w-]+)\b", manifest)
    if elements.count("application") != 1 or elements.count("activity") != 1:
        raise ValueError("Expected one application and one launcher activity")
    for tag in ("service", "receiver", "provider", "activity-alias", "permission", "permission-group", "permission-tree"):
        if tag in elements:
            raise ValueError(f"Unexpected Android component or declaration: {tag}")
    if any(tag.startswith("uses-permission") for tag in elements):
        raise ValueError("Unexpected permission in final manifest")
    if not re.search(r"(?m)^\s*A: android:exported\([^)]*\)=\(type 0x12\)0xffffffff\s*$", manifest):
        raise ValueError("Launcher activity must explicitly be exported")
    print("Android manifest security policy passed (offline, zero permissions).")


class PolicyTests(unittest.TestCase):
    good_manifest = """E: manifest (line=1)
  E: application (line=2)
    A: android:debuggable(0x0101000f)=(type 0x12)0x0
    A: android:usesCleartextTraffic(0x010104ec)=(type 0x12)0x0
    E: activity (line=3)
      A: android:exported(0x01010010)=(type 0x12)0xffffffff
"""
    good_permissions = "package: com.sts.survivethestupidity\n"

    def test_offline_release(self):
        audit("", self.good_permissions, self.good_manifest)

    def test_reject_extra_permissions(self):
        with self.assertRaises(ValueError):
            audit("", self.good_permissions + "uses-permission: name='android.permission.INTERNET'\n", self.good_manifest)

    def test_reject_debuggable(self):
        with self.assertRaises(ValueError):
            audit("application-debuggable", self.good_permissions, self.good_manifest)

    def test_reject_extra_components(self):
        with self.assertRaises(ValueError):
            audit("", self.good_permissions, self.good_manifest + "    E: service (line=4)\n")

    def test_reject_cleartext(self):
        with self.assertRaises(ValueError):
            audit("", self.good_permissions, self.good_manifest.replace("0x010104ec)=(type 0x12)0x0", "0x010104ec)=(type 0x12)0xffffffff"))

    def test_reject_missing_exported(self):
        with self.assertRaises(ValueError):
            audit("", self.good_permissions, self.good_manifest.replace("android:exported", "android:other"))


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        unittest.main(argv=[sys.argv[0]])
    elif len(sys.argv) == 4:
        audit(*(Path(arg).read_text(encoding="utf-8") for arg in sys.argv[1:]))
    else:
        raise SystemExit("Usage: check_android_manifest.py BADGING PERMISSIONS MANIFEST | --self-test")
