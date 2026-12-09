import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "py"))
from codemod import Create, Replace, run  # noqa: E402


class T(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.w("a.py", "def f():\n    return 1\n")
        self.w("b.json", '{"x": 1}\n')

    def w(self, p, s):
        with open(os.path.join(self.d, p), "w", encoding="utf-8") as f:
            f.write(s)

    def r(self, p):
        return open(os.path.join(self.d, p), encoding="utf-8").read()

    def go(self, ops):
        o = io.StringIO()
        rc = run(ops, root=self.d, out=o)
        return rc, o.getvalue().strip().splitlines()[-1]

    def test_ok(self):
        rc, last = self.go([Replace("a.py", "return 1", "return 2"), Create("c.py", "x = 1\n")])
        self.assertEqual((rc, last), (0, "CODEMOD OK 2"))
        self.assertIn("return 2", self.r("a.py"))

    def test_anchor_count_mismatch_writes_nothing(self):
        rc, last = self.go([Replace("b.json", '"x": 1', '"x": 2'), Replace("a.py", "nope", "x")])
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("CODEMOD FAIL a.py 錨點出現 0 次"))
        self.assertEqual(self.r("b.json"), '{"x": 1}\n')  # 全有或全無：前一個 Replace 也沒寫

    def test_duplicate_anchor_needs_count(self):
        self.w("d.py", "x = 1\nx = 1\n")
        self.assertEqual(self.go([Replace("d.py", "x = 1", "x = 2")])[0], 1)
        self.assertEqual(self.go([Replace("d.py", "x = 1", "x = 2", count=2)])[0], 0)

    def test_syntax_error_rolls_back_all(self):
        rc, last = self.go([Replace("b.json", '"x": 1', '"x": 2'), Replace("a.py", "return 1", "return (")])
        self.assertEqual(rc, 1)
        self.assertIn("語法錯誤", last)
        self.assertEqual(self.r("b.json"), '{"x": 1}\n')
        self.assertIn("return 1", self.r("a.py"))

    def test_create_existing_refused(self):
        self.assertEqual(self.go([Create("a.py", "x")])[0], 1)

    def test_create_rolled_back_on_failure(self):
        rc, _ = self.go([Create("new.json", "{bad")])
        self.assertEqual(rc, 1)
        self.assertFalse(os.path.exists(os.path.join(self.d, "new.json")))

    def test_sh_syntax(self):
        self.w("s.sh", "echo hi\n")
        self.assertEqual(self.go([Replace("s.sh", "echo hi", "if then")])[0], 1)
        self.assertEqual(self.r("s.sh"), "echo hi\n")

    def test_md_traps(self):
        self.w("u.md", "### 標題\n" + "說明文字。" * 100 + "\n")
        for bad in ["$(cat /tmp/x)", "第一行\\n第二行"]:
            rc, last = self.go([Replace("u.md", "### 標題", "### 標題 " + bad)])
            self.assertEqual(rc, 1, bad)
            self.assertIn("CODEMOD FAIL", last)
        self.assertNotIn("$(cat", self.r("u.md"))

    def test_md_wipe_detected(self):
        body = "說明文字。" * 100
        self.w("v.md", "### A\n" + body + "\n")
        rc, last = self.go([Replace("v.md", body, "x")])
        self.assertEqual(rc, 1)
        self.assertIn("疑似被清空", last)
        self.assertEqual(self.go([Create("v.md", "x\n", overwrite=True)])[0], 0)

    def test_sequential_replaces_see_previous(self):
        rc, _ = self.go([Replace("a.py", "return 1", "return 2"), Replace("a.py", "return 2", "return 3")])
        self.assertEqual(rc, 0)
        self.assertIn("return 3", self.r("a.py"))


if __name__ == "__main__":
    unittest.main()
