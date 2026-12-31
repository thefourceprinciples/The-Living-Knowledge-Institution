import copy
import tempfile
import unittest
from pathlib import Path
from metamorphosis import propose, verify, write_proposal, materialize


class MetamorphosisTests(unittest.TestCase):
    def test_proposal_is_inert_and_baseline_bound(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            target = root / "mission_runtime.py"
            target.write_text("original", encoding="utf-8")
            artifact = propose(root, target.name, "replacement", "experiment")
            self.assertTrue(verify(root, artifact))
            out = root / "proposal.json"
            write_proposal(out, root, artifact)
            self.assertEqual(target.read_text(), "original")
            with self.assertRaises(FileExistsError):
                write_proposal(out, root, artifact)
            target.write_text("changed", encoding="utf-8")
            with self.assertRaises(ValueError):
                verify(root, artifact)

    def test_stage_never_overwrites_baseline_and_writes_valid_json(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            target = root / "mission_runtime.py"
            target.write_text("old", encoding="utf-8")
            artifact = propose(root, target.name, "new", "experiment")
            workspace = root / "candidate"
            staged = materialize(root, artifact, workspace)
            self.assertEqual(staged.read_text(encoding="utf-8"), "new")
            self.assertEqual(target.read_text(encoding="utf-8"), "old")
            proposal_path = workspace / "proposal.json"
            raw = proposal_path.read_text(encoding="utf-8")
            self.assertTrue(raw.endswith("\n"))
            self.assertFalse(raw.endswith("\\n"))
            self.assertEqual(__import__("json").loads(raw), artifact)
            with self.assertRaises(FileExistsError):
                materialize(root, artifact, workspace)

    def test_rejects_scope_and_tampering(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / "mission_runtime.py").write_text("old", encoding="utf-8")
            with self.assertRaises(ValueError):
                propose(root, "../outside.py", "new", "reason")
            artifact = propose(root, "mission_runtime.py", "new", "reason")
            bad = copy.deepcopy(artifact)
            bad["proposal"]["replacement"] = "tampered"
            with self.assertRaises(ValueError):
                verify(root, bad)
            with self.assertRaises(ValueError):
                write_proposal(root / "live.py", root, artifact)


if __name__ == "__main__":
    unittest.main()
