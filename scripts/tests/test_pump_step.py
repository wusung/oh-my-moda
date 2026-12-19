"""推進器單輪診斷行（scripts/py/pump_step.py；coordinator-watch.sh pump_once 呼叫）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import io
import pathlib
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pump_step as P  # noqa: E402

PUMP = """#!/usr/bin/env bash
# 第 5 層：事實驅動推進器
#   0 main   ：說明（縮排的總覽不算標題）
set -u
# 0 本機 main 同步
python3 -I main_sync.py
# 2 swe-N（dev-N）
tabs=$(herdr tab list)
  # 2026-12-08：日期開頭的註解不算規則標題
  x=1
# 10b-pr coordinator 的 pr/* PR
while read -r a; do push "$a"; done < <(python3 -I pr_pump.py scan)
  # 1b 正式版（縮排的子規則標題）
  r=$(release.sh --promote)
# 規則 11：交接單自動 commit
git commit -q
"""


class PumpStepTest(unittest.TestCase):
    def setUp(self):
        self.d = pathlib.Path(tempfile.mkdtemp())
        self.pump = self.d / "pump.sh"
        self.pump.write_text(PUMP, encoding="utf-8")
        self.step = self.d / "round-step"
        self.lines = PUMP.splitlines()

    def put(self, ln, ts=1000):
        self.step.write_text(f"{ln} {ts}\n", encoding="utf-8")

    def rep(self, rc, secs=10, mx=1200, slow=300, now=1100):
        return P.report(rc, secs, mx, slow, str(self.step), str(self.pump), now=now)

    def test_rule_of_headers(self):
        self.assertEqual(P.rule_of(self.lines, 1), "?")         # 第一個標題之前
        self.assertEqual(P.rule_of(self.lines, 6), "0")
        self.assertEqual(P.rule_of(self.lines, 10), "2")        # 日期註解不算標題
        self.assertEqual(P.rule_of(self.lines, 12), "10b-pr")
        self.assertEqual(P.rule_of(self.lines, 14), "1b")
        self.assertEqual(P.rule_of(self.lines, 16), "11")       # 「# 規則 11：」

    def test_overview_comment_counts_only_when_matching(self):
        # 檔頭總覽「#   0 main   ：」也符合標題格式 → 第 4 行歸 0（可接受：總覽在所有規則之前，只影響 push 等定義區）
        self.assertEqual(P.rule_of(self.lines, 4), "0")

    def test_timeout_reports_rule_line_age_code(self):
        self.put(12, ts=1000)
        for rc in (124, 137):
            self.assertEqual(self.rep(rc, now=1700),
                             "pump 逾時（1200s 強制結束）：停在 規則 10b-pr（pump.sh:12，700s 前："
                             "while read -r a; do push \"$a\"; done < <(python3 -I pr_pump.p）")

    def test_failure_keeps_old_wording(self):
        self.put(6)
        self.assertEqual(self.rep(3), "pump 執行失敗（exit 3）")
        self.assertEqual(self.rep(1, secs=999), "pump 執行失敗（exit 1）")

    def test_ok_fast_is_silent_slow_reports(self):
        self.put(16, ts=1090)
        self.assertEqual(self.rep(0, secs=299), "")
        self.assertEqual(self.rep(0, secs=300, now=1100), "pump 本輪 300s（慢，最後步驟 規則 11（pump.sh:16，10s 前：git commit -q））")

    def test_missing_or_bad_step_file(self):
        self.assertEqual(self.rep(124), "pump 逾時（1200s 強制結束）：停在 未知（沒有 round-step）")
        self.step.write_text("garbage\n", encoding="utf-8")
        self.assertIn("未知（沒有 round-step）", self.rep(0, secs=500))

    def test_line_out_of_range(self):
        self.put(999)
        self.assertIn("pump.sh:999", self.rep(124))

    def test_main_prints_and_exits_zero(self):
        self.put(6, ts=0)
        buf = io.StringIO()
        with redirect_stdout(buf):
            rc = P.main(["--rc", "124", "--secs", "5", "--max", "60", "--step-file", str(self.step), "--pump", str(self.pump)])
        self.assertEqual(rc, 0)
        self.assertTrue(buf.getvalue().startswith("pump 逾時（60s 強制結束）：停在 規則 0（pump.sh:6，"))
        buf = io.StringIO()
        with redirect_stdout(buf):
            self.assertEqual(P.main(["--rc", "0", "--secs", "5", "--max", "60", "--step-file", str(self.step), "--pump", str(self.pump)]), 0)
        self.assertEqual(buf.getvalue(), "")

    def test_real_pump_sh_rules_resolve(self):
        """真 pump.sh：規則 6 的迴圈與規則 11 的 commit 行都對得到規則編號（DEBUG trap 行號 → 規則）。"""
        real = (SCRIPTS / "pump.sh").read_text(encoding="utf-8").splitlines()
        loop = next(i for i, s in enumerate(real, 1) if "qa_gate.py\" --root \"$ROOT\" order $dep_ids" in s)
        commit = next(i for i, s in enumerate(real, 1) if "handoff: 自動提交" in s)
        self.assertEqual(P.rule_of(real, loop), "6")
        self.assertEqual(P.rule_of(real, commit), "11")
        self.assertTrue(any(s.startswith("trap ") and "round-step" in s and s.rstrip().split("#")[0].strip().endswith("DEBUG")
                            for s in real))


if __name__ == "__main__":
    unittest.main()
