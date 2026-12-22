#!/usr/bin/env -S python3 -I
"""scripts/py/ommd_version.py：兩種 --version 格式都解析、版號完全相等、其他一律不符；CLI parse／check。"""
import importlib.util
import subprocess
import sys
import unittest
from pathlib import Path

ME = Path(__file__).resolve().parents[1] / "py" / "ommd_version.py"
_spec = importlib.util.spec_from_file_location("ommd_version", ME)
V = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(V)


def cli(*args, stdin=""):
    return subprocess.run([sys.executable, "-I", str(ME), *args], input=stdin, capture_output=True, text=True,
                          timeout=30, check=False)


class Parse(unittest.TestCase):
    def test_both_formats(self):
        for text, ver in (("oh-my-moda-cli 0.8.0-rc.16", "0.8.0-rc.16"), ("oh-my-moda-cli 0.10.0\n", "0.10.0"),
                          ("0.11.0-rc.1 (oh my jet)", "0.11.0-rc.1"), ("0.11.0 (oh my jet)\n", "0.11.0"),
                          ("1.2.3-beta.1 (oh my jet)", "1.2.3-beta.1")):
            with self.subTest(text=text):
                self.assertEqual(V.parse(text), ver)

    def test_rejects_everything_else(self):
        for text in ("", "\n", "0.11.0", "oh-my-moda-cli", "oh-my-moda-cli  0.8.0", " oh-my-moda-cli 0.8.0",
                     "oh-my-moda-cli 0.8.0 ", "oh-my-moda-cli 0.8.0 (oh my jet)", "other-cli 0.8.0",
                     "0.11.0 (oh my jet) ", "0.11.0  (oh my jet)", "0.11.0 (Claude Code)", "0.11.0 (oh my jet",
                     "v0.11.0 (oh my jet)", "x0.11.0 (oh my jet)", "0.11 (oh my jet)", "01.2.3 (oh my jet)",
                     "0.11.0 (oh my jet)\nextra", "0.11.0 (oh my jet)\n\n", "oh-my-moda-cli 0.8.0\r\n", None):
            with self.subTest(text=text):
                self.assertIsNone(V.parse(text))

    def test_matches_exact(self):
        self.assertTrue(V.matches("0.11.0-rc.1 (oh my jet)", "0.11.0-rc.1"))
        self.assertTrue(V.matches("oh-my-moda-cli 0.8.0-rc.16", "0.8.0-rc.16"))
        for text, ver in (("0.11.0-rc.2 (oh my jet)", "0.11.0-rc.1"), ("0.11.0-rc.10 (oh my jet)", "0.11.0-rc.1"),
                          ("0.11.0 (oh my jet)", "0.11.0-rc.1"), ("oh-my-moda-cli 0.8.0-rc.16", "0.8.0-rc.1"),
                          ("oh-my-moda-cli 0.8.0", "0.8.0-rc.16"), ("0.11.0 (oh my jet)", ""),
                          ("0.11.0 (oh my jet)", "0.11.0 (oh my jet)")):
            with self.subTest(text=text, ver=ver):
                self.assertFalse(V.matches(text, ver))

    def test_like_and_expected(self):
        self.assertEqual(V.like("0.11.0-rc.1 (oh my jet)", "0.11.0"), "0.11.0 (oh my jet)")
        self.assertEqual(V.like("oh-my-moda-cli 0.10.0-rc.1", "0.10.0"), "oh-my-moda-cli 0.10.0")
        self.assertIsNone(V.like("weird", "0.10.0"))
        self.assertIsNone(V.like("", "0.10.0"))
        self.assertEqual(V.expected("0.11.0"), "「oh-my-moda-cli 0.11.0」或「0.11.0 (oh my jet)」")


class Cli(unittest.TestCase):
    def test_parse(self):
        r = cli("parse", stdin="0.11.0-rc.1 (oh my jet)\n")
        self.assertEqual((r.returncode, r.stdout), (0, "0.11.0-rc.1\n"))
        r = cli("parse", stdin="oh-my-moda-cli 0.8.0-rc.16\n")
        self.assertEqual((r.returncode, r.stdout), (0, "0.8.0-rc.16\n"))
        r = cli("parse", stdin="(oh my jet) 0.11.0\n")
        self.assertEqual((r.returncode, r.stdout), (1, ""))

    def test_check(self):
        self.assertEqual(cli("check", "0.11.0-rc.1", stdin="0.11.0-rc.1 (oh my jet)").returncode, 0)
        self.assertEqual(cli("check", "0.8.0-rc.16", stdin="oh-my-moda-cli 0.8.0-rc.16\n").returncode, 0)
        for stdin, ver in (("0.11.0-rc.2 (oh my jet)", "0.11.0-rc.1"), ("oh-my-moda-cli 0.8.0-rc.16", "0.8.0-rc.1"),
                           ("garbage", "0.8.0"), ("", "0.8.0")):
            with self.subTest(stdin=stdin):
                r = cli("check", ver, stdin=stdin)
                self.assertEqual((r.returncode, r.stdout), (1, ""))

    def test_usage(self):
        for args in ((), ("check",), ("parse", "x"), ("nope",)):
            with self.subTest(args=args):
                self.assertEqual(cli(*args).returncode, 2)


if __name__ == "__main__":
    unittest.main()
