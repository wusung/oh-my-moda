"""scripts/py/pr_gc.py 的 unittest（推進器規則 16：退回 PR 逾時重新裁決＋殘留遠端分支回收；使用者 2026-12-14）。
真 git（暫存目錄的 bare origin＋clone）；gh／herdr 用假的（PATH 前置，記錄參數）；gh api DELETE 以 git update-ref -d 刪 bare 的分支。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import datetime
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
FAKE_GH = """#!/bin/sh
echo "gh $*" >> "$FAKE_LOG"
case "$1 $2" in
  "pr list") cat "$FAKE_DIR/prs.json" ;;
  "api user") echo me ;;
  "api -X") b=${4#repos/o/r/git/refs/heads/}; git --git-dir="$FAKE_BARE" update-ref -d "refs/heads/$b" ;;
  *) exit 1 ;;
esac
"""
FAKE_HERDR = """#!/bin/sh
case "$1 $2" in
  "tab list") cat "$FAKE_DIR/tabs.json" ;;
  "pane list") echo '{"result":{"panes":[]}}' ;;
  *) echo '{"result":{}}' ;;
esac
"""
H = 3600


def iso(ago):
    return datetime.datetime.fromtimestamp(time.time() - ago, datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


class PrGc(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.bare, self.root, self.bin, self.log = t / "origin.git", t / "repo", t / "bin", t / "gh.log"
        self.bin.mkdir()
        self.tmproot = t / "tmproot"
        self.tmproot.mkdir()
        for name, body in (("gh", FAKE_GH), ("herdr", FAKE_HERDR)):
            (self.bin / name).write_text(body)
            (self.bin / name).chmod(0o755)
        self.g("init", "-q", "--bare", "-b", "main", str(self.bare), cwd=t)
        self.g("clone", "-q", str(self.bare), str(self.root), cwd=t)
        for d in ("handoff", "docs/coordination", "scripts"):
            (self.root / d).mkdir(parents=True)
        (self.root / "scripts" / "wt-cleanup.sh").write_text('echo "wt-cleanup $*" >> "$FAKE_LOG"; echo "WT-CLEANUP DONE merged=0"\n')
        self.commit("base", 0)
        self.g("push", "-q", "origin", "HEAD:main")
        self.tabs([])
        self.prs([])

    def tearDown(self):
        self.tmp.cleanup()

    def g(self, *a, cwd=None, env=None):
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@x", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@x", **(env or {})}
        return subprocess.run(["git", *a], cwd=cwd or self.root, capture_output=True, text=True, check=True, env=e).stdout.strip()

    def commit(self, msg, ago):
        d = f"@{int(time.time() - ago)} +0000"
        self.g("commit", "-q", "--allow-empty", "-m", msg, env={"GIT_COMMITTER_DATE": d, "GIT_AUTHOR_DATE": d})
        return self.g("rev-parse", "HEAD")

    def branch(self, name, ago=0, merge=False):
        """建分支（一個 commit）推到 origin；merge＝併回 main 並推。→ head。"""
        self.g("checkout", "-q", "-b", name, "main")
        h = self.commit(name, ago)
        self.g("push", "-q", "origin", name)
        self.g("checkout", "-q", "main")
        if merge:
            self.g("merge", "-q", "--no-ff", "-m", f"merge {name}", name)
            self.g("push", "-q", "origin", "main")
        return h

    def prs(self, ps):
        (pathlib.Path(self.tmp.name) / "prs.json").write_text(json.dumps(ps))

    def tabs(self, labels):
        (pathlib.Path(self.tmp.name) / "tabs.json").write_text(json.dumps({"result": {"tabs": [{"tab_id": f"t{i}", "label": x} for i, x in enumerate(labels)]}}))

    def pr(self, n, br, head, state="OPEN", labels=(), closed=None, login="me"):
        return {"number": n, "state": state, "headRefName": br, "headRefOid": head, "baseRefName": "main", "isCrossRepository": False,
                "author": {"login": login}, "labels": [{"name": x} for x in labels], "closedAt": closed, "mergedAt": closed if state == "MERGED" else None}

    def run_gc(self, cmd, **env):
        e = {"PATH": f"{self.bin}:/usr/bin:/bin", "HOME": self.tmp.name, "PR_GH_LOGIN": "me", "PRLAND_REPO": "o/r", "FAKE_LOG": str(self.log),
             "FAKE_DIR": self.tmp.name, "FAKE_BARE": str(self.bare), "TMP_GC_ROOT": str(self.tmproot),   # (d) tmp_gc 不碰真的 /tmp
             "WT_CLEAN_EVERY": str(10 ** 12), "DISK_CLEAN_PCT": "101", "DISK_ALERT_PCT": "101", "DISK_GC_SYNC": "1", **env}   # 預設關掉 disk_gc 的定期／磁碟觸發、同步執行
        e = {k: v for k, v in e.items() if v is not None}
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "pr_gc.py"), "--root", str(self.root), cmd],
                           capture_output=True, text=True, env=e, timeout=120)
        return r.returncode, r.stdout.strip().splitlines()

    def remote(self):
        return set(self.g("ls-remote", "--heads", "origin").replace("refs/heads/", "").split()[1::2])

    def test_stale_rejected_lead_then_coordinator(self):
        h = self.branch("SA-1-swe-1", ago=50 * H)   # 最後進展＝max(退回單 mtime, head commit 時間, 派工單 mtime)
        self.prs([self.pr(10, "SA-1-swe-1", h, labels=("review-fail",))])
        vf = self.root / "handoff" / "SA-1-verify-fail.md"
        vf.write_text("x")
        os.utime(vf, (time.time() - 30 * H,) * 2)
        _, out = self.run_gc("pump")
        keys = [x.split("\t")[0] for x in out]
        self.assertEqual(keys, [f"lead-prstale-10-{h[:12]}"], "≥24h → 只推 lead")
        self.assertIn("pr_close.py 10", out[0])
        os.utime(vf, (time.time() - 50 * H,) * 2)
        _, out = self.run_gc("pump", PR_GC_SCAN_SEC="0")
        self.assertEqual([x.split("\t")[0] for x in out], [f"lead-prstale-10-{h[:12]}", f"coord-prstale-10-{h[:12]}"], "≥48h → 另推 coordinator")
        self.assertTrue(out[1].split("\t")[3].startswith("【上報使用者】"))
        self.assertEqual(out[0].split("\t")[1], "315360000", "同一 head 只推一次")

    def test_stale_rejected_skips(self):
        h = self.branch("SA-2-swe-3", ago=30 * H)
        self.prs([self.pr(11, "SA-2-swe-3", h, labels=("review-fail",)), self.pr(12, "SA-3-swe-4", h), self.pr(13, "SA-4-swe-5", h, labels=("review-fail",), login="x")])
        (self.root / "handoff" / "SA-2-swe-7.md").write_text("x")
        os.utime(self.root / "handoff" / "SA-2-swe-7.md", (time.time() - 30 * H,) * 2)
        self.tabs(["swe-7"])
        self.assertEqual(self.run_gc("pump")[1], [], "swe tab 正在修／沒有 review-fail／非本帳號 → 不推")
        self.tabs([])
        (self.root / "handoff" / "SA-2-swe-7.md").write_text("新派工單")
        self.assertEqual(self.run_gc("pump", PR_GC_SCAN_SEC="0")[1], [], "最近有新派工單 → 未逾時")

    def test_branch_plan_and_apply(self):
        m = self.branch("SA-5-swe-1", merge=True)
        x = self.branch("SA-6-swe-2", merge=True)
        self.g("checkout", "-q", "SA-6-swe-2"); self.commit("after merge", 0); self.g("push", "-q", "origin", "SA-6-swe-2"); self.g("checkout", "-q", "main")
        c_old, c_new, c_moved = self.branch("SA-7-swe-3"), self.branch("SA-8-swe-4"), self.branch("SA-9-swe-5")
        o = self.branch("SA-10-swe-6")
        self.branch("SA-11-swe-7")   # 沒有 PR
        self.branch("pr/flow-a", merge=True)
        self.branch("release/v1.0.0")
        self.branch("SA-12-backport-v1.0.0")
        self.prs([self.pr(1, "SA-5-swe-1", m, "MERGED", closed=iso(H)), self.pr(2, "SA-6-swe-2", x, "MERGED", closed=iso(H)),
                  self.pr(3, "SA-7-swe-3", c_old, "CLOSED", closed=iso(30 * H)), self.pr(4, "SA-8-swe-4", c_new, "CLOSED", closed=iso(2 * H)),
                  self.pr(5, "SA-9-swe-5", "0" * 40, "CLOSED", closed=iso(30 * H)), self.pr(6, "SA-10-swe-6", o, "CLOSED", closed=iso(40 * H)),
                  self.pr(7, "SA-10-swe-6", o), self.pr(8, "pr/flow-a", "1" * 40, "MERGED", closed=iso(H))])
        rc, out = self.run_gc("plan")
        act = {x.split()[1]: x.split()[0] for x in out[:-1]}
        self.assertEqual(rc, 0)
        self.assertEqual(act["SA-5-swe-1"], "DELETE", "MERGED、head 在 main")
        self.assertEqual(act["SA-6-swe-2"], "KEEP", "合併後有新 commit")
        self.assertEqual(act["SA-7-swe-3"], "DELETE", "CLOSED 滿 24h")
        self.assertEqual(act["SA-8-swe-4"], "KEEP", "CLOSED 未滿寬限期")
        self.assertEqual(act["SA-9-swe-5"], "KEEP", "關閉後遠端 head 有變")
        self.assertEqual(act["SA-10-swe-6"], "KEEP", "有 OPEN PR")
        self.assertEqual(act["SA-11-swe-7"], "KEEP", "沒有 PR")
        self.assertEqual(act["pr/flow-a"], "REPORT", "pr/* 只列不刪")
        for b in ("main", "release/v1.0.0", "SA-12-backport-v1.0.0"):
            self.assertEqual(act[b], "KEEP", b)
        self.assertTrue(out[-1].startswith("PR-GC PLAN prstale=0 delete=2 "), out[-1])
        before = self.remote()
        self.assertEqual(self.remote(), before, "plan 不刪")
        self.run_gc("pump", HERDR_PANE_ID="wD:p99")
        self.assertEqual(self.remote(), before, "在 herdr pane（agent）內執行 → 不刪")
        self.run_gc("pump", PR_GC_SCAN_SEC="0", BRANCH_GC_SEC="0")
        self.assertEqual(before - self.remote(), {"SA-5-swe-1", "SA-7-swe-3"})
        logs = (self.root / "docs" / "coordination" / "patrol.log").read_text()
        self.assertIn("[gc] 遠端分支 SA-7-swe-3", logs)
        self.assertIn("wt-cleanup --apply", self.log.read_text())
        self.run_gc("pump", PR_GC_SCAN_SEC="0")
        self.assertEqual(self.log.read_text().count("wt-cleanup"), 1, "BRANCH_GC_SEC 節流：一小時內不重跑")

    def test_disk_gc_wired_without_deletion(self):
        """規則 16 (c)：沒有刪分支、磁碟達門檻 → 仍跑 wt-cleanup；gh 失敗也照跑；plan 印 DISK 行且不執行。"""
        rc, out = self.run_gc("plan", DISK_CLEAN_PCT="0")
        self.assertEqual(rc, 0)
        self.assertTrue(any(x.startswith("DISK ") and "磁碟" in x for x in out), out)
        self.assertFalse(self.log.exists() and "wt-cleanup" in self.log.read_text(), "plan 不執行")
        self.run_gc("pump", DISK_CLEAN_PCT="0")
        self.assertEqual(self.log.read_text().count("wt-cleanup --apply"), 1)
        logs = (self.root / "docs" / "coordination" / "patrol.log").read_text()
        self.assertIn("[gc] target-gc（釋出 ", logs)
        self.assertIn("；wt-cleanup.sh --apply（釋出 ", logs)
        self.assertIn("（觸發：磁碟", logs)
        self.assertIn("WT-CLEANUP DONE", logs)
        (pathlib.Path(self.tmp.name) / "prs.json").write_text("not json")
        self.run_gc("pump", PR_GC_SCAN_SEC="0", BRANCH_GC_SEC="0", DISK_CLEAN_PCT="0")
        self.assertEqual(self.log.read_text().count("wt-cleanup --apply"), 2, "gh 失敗時磁碟清理照跑")

    def patrol(self):
        f = self.root / "docs" / "coordination" / "patrol.log"
        return f.read_text() if f.exists() else ""

    def test_pane_env_still_runs_disk_gc(self):
        """2026-12-20 根因：推進器在 herdr pane 內執行（HERDR_PANE_ID）→ review_merge_denied 拒，原本整個每小時區塊（含 disk_gc）靜默跳過。
        修正後：分支回收略過並記 [gc]，磁碟評估照跑並記 [gc] DISK 行，達門檻 → wt-cleanup --apply。"""
        h = self.branch("SA-5-swe-1", merge=True)
        self.prs([self.pr(1, "SA-5-swe-1", h, "MERGED", closed=iso(H))])
        before = self.remote()
        self.run_gc("pump", HERDR_PANE_ID="wD:p99", DISK_CLEAN_PCT="0")
        self.assertEqual(self.remote(), before, "pane 內 → 不刪遠端分支")
        logs = self.patrol()
        self.assertIn("[gc] 遠端分支回收略過：在 platform 以外的 herdr pane wD:p99 內執行", logs)
        self.assertRegex(logs, r"\[gc\] DISK \d+% wt-cleanup=磁碟 \d+% ≥ 0%")
        self.assertEqual(self.log.read_text().count("wt-cleanup --apply"), 1, "trigger 路徑有到 wt-cleanup")
        self.assertTrue((self.root / "docs" / "coordination" / ".pump" / "wt-cleanup-at").exists())
        self.run_gc("pump", PR_GC_SCAN_SEC="0", BRANCH_GC_SEC="0", WT_CLEAN_EVERY="0")
        self.assertEqual(self.patrol().count("[gc] DISK "), 2, "每次評估一行")
        self.assertEqual(before - self.remote(), {"SA-5-swe-1"}, "去掉 pane 變數（pump.sh 的呼叫方式）→ 回收")

    def test_disk_none_logged(self):
        self.run_gc("pump")
        self.assertRegex(self.patrol(), r"\[gc\] DISK \d+% wt-cleanup=none", "未觸發也記一行，靜默＝沒評估")
        self.assertFalse(self.log.read_text().count("wt-cleanup --apply"))

    def test_disk_gc_background(self):
        """推進器路徑（無 DISK_GC_SYNC）：pump 立即回傳，背景 worker 執行 wt-cleanup 並記 [gc]。"""
        t0 = time.time()
        self.run_gc("pump", DISK_CLEAN_PCT="0", DISK_GC_SYNC=None)
        self.assertLess(time.time() - t0, 60)
        end = time.time() + 60
        while time.time() < end and "（觸發：磁碟" not in self.patrol():
            time.sleep(0.2)
        self.assertIn("wt-cleanup.sh --apply（釋出 ", self.patrol())
        self.assertIn("（觸發：磁碟", self.patrol())
        self.assertIn("GB）：WT-TARGET-GC", self.patrol())
        self.assertEqual(self.log.read_text().count("wt-cleanup --apply"), 1)

    def test_tmp_gc_in_hourly_block(self):
        """(d) 每小時區塊呼叫 tmp_gc.pump：閒置 ommd-* 刪除、記 [gc] TMP 行；閒置大檔印 TSV 推 coordinator、不刪（2026-12-23）。"""
        old, keep = self.tmproot / "ommd-test-home-1", self.tmproot / "pmbin-x"
        old.mkdir()
        with open(keep, "wb") as f:
            f.truncate(150 * 1024 * 1024)
        t = time.time() - 10 * 3600
        for p in (old, keep):
            os.utime(p, (t, t))
        rc, out = self.run_gc("pump")
        self.assertEqual(rc, 0)
        self.assertFalse(old.exists())
        self.assertTrue(keep.exists())
        self.assertRegex(self.patrol(), r"\[gc\] TMP removed=1 keep=0 skipped=0 big=1 pct=\d+%")
        line = next(x for x in out if x.startswith("tmp-big\t"))
        self.assertTrue(line.startswith("tmp-big\t3600\twD:p12\t"), line)
        self.assertIn(str(keep), line)

    def test_pump_sh_strips_pane_vars(self):
        line = next(x for x in (SCRIPTS / "pump.sh").read_text().splitlines() if "pr_gc.py" in x and x.startswith("while"))
        for v in ("HERDR_PANE_ID", "HERDR_TAB_ID", "HERDR_ENV"):
            self.assertIn(f"-u {v}", line, "pump.sh 須去掉 pane 變數呼叫 pr_gc.py（同 pr_pump.worker_env）")


if __name__ == "__main__":
    unittest.main()
