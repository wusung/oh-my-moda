"""scripts/py/release_args.py：release.sh 參數檢查（RELEASE-unknown-arg）。"""
import os
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.append(os.path.join(HERE, "..", "py"))   # 防 stdlib 遮蔽：只 append
import release_args  # noqa: E402

SCRIPT = os.path.join(HERE, "..", "py", "release_args.py")


class CheckTest(unittest.TestCase):
    def test_known(self):
        for a in ([], ["--dry-check"], ["--lines"], ["--promote-check"], ["--plan-picks"], ["--plan-picks", "0.2.0"],
                  ["--plan-picks", "v0.10.3"], ["--promote"], ["--promote", "--now"]):
            self.assertEqual(release_args.check(a)[0], release_args.OK, a)

    def test_help(self):
        for a in (["--help"], ["-h"]):
            self.assertEqual(release_args.check(a)[0], release_args.HELP, a)

    def test_unknown(self):
        for a in (["--xyz"], ["help"], ["--plan-picks", "foo"], ["--plan-picks", "0.2.0", "x"], ["--promote", "--xyz"],
                  ["--lines", "x"], ["--dry-check", "--now"], ["--now"], [""]):
            code, err = release_args.check(a)
            self.assertEqual(code, release_args.BAD, a)
            self.assertIn("RELEASE ERROR 不認得的參數", err)


class CliTest(unittest.TestCase):
    def run_cli(self, *a):
        return subprocess.run([sys.executable, "-I", SCRIPT, *a], capture_output=True, text=True, timeout=30)

    def test_ok_silent(self):
        p = self.run_cli("--lines")
        self.assertEqual((p.returncode, p.stdout, p.stderr), (0, "", ""))

    def test_help_stdout(self):
        p = self.run_cli("--help")
        self.assertEqual(p.returncode, 10)
        self.assertIn("用法：release.sh", p.stdout)

    def test_unknown_stderr(self):
        p = self.run_cli("--xyz")
        self.assertEqual(p.returncode, 2)
        self.assertEqual(p.stdout, "")
        self.assertIn("RELEASE ERROR 不認得的參數：--xyz", p.stderr)


if __name__ == "__main__":
    unittest.main()
