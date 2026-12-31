import copy
import tempfile
import unittest
from pathlib import Path
from jsonschema.exceptions import ValidationError
from validate_self_model import ROOT, read_json, validate


class SelfModelTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schema = read_json(ROOT / "schemas/lumen-self-model.v1.schema.json")
        cls.seed = read_json(ROOT / "registry/lumen-self-model.seed.v1.json")

    def test_seed(self):
        self.assertTrue(validate(self.seed, self.schema))

    def test_missing_evidence(self):
        model = copy.deepcopy(self.seed)
        model["capabilities"][0]["evidence"] = []
        with self.assertRaises(ValueError):
            validate(model, self.schema)

    def test_observation_requires_evidence(self):
        model = copy.deepcopy(self.seed)
        model["claims"][0]["evidence"] = []
        with self.assertRaises(ValueError):
            validate(model, self.schema)

    def test_unknown_fields_and_confidence(self):
        for change in ("extra", "confidence"):
            model = copy.deepcopy(self.seed)
            if change == "extra":
                model["unexpected"] = True
            else:
                model["claims"][0]["confidence"] = 2
            with self.assertRaises(ValidationError):
                validate(model, self.schema)

    def test_nonfinite_and_duplicate_keys(self):
        model = copy.deepcopy(self.seed)
        model["claims"][0]["confidence"] = float("nan")
        with self.assertRaises(ValueError):
            validate(model, self.schema)
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "bad.json"
            for text in ('{"x": NaN}', '{"x": 1, "x": 2}', '{"x": 1e999}'):
                p.write_text(text, encoding="utf-8")
                with self.assertRaises(ValueError):
                    validate(read_json(p), self.schema) if "1e999" in text else read_json(p)

    def test_duplicate_ids(self):
        model = copy.deepcopy(self.seed)
        model["capabilities"].append(model["capabilities"][0])
        with self.assertRaises(ValueError):
            validate(model, self.schema)


if __name__ == "__main__":
    unittest.main()
