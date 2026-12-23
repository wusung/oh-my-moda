"""scripts/py/done_branches.py 的 unittest（Done 稽核 ④：正式版未發的 backport 分支不算殘留；2026-12-23）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import pathlib
import sys
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import done_repo  # noqa: E402
import done_branches as B  # noqa: E402

BRS = ["D-060-backport-v0.8.0", "D-060-backport-v0.9.0", "D-060-swe-20261448", "D-060-audit"]


class DoneBranches(done_repo.Repo):
    def test_unreleased_backport_kept(self):
        self.assertEqual(B.residual(self.ctx, BRS), ["D-060-swe-20261448", "D-060-audit"])

    def test_released_backport_is_residual(self):
        self.git("tag", "v0.8.0")
        self.git("tag", "v0.9.0-rc.1")   # rc 不算正式版
        self.assertEqual(B.residual(self.ctx, BRS), ["D-060-backport-v0.8.0", "D-060-swe-20261448", "D-060-audit"])

    def test_main_reads_stdin(self):
        self.git("tag", "v0.9.0")
        with mock.patch("sys.stdin", io.StringIO("\n".join(BRS) + "\n\n")), \
                contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(B.main(["--root", str(self.root)]), 0)
        self.assertEqual(out.getvalue().split(), ["D-060-backport-v0.9.0", "D-060-swe-20261448", "D-060-audit"])


if __name__ == "__main__":
    unittest.main()
