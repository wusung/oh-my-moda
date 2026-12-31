"""SA-369 P1～P4：型錄產生腳本。不連網。"""
import contextlib
import copy
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.append(str(ROOT / "scripts/py"))
import provider_catalog as catalog  # noqa: E402


def model(**changes):
    base = {"id": "m1", "name": "M1", "tool_call": True, "modalities": {"input": ["text"], "output": ["text"]},
            "limit": {"context": 1000, "output": 100}}
    return {**base, **changes}


def provider(models=None, **changes):
    base = {"name": "Acme", "npm": "@ai-sdk/openai-compatible", "api": "https://api.acme.test/v1",
            "doc": "https://acme.test/docs", "env": ["ACME_KEY"],
            "models": {m["id"]: m for m in (models or [model()])}}
    return {**base, **changes}


ROW = {"id": "acme", "group": "cloud", "verified": True, "env": ["ACME_KEY"]}


class Run:
    def __init__(self, directory):
        self.dir = Path(directory)
        self.out = self.dir / "catalog.jsonl"

    def build(self, raw, providers=(ROW,), excluded=()):
        (self.dir / "api.json").write_text(json.dumps(raw), encoding="utf-8")
        (self.dir / "approved.json").write_text(json.dumps({"providers": list(providers), "excluded": list(excluded)}), encoding="utf-8")
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            code = catalog.main(["build", str(self.dir / "api.json"), "--date", "2026-12-31",
                                 "--approved", str(self.dir / "approved.json"), "--out", str(self.out)])
        return code, stdout.getvalue(), stderr.getvalue()

    def rows(self):
        return [json.loads(line) for line in self.out.read_text(encoding="utf-8").splitlines()[1:]]


class ProviderCatalogTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.run_ = Run(temp.name)

    def test_p1_only_approved_providers_are_listed(self):
        raw = {"acme": provider(), "new-reseller": provider()}
        code, out, _ = self.run_.build(raw)
        self.assertEqual((code, [r["id"] for r in self.run_.rows()]), (0, ["acme"]))
        self.assertIn("new-reseller", out)
        self.assertEqual(self.run_.build(raw, providers=[ROW, {**ROW, "id": "new-reseller"}])[0], 0)
        self.assertEqual([r["id"] for r in self.run_.rows()], ["acme", "new-reseller"])
        code, _, err = self.run_.build(raw, excluded=[{"id": "acme", "reason": "x"}])
        self.assertEqual(code, 1)
        self.assertIn("acme", err)

    def test_p1_real_snapshot_has_no_excluded_provider(self):
        approved = json.loads((catalog.DATA / "approved.json").read_text(encoding="utf-8"))
        rows = (catalog.DATA / "catalog.jsonl").read_text(encoding="utf-8").splitlines()[1:]
        listed = {json.loads(line)["id"] for line in rows}
        self.assertEqual(listed & {r["id"] for r in approved["excluded"]}, set())
        self.assertTrue(listed <= {r["id"] for r in approved["providers"]})

    def test_p2_models_that_cannot_be_used_are_skipped(self):
        cases = {
            "no-tool": {"tool_call": False},
            "deprecated": {"status": "deprecated"},
            "no-text": {"modalities": {"input": ["text"], "output": ["audio"]}},
            "unsupported": {"provider": {"npm": "@ai-sdk/anthropic"}},
            "other-api": {"provider": {"shape": "responses"}},
            "other-host": {"provider": {"api": "https://other.test/v1"}},
            "other-path": {"provider": {"api": "https://api.acme.test/v2"}},
            "has#hash": {},
        }
        models = [model(id="good")] + [model(id=name, **change) for name, change in cases.items()]
        self.assertEqual(self.run_.build({"acme": provider(models)})[0], 0)
        self.assertEqual([m["id"] for m in self.run_.rows()[0]["models"]], ["good"])

    def test_p3_unsafe_input_fails_and_keeps_the_old_file(self):
        good = {"acme": provider()}
        self.assertEqual(self.run_.build(good)[0], 0)
        before = self.run_.out.read_bytes()
        for change in (
            {"api": "http://example.com/v1"},
            {"api": "https://user@api.acme.test/v1"},
            {"env": ["ACME_KEY", "ACME_REGION"]},
            {"name": "Ac\x1bme"},
            {"npm": "@acme/unknown"},
            {"models": [model(provider={"shape": "other"})]},
        ):
            with self.subTest(change=change):
                self.assertEqual(self.run_.build({"acme": provider(**change)})[0], 1)
                self.assertEqual(self.run_.out.read_bytes(), before)
        self.assertEqual(self.run_.build(good, providers=[ROW, {**ROW, "id": "gone"}])[0], 1)
        self.assertEqual(self.run_.build(good)[0], 0)
        local = {"api": "http://127.0.0.1:1/v1"}
        self.assertEqual(self.run_.build({"acme": provider(**local)})[0], 0)

    def test_p3_hidden_characters_and_unsafe_doc_urls_fail(self):
        for change in (
            {"name": "Ac\u202eme"},
            {"name": "Ac\u2028me"},
            {"name": "Ac\u2029me"},
            {"doc": "http://acme.test/docs"},
            {"doc": "https://user:pw@acme.test/docs"},
            {"doc": "https://acme.test/a b"},
        ):
            with self.subTest(change=change):
                self.assertEqual(self.run_.build({"acme": provider(**change)})[0], 1)
                self.assertFalse(self.run_.out.exists())

    def test_p4_output_is_reproducible_and_reports_host_changes(self):
        raw = {"acme": provider()}
        self.run_.build(raw)
        before = self.run_.out.read_bytes()
        self.run_.build(raw)
        self.assertEqual(self.run_.out.read_bytes(), before)
        moved = copy.deepcopy(raw)
        moved["acme"]["api"] = "https://new.acme.test/v1"
        _, out, _ = self.run_.build(moved)
        self.assertIn("api.acme.test -> new.acme.test", out)


if __name__ == "__main__":
    unittest.main()
