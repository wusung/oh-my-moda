"""scripts/py/wt_target_gc.py 的 unittest（推進器規則 16 (c)：閒置、沒人在用的 worktree 只刪 target/；2026-12-20 根檔案系統 100%）。
真 git（暫存 repo＋oh-my-moda-wt 下的 worktree）；herdr／gh 用假的（PATH 前置）。「閒置」以 --now 推到未來模擬。
模式以 DISK_CLEAN_PCT 固定（預設 101＝normal，0＝pressure）、閒置門檻以 DISK_ALERT_PCT 固定（預設 101＝TARGET_IDLE_H），
不受測試機實際磁碟用量影響。孤兒 ommd 測試以 WT_TARGET_GC_PROC 指向假 /proc（<pid>/cwd、<pid>/exe 符號連結＋<pid>/stat）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import fake_proc as FP  # noqa: E402

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "py" / "wt_target_gc.py"
FAKE_GH = """#!/bin/sh
case "$1 $2" in
  "pr list") [ -f "$FAKE_DIR/gh-fail" ] && exit 1
             case "$*" in *"--state open"*) python3 -I -c 'import json,sys; [print(p["headRefName"]) for p in json.load(open(sys.argv[1])) if p["state"]=="OPEN"]' "$FAKE_DIR/prs.json" ;;
                          *) cat "$FAKE_DIR/prs.json" ;; esac ;;
  *) exit 1 ;;
esac
"""
FAKE_HERDR = """#!/bin/sh
[ -f "$FAKE_DIR/herdr-fail" ] && exit 1
case "$1 $2" in
  "pane list") cat "$FAKE_DIR/panes.json" ;;
  "tab list") echo '{"result":{"tabs":[]}}' ;;
  *) exit 1 ;;
