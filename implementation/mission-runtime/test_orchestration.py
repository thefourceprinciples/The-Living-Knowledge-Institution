import json
import tempfile
import unittest
from pathlib import Path
from orchestrator import mandate, start, step, inspect, control, digest
from steward_console import run_queue, render


class OrchestrationTests(unittest.TestCase):
    def test_queue_and_console(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "a.mission.json"
            start(path, mandate("a", "Topic", 1))
            self.assertEqual(run_queue(d)[0]["status"], "waiting_for_input")
            entry = {"id": "alm-1", "topic": "Topic", "synthesis": "<script>text</script>"}
            Path(str(path) + ".input.json").write_text(json.dumps(entry), encoding="utf-8")
            control(path, "hold")
            self.assertEqual(run_queue(d), [])
            control(path, "resume")
            self.assertEqual(run_queue(d)[0]["status"], "completed")
            view = inspect(path)
            self.assertEqual(view["receipt"]["result"]["status"], "provisional")
            self.assertEqual(view["review"], "pending")
            self.assertIn("&lt;script&gt;", render(d))
            self.assertNotIn("<script>", render(d))
            self.assertEqual(run_queue(d), [])

    def test_reject_wrong_topic_and_tamper(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "a.mission.json"
            start(path, mandate("a", "Topic", 1))
            with self.assertRaises(ValueError):
                step(path, {"id": "1", "topic": "Other", "synthesis": "x"})
            step(path, {"id": "1", "topic": "Topic", "synthesis": "x"})
            receipt = Path(str(path) + ".receipt.json")
            data = json.loads(receipt.read_text())
            data["result"]["synthesis"] = "changed"
            receipt.write_text(json.dumps(data))
            with self.assertRaises(ValueError):
                inspect(path)

    def test_invalid_budget(self):
        for n in (True, 0, 101, float("nan")):
            with self.assertRaises(ValueError):
                mandate("a", "topic", n)
        with self.assertRaises(ValueError):
            digest({"x": float("nan")})


if __name__ == "__main__":
    unittest.main()
