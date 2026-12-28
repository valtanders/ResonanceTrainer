"""Packaging regression tests. Fixtures never contain actual game or trainer data."""

import hashlib
import os
import tempfile
import unittest
import zipfile
from pathlib import Path

from package_release import DOCS, package


class PackageReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.source = self.root / "source"
        self.out = self.root / "dist"
        self.source.mkdir()
        for doc in DOCS:
            (self.source / doc).write_text(f"test fixture {doc}\n", encoding="utf-8")
        (self.source / "RELEASE_NOTES.md").write_text("## Resonance Trainer v1.0.0\n", encoding="utf-8")
        (self.source / "Cargo.toml").write_text(
            '[package]\nname="resonance-trainer"\nversion="1.0.0"\nlicense="GPL-3.0-only"\n',
            encoding="utf-8",
        )
        (self.source / "Cargo.lock").write_text("# fixture\n", encoding="utf-8")
        (self.source / "build.rs").write_text("fn main() {}\n", encoding="utf-8")
        (self.source / ".cargo").mkdir()
        (self.source / ".cargo/config.toml").write_text('[source.vendored-sources]\ndirectory="vendor"\n', encoding="utf-8")
        (self.source / "assets").mkdir()
        (self.source / "assets/resonance.png").write_bytes(b"test image")
        self.crate = self.source / "vendor" / "fixture-1.0.0"
        self.crate.mkdir(parents=True)
        (self.crate / "Cargo.toml").write_text(
            '[package]\nname="fixture"\nversion="1.0.0"\nlicense="MIT"\nlicense-file="terms.txt"\n',
            encoding="utf-8",
        )
        (self.crate / "terms.txt").write_text("fixture custom license\n", encoding="utf-8")
        (self.crate / "LICENSE-MIT").write_text("fixture license\n", encoding="utf-8")
        (self.crate / "NOTICE").write_text("fixture notice\n", encoding="utf-8")
        (self.crate / ".cargo-checksum.json").write_text("{}", encoding="utf-8")
        (self.crate / "assets").mkdir()
        (self.crate / "assets/OFL.txt").write_text("fixture font license\n", encoding="utf-8")
        self.exe = self.root / "fixture.exe"
        self.exe.write_bytes(b"not a real executable - test fixture")

    def test_complete_archives_and_lf_checksums(self):
        package(self.source, self.exe, self.out, "1.0.0")
        names = {p.name for p in self.out.iterdir()}
        self.assertEqual(names, {
            "ResonanceTrainer-v1.0.0-windows-x64.zip",
            "ResonanceTrainer-v1.0.0-source.zip",
            "SHA256SUMS.txt", "RELEASE_NOTES.md"
        })
        binary = self.out / "ResonanceTrainer-v1.0.0-windows-x64.zip"
        with zipfile.ZipFile(binary) as z:
            files = set(z.namelist())
            self.assertTrue({"LICENSE", "SOURCE.txt", "assets/resonance.png",
                "THIRD_PARTY_LICENSES/fixture-1.0.0/LICENSE-MIT",
                "THIRD_PARTY_LICENSES/fixture-1.0.0/NOTICE",
                "THIRD_PARTY_LICENSES/fixture-1.0.0/terms.txt",
                "THIRD_PARTY_LICENSES/fixture-1.0.0/assets/OFL.txt"} <= files)
            self.assertEqual(z.read("ResonanceTrainer.exe"), self.exe.read_bytes())
        with zipfile.ZipFile(self.out / "ResonanceTrainer-v1.0.0-source.zip") as z:
            self.assertIn(".cargo/config.toml", z.namelist())
            self.assertIn("vendor/fixture-1.0.0/.cargo-checksum.json", z.namelist())
            self.assertNotIn("ResonanceTrainer.exe", z.namelist())
        checksum = (self.out / "SHA256SUMS.txt").read_bytes()
        self.assertNotIn(b"\r", checksum)
        for line in checksum.decode("ascii").splitlines():
            digest, filename = line.split("  ", 1)
            self.assertEqual(digest, hashlib.sha256((self.out / filename).read_bytes()).hexdigest())
        self.assertEqual((self.out / "RELEASE_NOTES.md").read_bytes(), (self.source / "RELEASE_NOTES.md").read_bytes())

    def test_old_vendored_timestamps_are_normalized(self):
        legacy = self.crate / "legacy.txt"
        original = b"legacy vendored file"
        legacy.write_bytes(original)
        # A date safely before 1980, including in any runner time zone.
        os.utime(legacy, (86400, 86400))
        before = legacy.stat().st_mtime_ns
        package(self.source, self.exe, self.out, "1.0.0")
        with zipfile.ZipFile(self.out / "ResonanceTrainer-v1.0.0-source.zip") as z:
            entry = "vendor/fixture-1.0.0/legacy.txt"
            self.assertEqual(z.getinfo(entry).date_time, (1980, 1, 1, 0, 0, 0))
            self.assertEqual(z.read(entry), original)
            self.assertIsNone(z.testzip())
        self.assertEqual(legacy.stat().st_mtime_ns, before)

    def test_missing_project_license_rejected(self):
        (self.source / "LICENSE").unlink()
        with self.assertRaisesRegex(ValueError, "LICENSE"):
            package(self.source, self.exe, self.out, "1.0.0")

    def test_mismatched_version_rejected(self):
        with self.assertRaisesRegex(ValueError, "version"):
            package(self.source, self.exe, self.out, "1.0.1")

    def test_mismatched_release_notes_rejected(self):
        (self.source / "RELEASE_NOTES.md").write_text("## Resonance Trainer v0.9.2\n", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "Release notes version"):
            package(self.source, self.exe, self.out, "1.0.0")
        self.assertFalse(self.out.exists())

    def test_missing_checksum_from_one_of_multiple_packages_rejected(self):
        second = self.source / "vendor" / "second-1.0.0"
        second.mkdir()
        (second / "Cargo.toml").write_text('[package]\nname="second"\nversion="1.0.0"\n', encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "checksums"):
            package(self.source, self.exe, self.out, "1.0.0")
        self.assertFalse(self.out.exists())

    def test_missing_vendor_checksum_rejected(self):
        (self.crate / ".cargo-checksum.json").unlink()
        with self.assertRaisesRegex(ValueError, "checksums"):
            package(self.source, self.exe, self.out, "1.0.0")


if __name__ == "__main__":
    unittest.main()
