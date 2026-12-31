"""callsite_lint.py：清單外的呼叫擋下、減少要下修、註解／字串／測試不計。"""
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "py" / "callsite_lint.py"


class Callsite(unittest.TestCase):
    def run_lint(self, src, allowed):
        with tempfile.TemporaryDirectory() as t:
            d = pathlib.Path(t, "oh-my-moda/crates/oh-my-moda-agent/src")
            d.mkdir(parents=True)
            (d / "a.rs").write_text(src, encoding="utf-8")
            rules = pathlib.Path(t, "r.json")
            rules.write_text(json.dumps({"spawn": {"pattern": r"Command::new\(", "why": "w",
                                                   "allow": {"agent/a.rs": [allowed, "r"]} if allowed else {}}}), encoding="utf-8")
            p = subprocess.run([sys.executable, "-I", str(SCRIPT), "--repo", t, "--rules", str(rules)], capture_output=True, text=True, check=False)
            return p.returncode, p.stdout

    def test_listed_count_passes_and_comments_tests_ignored(self):
        src = 'fn f() { Command::new("x"); }\n// Command::new(\nconst S: &str = "Command::new(";\n#[cfg(test)]\nmod t {\n    fn g() { Command::new("y"); }\n}\n'
        self.assertEqual(self.run_lint(src, 1)[0], 0)

    def test_new_entry_fails(self):
        rc, out = self.run_lint('fn f() { Command::new("x"); }\n', 0)
        self.assertEqual(rc, 1)
        self.assertIn("VIOLATION callsite spawn agent/a.rs", out)

    def test_removed_entry_requires_shrink(self):
        rc, out = self.run_lint("fn f() {}\n", 1)
        self.assertEqual(rc, 1)
        self.assertIn("SHRINK callsite spawn agent/a.rs", out)


if __name__ == "__main__":
    unittest.main()
