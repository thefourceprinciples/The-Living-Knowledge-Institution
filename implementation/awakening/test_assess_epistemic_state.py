import unittest

from assess_epistemic_state import assess_item


class EpistemicAssessmentTests(unittest.TestCase):
    def test_unknown_when_no_evidence(self):
        self.assertEqual(
            assess_item({"evidence": []}, []),
            "unknown",
        )

    def test_unknown_category_does_not_hide_resolved_evidence_location(self):
        item = {
            "kind": "unknown",
            "evidence": [{"path": "x"}],
        }
        self.assertEqual(
            assess_item(item, [{"status": "resolved"}]),
            "evidence_located",
        )
        self.assertEqual(item["kind"], "unknown")

    def test_unknown_category_does_not_hide_unresolved_reference(self):
        item = {
            "kind": "unknown",
            "evidence": [{"path": "x"}],
        }
        self.assertEqual(
            assess_item(item, [{"status": "unresolved"}]),
            "evidence_incomplete",
        )
        self.assertEqual(item["kind"], "unknown")

    def test_all_matching_resolved_receipts_mean_only_evidence_located(self):
        item = {
            "kind": "observed_fact",
            "evidence": [{"path": "x"}, {"path": "y"}],
        }
        self.assertEqual(
            assess_item(item, [
                {"status": "resolved"},
                {"status": "resolved"},
            ]),
            "evidence_located",
        )

    def test_one_unresolved_receipt_means_incomplete(self):
        item = {
            "kind": "observed_fact",
            "evidence": [{"path": "x"}, {"path": "y"}],
        }
        self.assertEqual(
            assess_item(item, [
                {"status": "resolved"},
                {"status": "unresolved"},
            ]),
            "evidence_incomplete",
        )

    def test_missing_receipt_means_incomplete(self):
        item = {
            "kind": "observed_fact",
            "evidence": [{"path": "x"}, {"path": "y"}],
        }
        self.assertEqual(
            assess_item(item, [{"status": "resolved"}]),
            "evidence_incomplete",
        )

    def test_unexpected_receipt_means_incomplete(self):
        item = {
            "kind": "observed_fact",
            "evidence": [{"path": "x"}],
        }
        self.assertEqual(
            assess_item(item, [
                {"status": "resolved"},
                {"status": "resolved"},
            ]),
            "evidence_incomplete",
        )


if __name__ == "__main__":
    unittest.main()
