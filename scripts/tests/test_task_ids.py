"""task_ids.py：Task ID 文法正本（2026-12-20 RELEASE-sha-include-silent）。"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "py", "task_ids.py")
REAL_BACKLOG = os.path.join(HERE, "..", "..", "oh-my-moda", "docs", "requirements", "backlog.md")
sys.path.append(os.path.join(HERE, "..", "py"))
import task_ids as T  # noqa: E402

BACKLOG = """# Backlog

| ID | 標題 | 類型 | 狀態 |
|----|------|------|------|
| SA-089 | x | internal | Done |
| SA-060 | x | internal | Done |
| SA-060-swe-ommd-verify-fail | x | internal | Done |
| MAIN-CI-fail-cd682be20296 | deny.toml | internal | Done |
| OMMD-UTF8-ERROR | grep | internal | Done |
| SA-212-v0.6.0-revert-conflict | x | internal | Done |
| D-062 | 載具 | internal | Pending |
| README | 非 ID | - | - |
| Process Change | 非 ID | - | - |
"""


class Base(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.d = tempfile.mkdtemp(prefix="taskids-")
        cls.bl = os.path.join(cls.d, "backlog.md")
        with open(cls.bl, "w", encoding="utf-8") as fh:
            fh.write(BACKLOG)
        cls.ids = T.backlog_ids(cls.bl)

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.d, ignore_errors=True)

    def cli(self, *args, stdin=""):
        return subprocess.run([sys.executable, "-I", SCRIPT, *args], input=stdin, capture_output=True, text=True, timeout=30)


class TestBacklog(Base):
    def test_first_column_ids_only_grammar(self):
        self.assertEqual(self.ids, {"SA-089", "SA-060", "SA-060-swe-ommd-verify-fail", "MAIN-CI-fail-cd682be20296",
                                    "OMMD-UTF8-ERROR", "SA-212-v0.6.0-revert-conflict", "D-062"})

    def test_missing_backlog_legacy_only(self):
        self.assertEqual(T.backlog_ids(os.path.join(self.d, "none.md")), set())
        r = self.cli("pcre", os.path.join(self.d, "none.md"))
        self.assertEqual(r.stdout.strip(), r"\b[A-Z]+-[0-9]+[a-z]?\b")

    @unittest.skipUnless(os.path.exists(REAL_BACKLOG), "沒有 repo backlog")
    def test_real_backlog_ids_all_match_grammar_and_include_auto_ids(self):
        ids = T.backlog_ids(REAL_BACKLOG)
        self.assertIn("MAIN-CI-fail-cd682be20296", ids)
        self.assertIn("OMMD-UTF8-ERROR", ids)
        self.assertTrue(all(T.RE_ID.match(i) for i in ids))
        # 舊格式的 ID 一個都不少（舊 backlog_ids 的 grep 結果 ⊆ 新結果）
        with open(REAL_BACKLOG, encoding="utf-8", errors="replace") as fh:
            old = set(re.findall(r"(?m)^\|\s*([A-Z]+-[0-9]+[a-z]?)(?=\s*\|)", fh.read()))
        self.assertLessEqual(old, ids)


class TestExtract(Base):
    def test_longest_backlog_prefix_not_blind_grammar(self):
        cases = {
            "SA-089-swe-20261928 做完": ["SA-089"],
            "RELEASE-fail-v0.8.0-rc.1-triage": [],
            "Merge pull request #460 from wusung/MAIN-CI-fail-cd682be20296-swe-20261923": ["MAIN-CI-fail-cd682be20296"],
            "OMMD-UTF8-ERROR: grep": ["OMMD-UTF8-ERROR"],
            "SA-060-swe-ommd-verify-fail-swe-20261851": ["SA-060-swe-ommd-verify-fail"],
            "SA-060-swe-other": ["SA-060"],
            "**納入：** D-062@0.8.0 OMMD-UTF8-ERROR@0.8.0 79276fb91d32@0.8.0": ["D-062", "OMMD-UTF8-ERROR"],
            "SA-212-v0.6.0-revert-conflict。SA-212": ["SA-212-v0.6.0-revert-conflict", "SA-212"],
            "SA-001a SA-001ab SA-001_x xSA-002": ["SA-001a"],
            "OMMD-UTF8-ERRORS": [],
        }
        for text, want in cases.items():
            with self.subTest(text=text):
                self.assertEqual(T.extract(text, self.ids), want)

    def test_pcre_same_as_python(self):
        """bash 端 grep -oP "$TASK_RE" 與 Python extract 結果相同（同一個產生函式）。"""
        if not shutil.which("grep"):
            self.skipTest("沒有 grep")
        pat = self.cli("pcre", self.bl).stdout.strip()
        text = "\n".join(["SA-089-swe-20261928", "x MAIN-CI-fail-cd682be20296-swe-1 OMMD-UTF8-ERROR@0.8.0",
                          "SA-060-swe-ommd-verify-fail-swe-2 SA-212-v0.6.0-revert-conflict SA-001a SA-001ab"])
        r = subprocess.run(["grep", "-oP", pat], input=text, capture_output=True, text=True)
        if r.returncode == 2:
            self.skipTest("grep 不支援 -P")
        self.assertEqual(r.stdout.split(), T.extract(text, self.ids))

    def test_resolve(self):
        self.assertEqual(T.resolve("OMMD-UTF8-ERROR", self.ids), "OMMD-UTF8-ERROR")
        self.assertEqual(T.resolve("SA-090-redo", self.ids), "SA-090")
        self.assertEqual(T.resolve("SA-060-swe-ommd-verify-fail-x", self.ids), "SA-060-swe-ommd-verify-fail")
        self.assertEqual(T.resolve("QA-ACCEPTANCE-BATCH", self.ids), "")


class TestCli(Base):
    def test_backlog_and_member(self):
        self.assertIn("OMMD-UTF8-ERROR", self.cli("backlog", self.bl).stdout.split())
        r = self.cli("member", self.bl, stdin="OMMD-UTF8-ERROR\nSA-089-swe-1\nSA-089\nZZ-1\n")
        self.assertEqual(r.stdout.split(), ["OMMD-UTF8-ERROR", "SA-089"])

    def test_check_plan_ids(self):
        self.assertEqual(self.cli("check", self.bl, "OMMD-UTF8-ERROR", "MAIN-CI-fail-cd682be20296").returncode, 0)
        r = self.cli("check", self.bl, "SA-089-swe-20261928")
        self.assertEqual((r.returncode, r.stdout.strip()), (1, "PLAN FAIL SA-089-swe-20261928 不在 backlog"))
        r = self.cli("check", self.bl, "79276fb91d32")
        self.assertEqual((r.returncode, r.stdout.strip()), (1, "PLAN FAIL TaskID 格式不符：79276fb91d32"))

    def test_backport_key_and_branch(self):
        self.assertEqual(self.cli("key", self.bl, "OMMD-UTF8-ERROR").returncode, 0)
        self.assertEqual(self.cli("key", self.bl, "ZT-901").returncode, 0)        # 舊格式照舊只驗形狀
        self.assertEqual(self.cli("key", self.bl, "RELEASE-fail-v0").returncode, 1)
        r = self.cli("backport-branch", self.bl, "OMMD-UTF8-ERROR-backport-v0.8.0")
        self.assertEqual((r.returncode, r.stdout.strip()), (0, "OMMD-UTF8-ERROR 0.8.0"))
        r = self.cli("backport-branch", self.bl, "79276fb91d32-backport-v0.8.0")
        self.assertEqual(r.stdout.strip(), "79276fb91d32 0.8.0")
        self.assertEqual(self.cli("backport-branch", self.bl, "SA-089-swe-1-backport-v0.8.0").returncode, 1)
        self.assertEqual(self.cli("backport-branch", self.bl, "OMMD-UTF8-ERROR-backport-0.8.0").returncode, 1)


if __name__ == "__main__":
    unittest.main()
