import unittest
from assess_epistemic_state import assess_item


class EpistemicAssessmentTests(unittest.TestCase):
    def test_unknown_when_no_evidence(self):
        self.assertEqual(assess_item({"evidence": []}, []), "unknown")

    def test_explicit_unknown_is_not_promoted(self):
        item = {"kind": "unknown", "evidence": [
            {"repository": "local", "path": "x", "commit": "a", "kind": "source"}
        ]}
        self.assertEqual(assess_item(item, [{"status": "resolved"}]), "unknown")

    def test_all_resolved_means_only_evidence_located(self):
        item = {"kind": "observed_fact", "evidence": [{"path": "x"}]}
        self.assertEqual(assess_item(item, [{"status": "resolved"}]),
                         "evidence_located")

    def test_one_unresolved_means_incomplete(self):
        item = {"kind": "observed_fact", "evidence": [
            {"path": "x"}, {"path": "y"}
        ]}
        self.assertEqual(assess_item(item, [
            {"status": "resolved"}, {"status": "unresolved"}
        ]), "evidence_incomplete")


if __name__ == "__main__":
    unittest.main()
