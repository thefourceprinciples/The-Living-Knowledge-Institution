import copy
import unittest

from validate_ecosystem_manifest import ROOT, load, validate


class ManifestTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.base = load(ROOT / "ecosystem_manifest.v1.json")
        cls.schema = load(ROOT / "ecosystem_manifest.schema.v1.json")

    def setUp(self):
        self.manifest = copy.deepcopy(self.base)

    def errors(self):
        return validate(self.manifest, self.schema)

    def test_baseline(self):
        self.assertEqual(self.errors(), [])

    def test_duplicate_names(self):
        self.manifest["repositories"][1]["name"] = self.manifest["repositories"][0]["name"].upper()
        self.assertIn("Duplicate repository names", self.errors())

    def test_counts(self):
        self.manifest["inventory"]["expected_repository_count"] += 1
        self.manifest["inventory"]["archived_repository_count"] += 1
        self.assertIn("Repository count mismatch", self.errors())
        self.assertIn("Archived repository count mismatch", self.errors())

    def test_execution_rejected(self):
        self.manifest["governance"]["automatic_execution"] = True
        self.assertTrue(self.errors())

    def test_unknown_field_rejected(self):
        self.manifest["repositories"][0]["extra"] = True
        self.assertTrue(self.errors())

    def test_merge_target_required(self):
        self.manifest["repositories"][0]["disposition"] = "MERGE_INTO"
        self.assertTrue(self.errors())

    def test_merge_targets(self):
        record = self.manifest["repositories"][0]
        record["disposition"] = "MERGE_INTO"
        for target in (record["name"], "not-a-repository"):
            record["merge_target"] = target
            self.assertTrue(self.errors())
        record["merge_target"] = self.manifest["repositories"][1]["name"]
        self.assertEqual(self.errors(), [])

    def test_archived_record(self):
        record = next(r for r in self.manifest["repositories"] if r.get("currently_archived"))
        record["disposition"] = "KEEP_RESEARCH"
        self.assertTrue(self.errors())


if __name__ == "__main__":
    unittest.main()
