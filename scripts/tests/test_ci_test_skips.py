"""scripts/py/ci_test_skips.py 的 unittest（列出 JUnit／test.log 中的略過行；只用暫存檔）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_ci_test_skips.py'
"""
import io
import pathlib
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import ci_test_skips as S  # noqa: E402

JUNIT = """<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="nextest-run" tests="4" failures="0" errors="0">
  <testsuite name="oh-my-moda-cli::sa093_sandbox_fs" tests="2">
    <testcase name="ro_root" classname="oh-my-moda-cli::sa093_sandbox_fs">
      <system-out></system-out>
      <system-err>SKIPPED（未驗證）ro_root：bwrap 無法使用：not found
second line SKIPPED again</system-err>
    </testcase>
    <testcase name="ok_case" classname="oh-my-moda-cli::sa093_sandbox_fs">
      <system-err>[mcp] 略過 user scope 的 MCP 設定：x
warning: autoCompactWindow：bad；已略過</system-err>
    </testcase>
  </testsuite>
  <testsuite name="oh-my-moda-cli::sa210_fixed_bar" tests="1">
    <testcase name="bar" classname="oh-my-moda-cli::sa210_fixed_bar">
      <system-err>  SKIP sa210_fixed_bar：PATH 內沒有 tmux，無法擷取畫面</system-err>
    </testcase>
  </testsuite>
</testsuites>
"""
LOG = """ommd-ci: nextest
SKIPPED nextest line (covered by junit)
ommd-ci: doctest
略過 doc example
ommd-ci: end nextest=0 doctest=0
"""


def run(*argv):
    buf = io.StringIO()
    with redirect_stdout(buf):
        rc = S.main(list(argv))
    return rc, buf.getvalue().splitlines()


class T(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.addCleanup(self.d.cleanup)
        self.j = pathlib.Path(self.d.name, "junit.xml")
        self.j.write_text(JUNIT, encoding="utf-8")
        self.lg = pathlib.Path(self.d.name, "test.log")
        self.lg.write_text(LOG, encoding="utf-8")

    def test_lists_hits_and_counts(self):
        rc, out = run("--junit", str(self.j), "--log", str(self.lg))
        self.assertEqual(rc, 0)
        self.assertIn("SKIP oh-my-moda-cli::sa093_sandbox_fs ro_root：SKIPPED（未驗證）ro_root：bwrap 無法使用：not found（另 1 行）", out)
        self.assertIn("SKIP oh-my-moda-cli::sa210_fixed_bar bar：SKIP sa210_fixed_bar：PATH 內沒有 tmux，無法擷取畫面", out)
        self.assertIn("SKIP doctest -：略過 doc example", out)
        self.assertFalse(any("ok_case" in ln for ln in out))   # 產品警告的「略過」不在行首
        self.assertEqual(out[-1], "TEST SKIPS 3 個測試、4 行（檔：doctest oh-my-moda-cli::sa093_sandbox_fs oh-my-moda-cli::sa210_fixed_bar）")

    def test_none(self):
        self.j.write_text('<testsuites><testsuite name="x"><testcase name="a" classname="x"/></testsuite></testsuites>', encoding="utf-8")
        self.assertEqual(run("--junit", str(self.j))[1], ["TEST SKIPS 0"])

    def test_missing_file_never_fails(self):
        rc, out = run("--junit", str(pathlib.Path(self.d.name, "nope.xml")))
        self.assertEqual(rc, 0)
        self.assertTrue(out[-1].startswith("TEST SKIPS ? 讀不到：junit"))

    def test_max(self):
        _, out = run("--junit", str(self.j), "--max", "1")
        self.assertIn("…（其餘 1 個測試未列出）", out)


if __name__ == "__main__":
    unittest.main()