esac
"""
H = 3600


class WtTargetGc(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(os.path.realpath(self.tmp.name))
        self.t, self.root, self.wtd, self.bin = t, t / "repo", t / "repo-wt", t / "bin"
        for d in (self.root, self.wtd, self.bin):
            d.mkdir()
        for name, body in (("gh", FAKE_GH), ("herdr", FAKE_HERDR)):
            (self.bin / name).write_text(body)
            (self.bin / name).chmod(0o755)
        self.g("init", "-q", "-b", "main")
        (self.root / "f").write_text("x")
        self.g("add", "f")
        self.g("commit", "-q", "-m", "base")
        self.prs([])
        self.panes([])

    def tearDown(self):
        self.tmp.cleanup()

    def g(self, *a, cwd=None):
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@x", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@x"}
        return subprocess.run(["git", *a], cwd=cwd or self.root, capture_output=True, text=True, check=True, env=e).stdout.strip()

    def prs(self, ps):
        (self.t / "prs.json").write_text(json.dumps([{"headRefName": b, "state": s} for b, s in ps]))

    def panes(self, cwds):
        (self.t / "panes.json").write_text(json.dumps({"result": {"panes": [{"pane_id": f"p{i}", "cwd": c} for i, c in enumerate(cwds)]}}))

    def wt(self, name, merge=False, commit=True):
        """建 worktree（分支同名）＋oh-my-moda/target/；merge＝併回 main。→ 路徑。"""
        w = self.wtd / name
        self.g("worktree", "add", "-q", "-b", name, str(w), "main")
        if commit:
            (w / name).write_text(name)
            self.g("add", name, cwd=w)
            self.g("commit", "-q", "-m", name, cwd=w)
        if merge:
            self.g("merge", "-q", "--no-ff", "-m", f"merge {name}", name)
        (w / "oh-my-moda" / "target" / "debug").mkdir(parents=True)
        (w / "oh-my-moda" / "target" / "debug" / "big").write_bytes(b"0" * 1024)
        return w

    def run_gc(self, *a, ahead=48 * H, pct="101", alert="101", **env):
        e = {"PATH": f"{self.bin}:/usr/bin:/bin", "HOME": str(self.t), "FAKE_DIR": str(self.t), "DISK_CLEAN_PCT": pct,
             "DISK_ALERT_PCT": alert, **env}
        r = subprocess.run([sys.executable, "-I", str(SCRIPT), "--root", str(self.root), "--wtd", str(self.wtd),
                            "--now", str(time.time() + ahead), *a], capture_output=True, text=True, env=e, cwd=self.t, timeout=120)
        self.err = r.stderr
        return r.returncode, r.stdout.strip().splitlines()

    def fake_proc(self, *ps):
        """假 /proc：ps＝(pid, cwd, exe, ppid)；另放一個無關行程（避免「行程掃描失敗」）。→ 路徑。"""
        d = self.t / "proc"
        d.mkdir(exist_ok=True)
        for pid, cwd, exe, ppid in ((9, "/", "/usr/bin/sleep", 1),) + ps:
            q = d / str(pid)
            q.mkdir()
            (q / "cwd").symlink_to(cwd)
            (q / "exe").symlink_to(exe)
            (q / "stat").write_text(f"{pid} (ommd x) S {ppid} {pid} {pid} 0\n")
        return str(d)

    def has_target(self, w):
        return (w / "oh-my-moda" / "target").exists()

    @staticmethod
    def classes(out):
        return {pathlib.Path(x.split()[1]).name: x.split()[0] for x in out if x.startswith(("TARGET ", "KEEP "))}

    def test_unreadable_ommd_keeps_only_its_worktree(self):
        """D-187：cwd／exe 讀不到的同使用者 ommd，PWD 在 held 內 → held KEEP（列 pid）；無關的 free 照常 TARGET。"""
        held, free = self.wt("SA-1-swe-1"), self.wt("SA-2-swe-2")
        proc = self.fake_proc()
        FP.add(proc, 301, environ={"PWD": f"{held}/oh-my-moda"})
        (pathlib.Path(proc) / "301" / "stat").write_text("301 (ommd) S 300 301 301 0 -1\n")   # 非孤兒（ppid≠1）
        rc, out = self.run_gc(pct="0", WT_TARGET_GC_PROC=proc, WT_SWEOMMD_PROC=proc)
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.classes(out), {"SA-1-swe-1": "KEEP", "SA-2-swe-2": "TARGET"}, out)
        row = {pathlib.Path(x.split()[1]).name: x for x in out if x.startswith(("TARGET ", "KEEP "))}
        self.assertIn("pid 301", row["SA-1-swe-1"])
        self.assertTrue(self.has_target(held) and self.has_target(free), "乾跑不刪")

    def test_registered_ommd_keeps_its_worktree(self):
        """PR-834 review：部署版背景 ommd（ppid=1）依登記保護，磁碟壓力下也一樣；自己編出的孤兒照舊忽略；登記壞掉全部不刪。"""
        held, free = self.wt("SA-1-swe-1"), self.wt("SA-2-swe-2")
        proc = self.fake_proc()
        FP.add(proc, 303, cmdline=("/home/u/.cargo/bin/ommd",), unreadable=("cwd", "exe", "environ"), start=77)
        env = {"WT_TARGET_GC_PROC": proc, "WT_SWEOMMD_PROC": proc}
        reg = FP.register(self.t, 303, 77, held / "oh-my-moda", "/home/u/.cargo/bin/ommd")
        rc, out = self.run_gc(pct="0", **env)
        self.assertEqual(self.classes(out), {"SA-1-swe-1": "KEEP", "SA-2-swe-2": "TARGET"}, out)
        FP.register(self.t, 303, 77, held / "oh-my-moda", held / "oh-my-moda/target/debug/ommd")
        rc, out = self.run_gc(pct="0", **env)
        self.assertEqual(self.classes(out)["SA-1-swe-1"], "TARGET", out)
        (reg / "303").write_text("broken\n")
        rc, out = self.run_gc(pct="101", **env)
        self.assertEqual(self.classes(out), {"SA-1-swe-1": "KEEP", "SA-2-swe-2": "KEEP"}, out)
        self.assertIn("格式錯誤", self.err)

    def test_orphan_unreadable_ommd_released_only_under_pressure(self):
        """PR-796 review：孤兒 ommd（ppid=1、無 pane、讀不到 exe）在磁碟壓力下不永久擋 target 回收；normal 模式照舊 KEEP。"""
        held = self.wt("SA-1-swe-1")
        proc = self.fake_proc()
        FP.add(proc, 302, environ={"PWD": f"{held}/oh-my-moda"})   # stat 預設 ppid=1
        rc, out = self.run_gc(pct="101", WT_TARGET_GC_PROC=proc, WT_SWEOMMD_PROC=proc)
        self.assertEqual(self.classes(out)["SA-1-swe-1"], "KEEP", out)
        rc, out = self.run_gc(pct="0", WT_TARGET_GC_PROC=proc, WT_SWEOMMD_PROC=proc)
        self.assertEqual(self.classes(out)["SA-1-swe-1"], "TARGET", out)

    def test_classify_and_apply(self):
        merged = self.wt("SA-1-swe-1", merge=True)
        dirty = self.wt("SA-2-swe-2", merge=True)
        (dirty / "wip.txt").write_text("未提交")   # 未提交改動不擋：target/ 是建置產物
        closed = self.wt("SA-3-swe-3")
        open_pr = self.wt("SA-4-swe-4")
        busy = self.wt("SA-5-swe-5", merge=True)
        unmerged = self.wt("SA-6-swe-6")
        fresh = self.wt("SA-7-swe-7", commit=False)   # HEAD 在 main 上（剛派工）
        prot = self.wt("release-v1.0.0", merge=True)
        ommd = self.wt("SA-8-swe-ommd", merge=True)
        self.prs([("SA-3-swe-3", "CLOSED"), ("SA-4-swe-4", "OPEN")])
        self.panes([str(busy / "oh-my-moda")])
        rc, out = self.run_gc()
        act = self.classes(out)
        self.assertEqual(rc, 0, out)
        self.assertTrue(out[0].startswith("MODE normal "), out[0])
        self.assertEqual(act, {"SA-1-swe-1": "TARGET", "SA-2-swe-2": "TARGET", "SA-3-swe-3": "TARGET", "SA-4-swe-4": "KEEP",
                               "SA-5-swe-5": "KEEP", "SA-6-swe-6": "KEEP", "SA-7-swe-7": "TARGET"}, out)
        self.assertEqual(out[-1], "WT-TARGET-GC DRY target=4 keep=3 mode=normal")
        self.assertTrue(all(self.has_target(w) for w in (merged, dirty, closed)), "乾跑不刪")
        rc, out = self.run_gc("--apply")
        self.assertEqual(rc, 0, out)
        self.assertTrue(out[-1].startswith("WT-TARGET-GC DONE removed=4 skipped=0 "), out[-1])
        for w in (merged, dirty, closed, fresh):
            self.assertFalse(self.has_target(w), w)
            self.assertTrue((w / "f").exists(), "原始碼保留")
        self.assertEqual((dirty / "wip.txt").read_text(), "未提交", "未提交改動保留")
        for w in (open_pr, busy, unmerged, prot, ommd):
            self.assertTrue(self.has_target(w), w)

    def test_idle_threshold_and_symlink(self):
        self.wt("SA-1-swe-1", merge=True)
        rc, out = self.run_gc(ahead=1 * H)
        self.assertTrue(any(x.startswith("KEEP") and "< 2 小時" in x for x in out), out)
        self.assertEqual(out[-1], "WT-TARGET-GC DRY target=0 keep=1 mode=normal")
        rc, out = self.run_gc(ahead=3 * H)
        self.assertEqual(out[-1], "WT-TARGET-GC DRY target=1 keep=0 mode=normal", "預設閒置門檻 2 小時")
        w = self.wt("SA-2-swe-2", merge=True)
        real = self.t / "elsewhere"
        (w / "oh-my-moda" / "target").rename(real)
        (w / "oh-my-moda" / "target").symlink_to(real)
        rc, out = self.run_gc("--apply")
        self.assertTrue(any("SA-2-swe-2" in x and x.startswith("KEEP") and "符號連結" in x for x in out), out)
        self.assertTrue((real / "debug" / "big").exists(), "不跟隨符號連結")

    def test_pressure_drops_merged_requirement(self):
        """磁碟 ≥ DISK_CLEAN_PCT：未合入、OPEN PR 的閒置 target 也刪；pane cwd、< 2 小時、受保護仍留（2026-12-20 14:xx）。"""
        unmerged = self.wt("SA-1-swe-1")
        open_pr = self.wt("SA-2-swe-2")
        busy = self.wt("SA-3-swe-3")
        fg = self.wt("SA-4-swe-4")
        ommd = self.wt("SA-5-swe-ommd")
        self.prs([("SA-2-swe-2", "OPEN")])
        (self.t / "panes.json").write_text(json.dumps({"result": {"panes": [
            {"pane_id": "p0", "cwd": str(busy)}, {"pane_id": "p1", "cwd": str(self.t), "foreground_cwd": str(fg / "oh-my-moda")}]}}))
        rc, out = self.run_gc(pct="0")
        self.assertTrue(out[0].startswith("MODE pressure "), out[0])
        self.assertEqual(self.classes(out), {"SA-1-swe-1": "TARGET", "SA-2-swe-2": "TARGET", "SA-3-swe-3": "KEEP", "SA-4-swe-4": "KEEP"}, out)
        rc, out = self.run_gc(pct="101")
        self.assertEqual(self.classes(out)["SA-1-swe-1"], "KEEP", "normal 模式仍要求已合入／PR 已關閉")
        fresh = self.wt("SA-6-swe-6")
        rc, out = self.run_gc("--apply", pct="0", ahead=0)
        self.assertEqual(rc, 0, out)
        self.assertEqual(out[-1].split()[1:3], ["DONE", "removed=0"], "全部 < 2 小時：不刪")
        rc, out = self.run_gc("--apply", pct="0")
        self.assertEqual(rc, 0, out)
        self.assertTrue(out[-1].startswith("WT-TARGET-GC DONE removed=3 skipped=0 ") and out[-1].endswith("mode=pressure"), out[-1])
        for w in (unmerged, open_pr, fresh):
            self.assertFalse(self.has_target(w), w)
            self.assertTrue((w / "f").exists(), "原始碼保留")
        for w in (busy, fg, ommd):
            self.assertTrue(self.has_target(w), w)

    def test_pressure_gh_failure_not_fatal_but_herdr_is(self):
        w = self.wt("SA-1-swe-1")
        (self.t / "herdr-fail").write_text("")
        rc, out = self.run_gc("--apply", pct="0")
        self.assertEqual(rc, 1)
        self.assertTrue(out[-1].startswith("WT-TARGET-GC FAIL herdr"), out[-1])
        self.assertTrue(self.has_target(w))
        (self.t / "herdr-fail").unlink()
        (self.t / "gh-fail").write_text("")
        rc, out = self.run_gc("--apply", pct="0")
        self.assertEqual(rc, 0, out)
        self.assertFalse(self.has_target(w), "pressure 模式不需要 gh")

    def test_orphan_ommd_disregarded(self):
        """ppid＝1、exe＝該 worktree 自己的 target/*/ommd、無 pane → 不算使用中；其餘行程照舊 KEEP（2026-12-23）。"""
        orphan, child, foreign, paned = (self.wt(f"SA-{i}-swe-{i}") for i in range(1, 5))
        exe = lambda w: f"{w}/oh-my-moda/target/debug/ommd (deleted)"
        cli = lambda w: f"{w}/oh-my-moda/crates/oh-my-moda-cli"
        proc = self.fake_proc((101, cli(orphan), exe(orphan), 1), (102, cli(orphan), exe(orphan), 1),
                              (201, cli(child), exe(child), 4242),                 # ppid≠1：父行程還在
                              (301, cli(foreign), exe(orphan), 1),                 # exe 是別的 worktree 的 ommd
                              (302, f"{foreign}/x", "/usr/bin/ommd", 1),          # exe 不在 worktree 內
                              (401, cli(paned), exe(paned), 1))                    # 有 pane 在其中
        self.panes([str(paned / "oh-my-moda")])
        rc, out = self.run_gc(pct="0", WT_TARGET_GC_PROC=proc)
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.classes(out), {"SA-1-swe-1": "TARGET", "SA-2-swe-2": "KEEP", "SA-3-swe-3": "KEEP", "SA-4-swe-4": "KEEP"}, out)
        row = {pathlib.Path(x.split()[1]).name: x for x in out if x.startswith(("TARGET ", "KEEP "))}
        self.assertIn("忽略孤兒 ommd pid 101,102", row["SA-1-swe-1"])
        self.assertIn("行程的 cwd", row["SA-2-swe-2"])
        self.assertIn("行程的 cwd", row["SA-3-swe-3"])
        self.assertIn("herdr pane", row["SA-4-swe-4"])
        rc, out = self.run_gc("--apply", pct="0", WT_TARGET_GC_PROC=proc)
        self.assertTrue(out[-1].startswith("WT-TARGET-GC DONE removed=1 skipped=0 "), out)
        self.assertFalse(self.has_target(orphan))
        self.assertTrue(all(self.has_target(w) for w in (child, foreign, paned)))

    def test_alert_pct_shortens_idle(self):
        """磁碟 ≥ DISK_ALERT_PCT：閒置門檻 TARGET_IDLE_H（2）→ TARGET_ALERT_IDLE_H（0.75）。"""
        self.wt("SA-1-swe-1", merge=True)
        rc, out = self.run_gc(ahead=1 * H)
        self.assertIn("閒置門檻 2 小時", out[0])
        self.assertEqual(out[-1], "WT-TARGET-GC DRY target=0 keep=1 mode=normal")
        rc, out = self.run_gc(ahead=1 * H, alert="0")
        self.assertIn("閒置門檻 0.75 小時", out[0])
        self.assertEqual(out[-1], "WT-TARGET-GC DRY target=1 keep=0 mode=normal")
        rc, out = self.run_gc(ahead=0.5 * H, alert="0")
        self.assertEqual(out[-1], "WT-TARGET-GC DRY target=0 keep=1 mode=normal", "< 0.75 小時仍 KEEP")
        sys.path.append(str(SCRIPT.parent))
        import wt_target_gc as T
        old = {k: os.environ.pop(k, None) for k in ("DISK_ALERT_PCT", "TARGET_IDLE_H", "TARGET_ALERT_IDLE_H")}
        try:
            self.assertEqual((T.idle_hours(94.9), T.idle_hours(95.0), T.idle_hours(None)), (2, 0.75, 2))
            os.environ["TARGET_ALERT_IDLE_H"] = "0.5"
            self.assertEqual(T.idle_hours(99), 0.5)
        finally:
            for k, v in old.items():
                os.environ.pop(k, None) if v is None else os.environ.__setitem__(k, v)

    def git_tag_fail(self):
        """PATH 前置的 git 包裝：show-ref 查 refs/tags/* 一律 exit 128（模擬 tag 查詢失敗），其餘轉給真 git。"""
        real = subprocess.run(["sh", "-c", "command -v git"], capture_output=True, text=True, check=True).stdout.strip()
        (self.bin / "git").write_text(f'#!/bin/sh\ncase "$*" in *show-ref*refs/tags/*) exit 128 ;; esac\nexec {real} "$@"\n')
        (self.bin / "git").chmod(0o755)

    def test_released_backport(self):
        """GC-backport-target（2026-12-23）：*-backport-vX.Y.Z 在正式版 tag vX.Y.Z 存在時走一般規則；只有 rc tag、tag 查詢失敗 → 維持保護。"""
        rel, busy, rc_only, plain = (self.wt(n) for n in ("SA-1-backport-v1.0.0", "SA-2-backport-v1.0.0", "SA-3-backport-v2.0.0",
                                                         "SA-4-backport-v3.0.0"))
        self.g("tag", "v1.0.0")
        self.g("tag", "v2.0.0-rc.1")
        self.panes([str(busy / "oh-my-moda")])
        for pct, mode in (("101", "normal"), ("0", "pressure")):
            rc, out = self.run_gc(pct=pct)
            self.assertEqual(rc, 0, out)
            self.assertEqual(self.classes(out), {"SA-1-backport-v1.0.0": "TARGET", "SA-2-backport-v1.0.0": "KEEP"}, (mode, out))
            self.assertIn("正式版 v1.0.0 已出", next(x for x in out if "SA-1-backport" in x), mode)
        rc, out = self.run_gc(ahead=1 * H)
        self.assertEqual(self.classes(out)["SA-1-backport-v1.0.0"], "KEEP", "閒置門檻照舊")
        self.prs([("SA-1-backport-v1.0.0", "OPEN")])
        rc, out = self.run_gc()
        self.assertEqual(self.classes(out)["SA-1-backport-v1.0.0"], "KEEP", "normal 模式 OPEN PR 照舊 KEEP")
        self.prs([])
        self.git_tag_fail()
        rc, out = self.run_gc("--apply", pct="0")
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.classes(out), {}, "tag 查詢失敗 → 維持保護（不列）")
        self.assertTrue(all(self.has_target(w) for w in (rel, busy, rc_only, plain)), "tag 查詢失敗不刪")
        (self.bin / "git").unlink()
        rc, out = self.run_gc("--apply", pct="0")
        self.assertEqual(rc, 0, out)
        self.assertTrue(out[-1].startswith("WT-TARGET-GC DONE removed=1 skipped=0 "), out)
        self.assertFalse(self.has_target(rel))
        self.assertTrue((rel / "f").exists() and (rel / "SA-1-backport-v1.0.0").exists(), "原始碼保留")
        self.assertEqual(self.g("rev-parse", "--abbrev-ref", "HEAD", cwd=rel), "SA-1-backport-v1.0.0", "worktree／分支保留")
        self.assertTrue(all(self.has_target(w) for w in (busy, rc_only, plain)), "使用中／只有 rc tag／無 tag 不刪")

    def test_target_mtime_depth2(self):
        sys.path.append(str(SCRIPT.parent))
        import wt_target_gc as T
        w = self.wt("SA-1-swe-1")
        t = w / "oh-my-moda" / "target"
        (t / "debug" / "deps").mkdir()
        old = time.time() - 10 * H
        for p in (t, t / "debug", t / "debug" / "big", t / "debug" / "deps"):
            os.utime(p, (old, old))
        self.assertEqual(T.target_mtime(t), int(old))
        (t / "debug" / "deps" / "new.rlib").write_text("x")   # 編譯在 deps/ 產生新檔 → deps/ mtime 更新
        self.assertGreater(T.target_mtime(t), int(old) + 9 * H)

    def test_apply_refused_when_facts_fail(self):
        w = self.wt("SA-1-swe-1", merge=True)
        (self.t / "herdr-fail").write_text("")
        rc, out = self.run_gc("--apply")
        self.assertEqual(rc, 1)
        self.assertTrue(out[-1].startswith("WT-TARGET-GC FAIL herdr"), out[-1])
        self.assertTrue(self.has_target(w))
        (self.t / "herdr-fail").unlink()
        (self.t / "gh-fail").write_text("")
        rc, out = self.run_gc("--apply")
        self.assertEqual(rc, 1)
        self.assertIn("gh pr list 失敗", out[-1])
        self.assertTrue(self.has_target(w))


if __name__ == "__main__":
    unittest.main()
