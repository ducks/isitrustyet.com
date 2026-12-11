import unittest, tempfile
from pathlib import Path
from release import metadata
class ReleaseTests(unittest.TestCase):
    def test_rejects_missing_build(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)
            (p/'Cargo.toml').write_text('[package]\nversion="2026.12.10"\n')
            (p/'Cargo.lock').write_text('[[package]]\nname="isitrustyet"\nversion="2026.12.10"\n')
            (p/'CHANGELOG.md').write_text('2026.12.10')
            with self.assertRaises(AssertionError): metadata(p)
    def test_rejects_version_mismatch(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)
            (p/'Cargo.toml').write_text('[package]\nversion="2026.12.10"\n')
            (p/'Cargo.lock').write_text('[[package]]\nname="isitrustyet"\nversion="2026.12.09"\n')
            with self.assertRaises(AssertionError): metadata(p)
