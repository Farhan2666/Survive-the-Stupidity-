"""Fail closed if the testing APK lacks the native Android payload."""
import struct
import sys
from pathlib import Path
from zipfile import ZipFile

# Validate that the exact original PNG/WAV payloads are present inside both native libraries.
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
from prepare_character_assets import load_assets
from prepare_audio_assets import generate
from tempfile import TemporaryDirectory
from prepare_combat_assets import generate as combat_assets

def verify(apk: Path) -> None:
    originals = load_assets()
    originals.update(combat_assets())
    with TemporaryDirectory() as directory:
        root=Path(directory)
        for item in generate(root):
            originals[item["file"]]=(root/item["file"]).read_bytes()
    with ZipFile(apk) as z:
        bad = z.testzip()
        if bad is not None:
            raise ValueError(f"Corrupt ZIP entry: {bad}")
        names = z.namelist()
        if len(names) != len(set(names)):
            raise ValueError("Duplicate archive entries")
        if "AndroidManifest.xml" not in names or "classes.dex" not in names:
            raise ValueError("Missing Android manifest or Java activity bytecode")
        for abi, elf_class, machine in [
            ("arm64-v8a", 2, 183),
            ("armeabi-v7a", 1, 40),
        ]:
            matches = [
                n for n in names if n.startswith(f"lib/{abi}/")
                and n.endswith("/libsts.so")
            ]
            if len(matches) != 1:
                raise ValueError(f"Expected exactly one native libsts.so for {abi}: {matches}")
            data = z.read(matches[0])
            if len(data) < 64 or data[:4] != b"\x7fELF" or data[4] != elf_class or data[5] != 1:
                raise ValueError(f"Invalid ELF header for {abi}")
            actual = struct.unpack_from("<H", data, 18)[0]
            if actual != machine:
                raise ValueError(f"Unexpected ELF machine for {abi}: {actual}")
            for name, payload in originals.items():
                if payload not in data:
                    raise ValueError(f"Missing embedded original {name} in {abi}")
            print(f"Verified {abi}: {matches[0]} ({len(data):,} bytes), {len(originals)} embedded PNG/WAV payloads")
    print("APK payload checks passed.")

if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: python3 tools/verify_apk.py FILE.apk")
    verify(Path(sys.argv[1]))
