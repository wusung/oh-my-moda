"""D-447-drive：合併檢查名額持有者通過後立即送合併（三項後續修法）。

1. pr_pump.py：持有者一判 PR APPROVED 就立即送合併指令，不等整輪。
2. pr_pump.py / pump.sh：合併指令排在同一 pane 推送清單最前面（每輪每 pane 只收一則）。
3. pr_merge.py：release_slot 在 --status 與唯讀模式下不得呼叫（conflict、暫緩兩處）。

gh、herdr、CI 一律用替身，不呼叫真實 GitHub 寫入；本機不跑 cargo。
執行：python3 -I -m unittest scripts.tests.test_d447_drive
"""
import contextlib
import io
import json
import pathlib
import sys
import time
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import test_task_merge as TM  # noqa: E402  取得 Repo 環境與 fake gh / ci-result stub

import pr_lib as L  # noqa: E402
import pr_merge  # noqa: E402
import pr_pump  # noqa: E402
import merge_check  # noqa: E402


class PumpDrive(TM.TaskMerge):
    """以 pr_pump.scan 驗證項目 1、2。TM.TaskMerge 已建 repo、分支 SA-60-swe-1、head self.h。"""

    def scan(self, rows):
        self.ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        (self.ctx.pump_dir / "prq-scan.started").touch()
        pr_pump.results_path(self.ctx).write_text(
            "".join("\t".join(r) + "\n" for r in rows), encoding="utf-8")
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            pr_pump.scan(self.ctx, "")
        return [x.split("\t") for x in buf.getvalue().splitlines()]

    def test_approved_holder_sends_merge_immediately(self):
        """項目 1：持有者 (#61) PR APPROVED → scan 立即輸出 platform 合併指令，不等整輪。"""
        rows = [("61", "SA-61-swe-1", self.h, "PR APPROVED #61", "")]
        out = self.scan(rows)
        self.assertEqual(len(out), 1, out)
        k, c, p, m = out[0]
        self.assertTrue(k.startswith("pr-merge-batch-") and len(k) == len("pr-merge-batch-") + 12, k)
        self.assertEqual((c, p), ("600", L.PLAT_PANE), (c, p))
        self.assertIn(f"PR #61（head {self.h[:12]}）", m, m)
        self.assertIn(f"pr-merge.sh SA-61-swe-1", m, m)

    def test_merge_command_first_in_push_list(self):
        """項目 2：同一 pane（platform）多則訊息時，合併指令排在推送清單最前面。"""
        h2 = "b" * 40
        rows = [
            ("62", "SA-62-swe-1", h2, "PR FAIL gh pr merge #62：x（暫時性，可重跑）", ""),
            ("61", "SA-61-swe-1", self.h, "PR APPROVED #61", ""),
        ]
        out = self.scan(rows)
        self.assertGreaterEqual(len(out), 2, out)
        # 合併指令（merge_push）必在最前，platform pane 收到的第一個即為合併
        k0, c0, p0, m0 = out[0]
        self.assertTrue(k0.startswith("pr-merge-batch-") and len(k0) == len("pr-merge-batch-") + 12, k0)
        self.assertEqual(p0, L.PLAT_PANE, p0)
        self.assertIn("PR #61", m0, m0)
        # platform pane 尚有一則 platform-taskfail，且出在合併指令之後
        plat = [x for x in out if x[2] == L.PLAT_PANE]
        self.assertEqual(plat[0][0], k0, "平台 pane 第一則必須是合併指令")
        self.assertTrue(any(x[0].startswith("platform-taskfail-62-") for x in plat), out)


class StatusDrive(TM.TaskMerge):
    """以 pr_merge.Merge(mode="status") 驗證項目 3：release_slot 不得在唯讀模式呼叫。"""

    def setUp(self):
        super().setUp()
        # 預設 mergeable 為 MERGEABLE；測試各自覆寫
        self.pr["mergeable"] = "MERGEABLE"
        self.ctx.pump_dir.mkdir(parents=True, exist_ok=True)

    def _write_holder_record(self):
        """為 #60 寫入一個 pass 持有者紀錄；release_slot 被呼叫會刪除它。"""
        rec = {"head": "e" * 40, "main": "d" * 40, "result": "pass",
               "at": time.time(), "passed_at": time.time()}
        p = self.ctx.pump_dir / f"merge-check-60-{'e' * 12}-{'d' * 12}"
        p.write_text(json.dumps(rec), encoding="utf-8")
        return p

    def test_release_slot_not_called_in_status_conflict(self):
        """項目 3：--status 下 conflict 路徑不得呼叫 release_slot、不刪狀態檔。"""
        self.pr["mergeable"] = "CONFLICTING"
        p = self._write_holder_record()
        with mock.patch.object(merge_check, "release_slot", return_value=True) as m:
            last = self.run_merge("status")
        self.assertTrue(last.startswith("PR WAIT #60"), last)
        self.assertIn("conflict", last)
        m.assert_not_called()
        self.assertTrue(p.exists(), "--status 不得刪除 merge-check 狀態檔")

    def test_release_slot_not_called_in_status_hold(self):
        """項目 3：--status 下暫緩合併路徑不得呼叫 release_slot、不刪狀態檔。"""
        self.pr["mergeable"] = "MERGEABLE"
        self.verdict("PASS")   # 只有 review PASS 才會進到暫緩合併檢查（task_flow 行 579）
        p = self._write_holder_record()
        with mock.patch.object(L, "merge_hold", return_value="等 backport（PM 裁決）"), \
             mock.patch.object(merge_check, "release_slot", return_value=True) as m:
            last = self.run_merge("status")
        self.assertIn("暫緩合併", last, last)
        m.assert_not_called()
        self.assertTrue(p.exists(), "--status 不得刪除 merge-check 狀態檔")


if __name__ == "__main__":
    unittest.main()
