"""scripts/py/disk_gc.py 的 unittest（推進器規則 16 (c)：wt-cleanup 定期／磁碟壓力觸發＋磁碟將滿上報；2026-12-18 根檔案系統滿 100%）。
shutil.disk_usage、subprocess.run 以 mock 取代；不執行真的 wt-cleanup.sh。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import collections
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import disk_gc as D  # noqa: E402
import pr_lib as L  # noqa: E402

DU = collections.namedtuple("DU", "total used free")
G = 1024 ** 3
H = 3600


def du_of(pct):
    return DU(1000 * G, pct * 10 * G, (100 - pct) * 10 * G)


class DiskGc(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.root, self.wt = t / "repo", t / "repo-wt"
        (self.root / "scripts").mkdir(parents=True)
        self.wt.mkdir()
        self.ctx = L.Ctx(self.root)
        self.env = mock.patch.dict(os.environ, {"WT_CLEANUP_DIR": str(self.wt)})
        self.env.start()
        for k in ("WT_CLEAN_EVERY", "DISK_CLEAN_PCT", "DISK_ALERT_PCT", "DISK_ALERT_EVERY"):
            os.environ.pop(k, None)
        self.calls = []

    def tearDown(self):
        self.env.stop()
        self.tmp.cleanup()

    def fake_run(self, out="WT-CLEANUP DONE merged=1 stale=2 freed=30GB"):
        def run(cmd, **kw):
            self.calls.append(cmd)
            if cmd[0] == "du":
                n = {"a": 5, "b": 50, "c": 20}.get(pathlib.Path(cmd[-1]).parents[1].name, 1)
                return subprocess.CompletedProcess(cmd, 0, f"{n * G}\t{cmd[-1]}\n", "")
            if cmd[0] == sys.executable and cmd[2].endswith("sandbox_gc.py"):
                return subprocess.CompletedProcess(cmd, 0, "DEL x\nSANDBOX-GC DONE removed=3 skipped=0 freed=12.5G mode=pressure\n", "")
            return subprocess.CompletedProcess(cmd, 0, f"MERGED x\n{out}\n", "")
        return run

    def pump(self, pcts, deleted=0, now=None, **env):
        """pcts：依序回傳的磁碟用量（清理前、target-gc 後、sandbox-gc 後、wt-cleanup 後；不足時重複最後一個）。→ (ran, wrote)"""
        seq = iter(pcts)
        with mock.patch.dict(os.environ, env), mock.patch.object(D.shutil, "disk_usage", side_effect=lambda p: du_of(next(seq, pcts[-1]))), \
                mock.patch.object(D.subprocess, "run", side_effect=self.fake_run()):
            return D.pump(self.ctx, deleted, now or time.time())

    def cleanups(self):
        return [c for c in self.calls if c[0] == "bash"]

    def stamp(self, name, ago):
        self.ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        f = self.ctx.pump_dir / name
        f.write_text("x")
        os.utime(f, (time.time() - ago,) * 2)

    def test_no_trigger(self):
        self.stamp(D.WT_STAMP, H)
        self.assertEqual(self.pump([50]), (False, False))
        self.assertEqual(self.cleanups(), [])

    def test_deleted_trigger_kept(self):
        self.stamp(D.WT_STAMP, H)
        self.assertEqual(self.pump([50, 50], deleted=2), (True, False))
        self.assertEqual(self.cleanups(), [["bash", str(self.root / "scripts" / "wt-cleanup.sh"), "--apply"]])
        self.assertIn("刪除 2 條遠端分支", self.ctx.log_file.read_text())

    def test_eval_logged_every_time(self):
        """2026-12-20：每次評估都記 [gc] DISK <pct>% wt-cleanup=<觸發|none>（原本只在執行時記，沒執行＝完全沒有 log）。"""
        self.stamp(D.WT_STAMP, H)
        self.pump([50])
        self.pump([90, 80])
        lines = [x for x in self.ctx.log_file.read_text().splitlines() if "[gc] DISK" in x]
        self.assertEqual(len(lines), 2)
        self.assertTrue(lines[0].endswith("[gc] DISK 50% wt-cleanup=none"), lines[0])
        self.assertTrue(lines[1].endswith("[gc] DISK 90% wt-cleanup=磁碟 90% ≥ 85%"), lines[1])
        self.assertTrue(any(c[0] == sys.executable and c[2].endswith("wt_target_gc.py") and c[-1] == "--apply" for c in self.calls),
                        "wt-cleanup 之後接 wt_target_gc.py --apply")

    def test_background_spawns_worker(self):
        self.stamp(D.WT_STAMP, H)
        with mock.patch.object(D.subprocess, "Popen") as po, mock.patch.dict(os.environ, {"HERDR_PANE_ID": "wD:p1"}):
            os.environ.pop("DISK_GC_SYNC", None)
            with mock.patch.object(D.shutil, "disk_usage", return_value=du_of(90)):
                self.assertEqual(D.pump(self.ctx, 0, time.time(), background=True), (True, False))
        cmd, kw = po.call_args[0][0], po.call_args[1]
        self.assertEqual(cmd[2:6], [str(pathlib.Path(D.__file__).resolve()), "--root", str(self.root), "run"])
        self.assertIn("磁碟 90% ≥ 85%", cmd)
        self.assertNotIn("HERDR_PANE_ID", kw["env"], "背景 worker 去掉 pane 變數")
        self.assertTrue(kw["start_new_session"])
        self.assertEqual(self.cleanups(), [], "推進器一輪內不同步執行")

    def test_every_trigger_and_stamp(self):
        self.stamp(D.WT_STAMP, 7 * H)
        now = time.time()
        self.assertEqual(self.pump([50, 50], now=now), (True, False))
        self.assertAlmostEqual(D.mtime(self.ctx.pump_dir / D.WT_STAMP), now, delta=5, msg="執行後刷新戳記")
        self.assertEqual(self.pump([50]), (False, False), "剛跑過 → 6 小時內不再跑")
        self.assertEqual(len(self.cleanups()), 1)
        self.stamp(D.WT_STAMP, 2 * H)
        self.assertEqual(self.pump([50, 50], WT_CLEAN_EVERY="3600")[0], True, "WT_CLEAN_EVERY 可調")

    def test_pressure_trigger(self):
        self.stamp(D.WT_STAMP, 60)
        self.assertEqual(self.pump([84]), (False, False))
        self.assertEqual(self.pump([85, 80]), (True, False), "≥ 85% 不論戳記")
        log = self.ctx.log_file.read_text()
        self.assertIn("；wt-cleanup.sh --apply（釋出 0.0GB）：WT-CLEANUP DONE merged=1", log)
        self.assertIn("（觸發：磁碟 85% ≥ 85%；磁碟 85%→80%）", log)
        self.assertEqual(self.pump([70])[0], False)
        self.assertEqual(self.pump([70, 70], DISK_CLEAN_PCT="60")[0], True, "DISK_CLEAN_PCT 可調")

    def test_target_gc_first_and_freed_logged(self):
        """2026-12-20 14:xx：target-gc 釋出量遠大於 wt-cleanup → 先跑 target-gc，兩步各記釋出 GB。"""
        self.stamp(D.WT_STAMP, 60)
        self.assertEqual(self.pump([95, 85, 85, 84]), (True, False))
        kinds = [(pathlib.Path(c[2]).stem if c[0] == sys.executable else c[0]) for c in self.calls]
        self.assertEqual(kinds, ["wt_target_gc", "sandbox_gc", "bash"], "target-gc、sandbox-gc 在 wt-cleanup 之前")
        self.assertEqual(self.calls[1][-3:], ["--root", str(self.root), "--apply"])
        log = self.ctx.log_file.read_text()
        self.assertIn("[gc] target-gc（釋出 100.0GB）：", log)
        self.assertIn("[gc] sandbox removed=3 freed=12.5G\n", log, "2026-12-20 19:xx：沙盒回收一行")
        self.assertIn("；wt-cleanup.sh --apply（釋出 10.0GB）：WT-CLEANUP DONE", log)
        self.assertIn("磁碟 95%→84%", log)

    def test_sandbox_gc_failure_line(self):
        """sandbox_gc.py 失敗／PARTIAL 仍記一行 [gc] sandbox removed=<n> freed=<X>G，附原始最後一行。"""
        with mock.patch.object(D.subprocess, "run", return_value=subprocess.CompletedProcess([], 1, "SANDBOX-GC FAIL herdr pane／tab list 失敗，拒絕 --apply\n", "")):
            self.assertEqual(D.run_sandbox_gc(self.ctx), "sandbox removed=0 freed=0.0G（SANDBOX-GC FAIL herdr pane／tab list 失敗，拒絕 --apply）")
        with mock.patch.object(D.subprocess, "run", return_value=subprocess.CompletedProcess([], 1, "SANDBOX-GC PARTIAL removed=2 skipped=1 freed=3.0G mode=normal\n", "")):
            self.assertEqual(D.run_sandbox_gc(self.ctx), "sandbox removed=2 freed=3.0G（SANDBOX-GC PARTIAL removed=2 skipped=1 freed=3.0G mode=normal）")
        with mock.patch.object(D.subprocess, "run", side_effect=subprocess.TimeoutExpired("x", 1800)):
            self.assertEqual(D.run_sandbox_gc(self.ctx), "sandbox removed=0 freed=0.0G（SANDBOX-GC FAIL 逾時 1800 秒）")

    def test_alert_after_cleanup(self):
        self.stamp(D.WT_STAMP, 60)
        for n in ("a", "b", "c"):
            (self.wt / n / "oh-my-moda" / "target").mkdir(parents=True)
        (self.wt / "d").mkdir()   # 沒有 target/ → 不量
        self.assertEqual(self.pump([99, 94]), (True, False), "清理後 < 95% → 不上報")
        self.assertEqual(self.pump([99, 96]), (True, True))
        f = self.root / "handoff" / D.HANDOFF
        body = f.read_text()
        self.assertIn("**Assignee:** coordinator", body)
        self.assertIn("96.0%", body)
        self.assertIn("清理前 99.0%", body)
        self.assertTrue(body.rstrip().endswith("## Reply"))
        rows = [x for x in body.splitlines() if x[:3] in ("1. ", "2. ", "3. ") and x.endswith("target`")]
        self.assertEqual([r.split("/")[-3] for r in rows], ["b", "c", "a"], "target/ 由大到小")
        self.assertIn("50.0G", rows[0])
        self.assertEqual(sum(1 for c in self.calls if c[0] == "du"), 3)
        f.write_text("old")
        self.assertEqual(self.pump([99, 99]), (True, False), "6 小時內不重寫")
        self.assertEqual(f.read_text(), "old")
        self.stamp(D.ALERT_STAMP, 7 * H)
        self.assertEqual(self.pump([99, 99])[1], True, "超過 6 小時 → 覆寫")
        self.assertNotEqual(f.read_text(), "old")

    def test_alert_without_cleanup_and_thresholds(self):
        self.stamp(D.WT_STAMP, 60)
        self.assertEqual(self.pump([90], DISK_CLEAN_PCT="95", DISK_ALERT_PCT="90"), (False, True), "沒清理也上報當下用量")
        self.assertIn("本輪 wt-cleanup：** 未觸發", (self.root / "handoff" / D.HANDOFF).read_text())

    def test_du_budget_and_failures(self):
        for n in ("a", "b"):
            (self.wt / n / "oh-my-moda" / "target").mkdir(parents=True)
        with mock.patch.object(D.subprocess, "run", side_effect=subprocess.TimeoutExpired("du", 1)):
            self.assertEqual(D.target_sizes(self.wt), ([], 2))
        with mock.patch.object(D.subprocess, "run", side_effect=subprocess.TimeoutExpired("bash", 1800)):
            self.assertEqual(D.run_cleanup(self.ctx), "WT-CLEANUP FAIL 逾時 1800 秒")
        with mock.patch.object(D.shutil, "disk_usage", side_effect=OSError):
            self.assertIsNone(D.usage(self.wt))
            self.stamp(D.WT_STAMP, 60)
            self.assertEqual(D.pump(self.ctx, 0, time.time()), (False, False), "量不到用量 → 只看其他觸發")

    def test_wt_dir_fallback(self):
        os.environ["WT_CLEANUP_DIR"] = str(self.wt / "missing")
        self.assertEqual(D.wt_dir(self.ctx), self.root)


if __name__ == "__main__":
    unittest.main()
