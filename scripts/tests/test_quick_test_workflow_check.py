"""quick_test_workflow_check.py：現行 workflow 通過；加上其他觸發或權限就不通過。"""
import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.append(str(HERE))
import quick_test_workflow_check as C  # noqa: E402

TEXT = (HERE.parents[1] / ".github/workflows/quick-test.yml").read_text(encoding="utf-8")


class Check(unittest.TestCase):
    def test_current(self):
        self.assertTrue(C.ok(TEXT))

    def test_rejects(self):
        for a, b in (("on:\n", "on:\n  pull_request:\n"), ("on:\n", "on:\n  push:\n"), ("on:\n  workflow_dispatch:", "on: [workflow_dispatch, pull_request]\nx:"),
                     ("  contents: read", "  contents: write"), ("  contents: read", "  contents: read\n  id-token: write"),
                     ("    timeout-minutes: 30", "    timeout-minutes: 30\n    permissions: write-all")):
            with self.subTest(b=b):
                self.assertIn(a, TEXT)
                self.assertFalse(C.ok(TEXT.replace(a, b, 1)))


if __name__ == "__main__":
    unittest.main()
