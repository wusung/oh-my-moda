"""qa_left.py：區分驗收過期與未 commit。"""
import pathlib
import sys
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import qa_left as Q  # noqa: E402


class Report(unittest.TestCase):
    def test_all_done_is_silent(self):
        self.assertEqual(Q.report(["A-1"], lambda i: False, lambda i: True), "")

    def test_stale_and_left_are_separated(self):
        line = Q.report(["A-1", "A-2", "A-3"], lambda i: i == "A-1", lambda i: i == "A-3")
        self.assertEqual(line, "A-1_A-2\t驗收已過期，需要重驗：A-1；驗收檔還沒 commit 到 main：A-2；")


if __name__ == "__main__":
    unittest.main()
