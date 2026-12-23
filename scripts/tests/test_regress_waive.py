#!/usr/bin/env -S python3 -I
"""regress_waive.py（非產品回歸／已知產品退步登錄）：暫存 git repo，不碰真 repo。"""
import importlib.util
import io
import os
import subprocess
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

PY = Path(__file__).resolve().parents[1] / "py"


def load(name):
    spec = importlib.util.spec_from_file_location(name, PY / f"{name}.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


W = load("regress_waive")
BOOT = "oh-my-moda/docs/bootstrap"
ENV = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@x", "GIT_COMMITTER_NAME": "t",
       "GIT_COMMITTER_EMAIL": "t@x", "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1"}


class Repo(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        envp = mock.patch.dict(os.environ, ENV)   # 受測模組的 git 也用暫存身分、不讀使用者 gitconfig
        envp.start()
        self.addCleanup(envp.stop)
        self.r = Path(self.td.name)
        self.g("init", "-q", "-b", "main")
        self.commit("handoff/REGRESS-x-triage.md", "x\n")

    def tearDown(self):
        self.td.cleanup()

    def g(self, *a):
        return subprocess.run(["git", "-C", str(self.r), *a], capture_output=True, text=True, env=ENV, check=True).stdout

    def commit(self, rel, text):
        p = self.r / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
        self.g("add", "--", rel)
        self.g("commit", "-q", "-m", rel, "--", rel)
        return self.g("rev-parse", "HEAD").strip()

    def report(self, h, rows, last):
        body = "# 驗收回歸 x\n\n| Task | 結果 |\n|---|---|\n" + "".join(f"| {i} | {r} | 1 | 0 | 0 | 1s | a |\n" for i, r in rows)
        return self.commit(f"{BOOT}/regress-{h}.md", body + f"\n{last}\n")

    def run_main(self, mod, *a):
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = mod.main(["--root", str(self.r), *a])
        return rc, buf.getvalue().strip()


class Waive(Repo):
    def setUp(self):
        super().setUp()
        full = self.commit("code", "c\n")
        self.g("tag", "v0.8.0-rc.18", full)
        self.h = full[:9]
        self.report(self.h, [("SA-095", "FAIL"), ("D-1", "FAIL")], "REGRESS FAIL 2（新出現：SA-095 D-1 ）")

    def add(self, item="SA-095", rc="v0.8.0-rc.18", ho="handoff/REGRESS-x-triage.md", reason="#3 依賴真實模型|時好時壞", extra=()):
        return self.run_main(W, "add", rc, item, reason, ho, "--by", "rel-triage", *extra)

    def test_add_commits_one_row_and_verdict_subtracts(self):
        rc, out = self.add()
        self.assertEqual((rc, out), (0, "WAIVE OK v0.8.0-rc.18 SA-095 非產品回歸"))
        self.assertEqual(self.g("log", "-1", "--format=%s"), "regress-waive: v0.8.0-rc.18 SA-095 非產品回歸（REGRESS-x-triage.md）\n")
        self.assertEqual(self.g("status", "--porcelain"), "")
        text = (self.r / W.WAIVERS).read_text()
        self.assertIn("| v0.8.0-rc.18 | SA-095 |", text)
        self.assertIn("依賴真實模型／時好時壞", text)   # 「|」不得破壞表格
        _, v = self.run_main(W, "verdict", "v0.8.0-rc.18", "REGRESS FAIL 2（新出現：SA-095 D-1 ）")
        self.assertEqual(v, "REGRESS FAIL 2（已登錄非產品回歸：SA-095（#3）；新出現：D-1 ）")
        self.assertFalse(v.endswith("新出現：無）"))   # 其餘照擋
        self.assertEqual(self.add("D-1"), (0, "WAIVE OK v0.8.0-rc.18 D-1 非產品回歸"))
        _, v = self.run_main(W, "verdict", "v0.8.0-rc.18", "REGRESS FAIL 2（新出現：SA-095 D-1 ）")
        self.assertTrue(v.endswith("新出現：無）"), v)   # 全部扣完 → release.sh 放行
        self.assertEqual(self.add(), (0, "WAIVE SKIP v0.8.0-rc.18 SA-095 已登錄"))

    def test_verdict_requires_same_rc_and_unchanged_otherwise(self):
        self.add()
        line = "REGRESS FAIL 2（新出現：SA-095 D-1 ）"
        self.assertEqual(self.run_main(W, "verdict", "v0.8.0-rc.19", line)[1], line)   # 別的 rc 不扣
        hg = "REGRESS FAIL 2（新出現：SA-095 ） HOME-GUARD 中止於 SA-095，其餘腳本未跑"
        self.assertEqual(self.run_main(W, "verdict", "v0.8.0-rc.18", hg)[1], hg)   # HOME-GUARD 一律照擋
        self.assertEqual(self.run_main(W, "verdict", "v0.8.0-rc.18", "REGRESS PASS")[1], "REGRESS PASS")

    def test_add_rejects(self):
        self.assertTrue(self.add("D-9")[1].startswith("WAIVE FAIL D-9 不在"))           # 不是該 rc 的新失敗
        self.assertTrue(self.add(rc="v0.8.0-rc.99")[1].startswith("WAIVE FAIL v0.8.0-rc.99 沒有 tag"))
        self.assertTrue(self.add(ho="handoff/none.md")[1].startswith("WAIVE FAIL 交接單不存在"))
        self.assertTrue(self.add(reason="  ")[1].startswith("WAIVE FAIL 理由不得為空"))
        self.assertTrue(self.add(reason="依賴真實模型")[1].startswith("WAIVE FAIL 理由須寫失敗條號"))   # 缺條號
        self.assertTrue(self.add(reason="#3 x", extra=("--defect", "D-185"))[1].startswith("WAIVE FAIL 非產品回歸不帶 --defect"))
        self.assertTrue(self.add(reason="#3 x", extra=("--kind", "flaky"))[1].startswith("WAIVE FAIL --kind 只能是"))
        self.assertTrue(self.add(item="a b")[1].startswith("WAIVE FAIL 項目格式不符"))
        self.g("checkout", "-q", "-b", "other")
        self.assertTrue(self.add()[1].startswith("WAIVE FAIL"), "非 main 分支不寫")
        self.assertFalse((self.r / W.WAIVERS).exists())

    def test_waiver_only_counts_on_main(self):
        self.g("checkout", "-q", "-b", "side")
        self.commit(W.WAIVERS, "| v0.8.0-rc.18 | SA-095 | t | x | h | r |\n")
        self.g("checkout", "-q", "main")
        line = "REGRESS FAIL 2（新出現：SA-095 ）"
        self.assertEqual(self.run_main(W, "verdict", "v0.8.0-rc.18", line)[1], line)


class Known(Repo):
    """已知產品退步（rel-triage 2026-12-23 10:17：v0.10.0-rc.6 D-020 #1a → D-185）。"""
    def setUp(self):
        super().setUp()
        self.commit(W.BACKLOG, "| ID | Source |\n|----|--------|\n| D-185 | defect | 輸入列非 UTF-8 |\n| D-1850x | x |\n")
        full = self.commit("code", "c\n")
        self.g("tag", "v0.10.0-rc.6", full)
        self.report(full[:9], [("D-020", "FAIL"), ("SA-095", "FAIL")], "REGRESS FAIL 2（新出現：D-020 SA-095 ）")
        self.line = "REGRESS FAIL 2（新出現：D-020 SA-095 ）"

    def known(self, item="D-020", defect="D-185", reason="#1a 已知產品退步，D-185，修正歸 v0.11.0"):
        ex = ("--kind", "known-regression") + (("--defect", defect) if defect is not None else ())
        return self.run_main(W, "add", "v0.10.0-rc.6", item, reason, "handoff/REGRESS-x-triage.md", "--by", "rel-triage", *ex)

    def test_known_regression_add_verdict_and_note(self):
        self.assertEqual(self.known(), (0, "WAIVE OK v0.10.0-rc.6 D-020 已知產品退步→D-185"))
        self.assertEqual(self.g("log", "-1", "--format=%s"), "regress-waive: v0.10.0-rc.6 D-020 已知產品退步→D-185（REGRESS-x-triage.md）\n")
        text = (self.r / W.WAIVERS).read_text()
        self.assertTrue(text.startswith(W.TITLE))
        self.assertIn("| 已知產品退步 | D-185 |", text)
        self.assertEqual(self.run_main(W, "verdict", "v0.10.0-rc.6", self.line)[1],
                         "REGRESS FAIL 2（已知產品退步：D-020（#1a）→D-185；新出現：SA-095 ）")
        self.run_main(W, "add", "v0.10.0-rc.6", "SA-095", "#2 逾時", "handoff/REGRESS-x-triage.md")
        v = self.run_main(W, "verdict", "v0.10.0-rc.6", self.line)[1]
        self.assertEqual(v, "REGRESS FAIL 2（已登錄非產品回歸：SA-095（#2）；已知產品退步：D-020（#1a）→D-185；新出現：無）")
        self.assertEqual(self.run_main(W, "note", "v0.10.0-rc.6", self.line)[1],
                         "新失敗 2 項皆已登錄扣除（非產品回歸：SA-095（#2）；已知產品退步：D-020（#1a）→D-185）")
        self.assertEqual(self.run_main(W, "note", "v0.10.0-rc.6", "REGRESS PASS abc")[1], "沒有新失敗")
        self.assertEqual(self.run_main(W, "list", "v0.10.0-rc.6")[1].splitlines()[0],
                         "WAIVER v0.10.0-rc.6 D-020 已知產品退步→D-185 handoff/REGRESS-x-triage.md #1a 已知產品退步，D-185，修正歸 v0.11.0")

    def test_known_regression_rejects(self):
        self.assertTrue(self.known(defect=None)[1].startswith("WAIVE FAIL 已知產品退步須以 --defect"))
        self.assertTrue(self.known(defect="SA-1")[1].startswith("WAIVE FAIL 已知產品退步須以 --defect"))
        self.assertTrue(self.known(defect="D-999")[1].startswith("WAIVE FAIL main 的 oh-my-moda/docs/requirements/backlog.md 沒有 D-999"))
        self.assertTrue(self.known(defect="D-18")[1].startswith("WAIVE FAIL main 的"))   # 前綴不算
        self.assertTrue(self.known(reason="已知產品退步")[1].startswith("WAIVE FAIL 理由須寫失敗條號"))
        self.assertFalse((self.r / W.WAIVERS).exists())

    def test_legacy_six_column_rows_are_non_product_and_header_upgraded(self):
        old = W.OLD_TITLE + "\n說明\n\n" + W.OLD_COLS + "| v0.10.0-rc.6 | SA-095 | t | x | handoff/h.md | 逾時 |\n"
        self.commit(W.WAIVERS, old)
        self.assertEqual(self.run_main(W, "verdict", "v0.10.0-rc.6", self.line)[1],
                         "REGRESS FAIL 2（已登錄非產品回歸：SA-095；新出現：D-020 ）")   # 舊列無條號照列
        self.assertEqual(self.known()[0], 0)
        text = (self.r / W.WAIVERS).read_text()
        self.assertTrue(text.startswith(W.TITLE) and W.COLS in text and W.OLD_COLS not in text)
        self.assertIn("| v0.10.0-rc.6 | SA-095 | t | x | handoff/h.md | 逾時 |\n", text)   # 舊資料列不改
        self.assertTrue(self.run_main(W, "verdict", "v0.10.0-rc.6", self.line)[1].endswith("新出現：無）"))

    def test_letter_prefixed_condition(self):
        """字母開頭的條號（D-057 的 #e1，rel-triage 2026-12-23）可登錄並印在明細；單獨 # 或 #e 不算。"""
        self.assertEqual(self.known(reason="#e1 已知產品退步，D-185")[0], 0)
        self.assertEqual(W.RE_COND.findall("#e1 與 #1a、#2"), ["#e1", "#1a", "#2"])
        self.assertEqual(W.RE_COND.findall("# 或 #e 或 #ab"), [])


if __name__ == "__main__":
    unittest.main()
