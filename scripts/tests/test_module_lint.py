"""module_lint.py 單元測試：量測（file／fn／inline）、棘輪比對、基準只能下修。"""
import io
import json
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parents[1] / "py"))
import module_lint as M  # noqa: E402


def fn(name, body_lines, indent=""):
    inner = "\n".join(f"{indent}    let _x{i} = {i};" for i in range(body_lines))
    return f"{indent}pub fn {name}() {{\n{inner}\n{indent}}}\n"


class Repo:
    def __init__(self):
        self.td = tempfile.TemporaryDirectory()
        self.root = Path(self.td.name)
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        (self.root / "scripts").mkdir()

    def write(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")

    def run(self, *args):
        out = io.StringIO()
        with redirect_stdout(out):
            rc = M.main(["--repo", str(self.root), *args])
        return rc, out.getvalue()

    def commit(self):
        subprocess.run(["git", "-C", str(self.root), "add", "-A"], check=True)
        subprocess.run(["git", "-C", str(self.root), "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "c"], check=True)


SRC = "oh-my-moda/crates/oh-my-moda-agent/src/"


class Measure(unittest.TestCase):
    def test_fn_length_counts_signature_to_closing_brace(self):
        lines = fn("big", 10).splitlines()
        self.assertEqual(M.fn_lengths(lines), [("big", 12)])

    def test_trait_declaration_ignored(self):
        lines = ["pub trait T {", "    fn a(&self);", "    fn b(&self) -> u8;", "}"]
        self.assertEqual(M.fn_lengths(lines), [])

    def test_multiline_signature_and_nested(self):
        text = "impl X {\n    pub async fn run(\n        a: u8,\n    ) -> u8 {\n        if a > 0 {\n            1\n        } else {\n            2\n        }\n    }\n}\n"
        self.assertEqual(M.fn_lengths(text.splitlines()), [("run", 9)])

    def test_inline_tests_block(self):
        text = "fn a() {}\n#[cfg(test)]\nmod tests {\n" + "    #[test]\n    fn t() {}\n" * 3 + "}\n"
        self.assertEqual(M.inline_tests(text.splitlines()), 8)
        self.assertEqual(M.inline_tests(["#[cfg(test)]", "mod tests;"]), 0)


class TestList(unittest.TestCase):
    def test_every_integration_test_is_listed(self):
        r = Repo()
        self.addCleanup(r.td.cleanup)
        crate = "oh-my-moda/crates/oh-my-moda-agent/"
        r.write(SRC + "small.rs", fn("ok", 5))
        for n in ("a", "b", "a_support/mod"):
            r.write(f"{crate}tests/it/{n}.rs", "")
        r.write(crate + "tests/it/main.rs", "mod a;\n// mod b;\n")
        rc, out = r.run()
        self.assertEqual((rc, out.count("VIOLATION")), (1, 1), out)
        self.assertIn("tests/it/b.rs 沒有登記", out)
        r.write(crate + "tests/it/main.rs", "mod a;\nmod b;\n")
        self.assertEqual(r.run()[0], 0)
        r.write(crate + "tests/c.rs", "")
        rc, out = r.run()
        self.assertEqual((rc, out.count("VIOLATION")), (1, 1), out)
        self.assertIn("tests/c.rs 放在最上層", out)


class Ratchet(unittest.TestCase):
    def setUp(self):
        self.r = Repo()
        self.r.write(SRC + "small.rs", fn("ok", 5))
        self.addCleanup(self.r.td.cleanup)

    def test_clean_repo_ok(self):
        rc, out = self.r.run()
        self.assertEqual(rc, 0, out)
        self.assertIn("MODULE-LINT OK 1", out)

    def test_new_long_fn_fails(self):
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 5))
        rc, out = self.r.run()
        self.assertEqual(rc, 1)
        self.assertIn("VIOLATION fn " + SRC + "a.rs::huge", out)

    def test_file_limits_entry_vs_other(self):
        self.r.write("oh-my-moda/crates/oh-my-moda-cli/src/main.rs", "//\n" * (M.ENTRY_MAX + 1))
        self.r.write(SRC + "big.rs", "//\n" * M.ENTRY_MAX)
        rc, out = self.r.run()
        self.assertIn("VIOLATION file oh-my-moda/crates/oh-my-moda-cli/src/main.rs", out)
        self.assertNotIn("big.rs", out)

    def test_baseline_allows_existing_but_not_growth(self):
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 5))
        self.assertEqual(self.r.run("--write-baseline")[0], 0)
        rc, out = self.r.run()
        self.assertEqual(rc, 0, out)
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 6))
        rc, out = self.r.run()
        self.assertEqual(rc, 1)
        self.assertIn("> 基準", out)

    def test_shrink_reported_and_moved_fn_keeps_key(self):
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 5))
        self.r.run("--write-baseline")
        (self.r.root / SRC / "a.rs").unlink()
        self.r.write(SRC + "sub/b.rs", fn("huge", M.FN_MAX + 2))
        rc, out = self.r.run()
        self.assertEqual(rc, 0, out)
        self.assertIn("MOVED fn " + SRC + "a.rs::huge", out)
        self.r.commit()
        self.r.run("--write-baseline")
        rc, out = self.r.run("--base", "HEAD")
        self.assertEqual(rc, 0, out)

    def test_same_name_in_other_file_not_masked(self):
        self.r.write(SRC + "a.rs", fn("run", M.FN_MAX + 50))
        self.r.run("--write-baseline")
        self.r.write(SRC + "b.rs", fn("run", M.FN_MAX + 5))
        rc, out = self.r.run()
        self.assertEqual(rc, 1)
        self.assertIn("VIOLATION fn " + SRC + "b.rs::run", out)

    def test_move_cannot_grow(self):
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 5))
        self.r.run("--write-baseline")
        (self.r.root / SRC / "a.rs").unlink()
        self.r.write(SRC + "b.rs", fn("huge", M.FN_MAX + 9))
        rc, out = self.r.run()
        self.assertEqual(rc, 1)

    def test_baseline_cannot_grow_vs_base(self):
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 5))
        self.r.run("--write-baseline")
        self.r.commit()
        self.r.write(SRC + "b.rs", fn("other", M.FN_MAX + 1))
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 9))
        self.r.run("--write-baseline")
        rc, out = self.r.run("--base", "HEAD")
        self.assertEqual(rc, 1)
        self.assertIn("新增基準項目", out)
        self.assertIn("調高", out)

    def test_split_fn_may_transfer_budget(self):
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 300))
        self.r.run("--write-baseline")
        self.r.commit()
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 50))
        self.r.write(SRC + "b.rs", fn("extracted", M.FN_MAX + 200))
        self.r.run("--write-baseline")
        rc, out = self.r.run("--base", "HEAD")
        self.assertEqual(rc, 0, out)
        self.assertIn("BUDGET fn", out)

    def test_baseline_file_shape(self):
        self.r.write(SRC + "a.rs", fn("huge", M.FN_MAX + 5))
        self.r.run("--write-baseline")
        data = json.loads((self.r.root / M.BASELINE).read_text())
        self.assertEqual(set(data), {"file", "fn", "inline"})


if __name__ == "__main__":
    unittest.main()
