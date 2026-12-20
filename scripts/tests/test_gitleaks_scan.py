"""gitleaks_scan.py：區分發現疑似憑證與 gitleaks 執行錯誤（2026-12-20 磁碟滿誤報）。PATH 上放假 gitleaks。"""
import os
import shutil
import sys
import tempfile
import unittest
from unittest import mock

sys.path.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "py"))
import gitleaks_scan  # noqa: E402

FAKE = """#!/usr/bin/env bash
rep=; while [ $# -gt 0 ]; do [ "$1" = -r ] && rep=$2; shift; done
case "$MODE" in
  diskfull) : > "$rep"; echo 'FTL failed to write report error="write x: no space left on device"' >&2; exit 1 ;;
  noreport) echo "ERR something" >&2; echo "FTL fatal: bad repo" >&2; exit 1 ;;
  badjson)  echo '{not json' > "$rep"; exit 1 ;;
  silent)   : > "$rep"; exit 2 ;;
  found)    echo '[{"RuleID":"aws-key","File":"a.txt","Commit":"0123456789abcdef"},{"RuleID":"aws-key","File":"a.txt","Commit":"0123456789abcdef"}]' > "$rep"; echo "WRN leaks found: 2" >&2; exit 1 ;;
  clean)    echo '[]' > "$rep"; exit 0 ;;
esac
"""


class GitleaksScan(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.d)
        bindir = os.path.join(self.d, "bin")
        os.mkdir(bindir)
        p = os.path.join(bindir, "gitleaks")
        with open(p, "w") as f:
            f.write(FAKE)
        os.chmod(p, 0o755)
        self.rep, self.err = os.path.join(self.d, "r.json"), os.path.join(self.d, "r.err")
        self.path = bindir + os.pathsep + os.environ.get("PATH", "")

    def run_mode(self, mode):
        with mock.patch.dict(os.environ, {"PATH": self.path, "MODE": mode}):
            return gitleaks_scan.scan(self.rep, self.err, "main --not origin/main", self.d)

    def test_disk_full_empty_report_is_tool_error(self):
        rc, line = self.run_mode("diskfull")
        self.assertEqual(rc, 2)
        self.assertTrue(line.startswith("LEAKS ERROR FTL failed to write report"), line)
        self.assertIn("no space left on device", line)
        with open(self.err) as f:
            self.assertIn("no space left on device", f.read())

    def test_missing_report_uses_last_stderr_line(self):
        self.assertEqual(self.run_mode("noreport"), (2, "LEAKS ERROR FTL fatal: bad repo"))

    def test_invalid_json_is_tool_error(self):
        self.assertEqual(self.run_mode("badjson")[0], 2)

    def test_silent_failure_reports_exit_code(self):
        self.assertEqual(self.run_mode("silent"), (2, "LEAKS ERROR gitleaks exit 2，stderr 空白"))

    def test_findings(self):
        self.assertEqual(self.run_mode("found"), (4, "LEAKS FOUND aws-key a.txt@0123456"))

    def test_clean(self):
        self.assertEqual(self.run_mode("clean"), (0, "LEAKS OK"))

    def test_stale_report_not_reused(self):
        self.assertEqual(self.run_mode("found")[0], 4)
        self.assertEqual(self.run_mode("noreport")[0], 2)   # 上一輪的非空報告不得被當成這一輪的發現

    def test_gitleaks_not_runnable(self):
        with mock.patch.dict(os.environ, {"PATH": os.path.join(self.d, "none")}):
            rc, line = gitleaks_scan.scan(self.rep, self.err, "main", self.d)
        self.assertEqual(rc, 2)
        self.assertTrue(line.startswith("LEAKS ERROR 無法執行 gitleaks"), line)


if __name__ == "__main__":
    unittest.main()
