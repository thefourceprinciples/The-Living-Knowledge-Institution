import subprocess
import tempfile
import unittest
from pathlib import Path
from resolve_evidence import REPOSITORY, resolve


class EvidenceTests(unittest.TestCase):
    def test_pinned_blob(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            def git(*args):
                return subprocess.run(["git", "-C", d, *args], check=True,
                                      capture_output=True, text=True).stdout.strip()
            git("init")
            git("config", "user.name", "Test")
            git("config", "user.email", "test@example.invalid")
            (root / "sample.txt").write_text("hello", encoding="utf-8")
            git("add", "sample.txt")
            git("commit", "-m", "fixture")
            ref = {"repository": REPOSITORY, "commit": git("rev-parse", "HEAD"),
                   "path": "sample.txt", "kind": "source"}
            receipt = resolve(ref, root)
            self.assertEqual(receipt["status"], "resolved")
            self.assertEqual(receipt["bytes"], 5)
            self.assertEqual(len(receipt["sha256"]), 64)
            self.assertEqual(resolve(dict(ref, path="missing"), root)["status"], "unresolved")
            self.assertEqual(resolve(dict(ref, path="../sample.txt"), root)["reason"], "invalid_reference")
            self.assertEqual(resolve(dict(ref, repository="other/repo"), root)["reason"], "external_repository")


if __name__ == "__main__":
    unittest.main()
