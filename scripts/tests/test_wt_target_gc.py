"""scripts/py/wt_target_gc.py 的 unittest（推進器規則 16 (c)：已合入／PR 已關閉、閒置 worktree 只刪 target/；2026-12-20 根檔案系統 100%）。
真 git（暫存 repo＋oh-my-moda-wt 下的 worktree）；herdr／gh 用假的（PATH 前置）。「閒置」以 --now 推到未來模擬。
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

    def run_gc(self, *a, ahead=48 * H):
        e = {"PATH": f"{self.bin}:/usr/bin:/bin", "HOME": str(self.t), "FAKE_DIR": str(self.t)}
        r = subprocess.run([sys.executable, "-I", str(SCRIPT), "--root", str(self.root), "--wtd", str(self.wtd),
                            "--now", str(time.time() + ahead), *a], capture_output=True, text=True, env=e, cwd=self.t, timeout=120)
        return r.returncode, r.stdout.strip().splitlines()

    def has_target(self, w):
        return (w / "oh-my-moda" / "target").exists()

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
        act = {pathlib.Path(x.split()[1]).name: x.split()[0] for x in out[:-1] if not x.startswith("WARN")}
        self.assertEqual(rc, 0, out)
        self.assertEqual(act, {"SA-1-swe-1": "TARGET", "SA-2-swe-2": "TARGET", "SA-3-swe-3": "TARGET", "SA-4-swe-4": "KEEP",
                               "SA-5-swe-5": "KEEP", "SA-6-swe-6": "KEEP", "SA-7-swe-7": "TARGET"}, out)
        self.assertEqual(out[-1], "WT-TARGET-GC DRY target=4 keep=3")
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
        rc, out = self.run_gc(ahead=0)
        self.assertIn("< 24 小時", out[0])
        self.assertEqual(out[-1], "WT-TARGET-GC DRY target=0 keep=1")
        w = self.wt("SA-2-swe-2", merge=True)
        real = self.t / "elsewhere"
        (w / "oh-my-moda" / "target").rename(real)
        (w / "oh-my-moda" / "target").symlink_to(real)
        rc, out = self.run_gc("--apply")
        self.assertTrue(any("SA-2-swe-2" in x and x.startswith("KEEP") and "符號連結" in x for x in out), out)
        self.assertTrue((real / "debug" / "big").exists(), "不跟隨符號連結")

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
