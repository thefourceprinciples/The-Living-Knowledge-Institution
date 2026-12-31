import tempfile
import unittest
from pathlib import Path

from mission_runtime import create, transition, save, load


class MissionTests(unittest.TestCase):
    def test_checkpoint_resume_complete(self):
        m = create("m1", "Review source", ["collect", "summarize"])
        m = transition(m, "advance")
        m = transition(m, "hold")
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "mission.json"
            save(path, m)
            m = load(path)
        with self.assertRaises(ValueError):
            transition(m, "advance")
        m = transition(m, "resume")
        m = transition(m, "advance")
        self.assertEqual(m["state"], "completed")
        with self.assertRaises(ValueError):
            transition(m, "resume")

    def test_invalid_input(self):
        for tasks in ([], ["x", "x"], [None]):
            with self.assertRaises(ValueError):
                create("m", "mandate", tasks)
        m = create("m", "mandate", ["task"])
        m["cursor"] = True
        with self.assertRaises(ValueError):
            transition(m, "advance")

    def test_invalid_checkpoint(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "bad.json"
            path.write_text('{"version": 1}', encoding="utf-8")
            with self.assertRaises(ValueError):
                load(path)


if __name__ == "__main__":
    unittest.main()
