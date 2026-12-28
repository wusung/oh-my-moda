"""scripts/py/sandbox_gc.py 的 unittest（推進器規則 16 (c)：閒置、沒人在用的 ommd-sandbox/ 頂層沙盒整個刪除；2026-12-20 磁碟 94%、沙盒 51G）。
暫存沙盒樹（--base）；herdr／gh 用假的（PATH 前置）；「行程 cwd」以真的 sleep 子行程模擬。
模式以 DISK_CLEAN_PCT 固定（101＝normal，0＝pressure），不受測試機實際磁碟用量影響。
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

SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "py" / "sandbox_gc.py"
FAKE_HERDR = """#!/bin/sh
[ -f "$FAKE_DIR/herdr-fail" ] && exit 1
case "$1 $2" in
  "pane list") cat "$FAKE_DIR/panes.json" ;;
  "tab list") echo '{"result":{"tabs":[]}}' ;;
  *) exit 1 ;;
esac
"""
H = 3600


class SandboxGc(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(os.path.realpath(self.tmp.name))
        self.t, self.root, self.base, self.bin = t, t / "repo", t / "ommd-sandbox", t / "bin"
        for d in (self.root, self.base, self.bin, t / "proc"):
            d.mkdir()
        (self.bin / "herdr").write_text(FAKE_HERDR)
        (self.bin / "herdr").chmod(0o755)
        (self.bin / "gh").write_text("#!/bin/sh\nexit 1\n")   # gh 失敗與沙盒回收無關
        (self.bin / "gh").chmod(0o755)
        self.panes([])
        self.now = time.time()
        self.procs = []

    def tearDown(self):
        for p in self.procs:
            p.kill()
            p.wait()
        self.tmp.cleanup()

    def panes(self, cwds):
        (self.t / "panes.json").write_text(json.dumps({"result": {"panes": [{"pane_id": f"p{i}", "cwd": c} for i, c in enumerate(cwds)]}}))

    def sandbox(self, name, hours, parent=None):
        """建沙盒（含子目錄與檔案），目錄本身與直接子項的 mtime 設為 hours 小時前。→ 路徑。"""
        d = (parent or self.base) / name
        (d / ".git").mkdir(parents=True)
        (d / "f").write_text(name)
        (d / ".git" / "HEAD").write_text("x")
        ts = self.now - hours * H
        for p in (d / ".git" / "HEAD", d / ".git", d / "f", d):
            os.utime(p, (ts, ts))
        return d

    def run_gc(self, *a, pct="101", **env):
        e = {"PATH": f"{self.bin}:/usr/bin:/bin", "HOME": str(self.t), "FAKE_DIR": str(self.t), "DISK_CLEAN_PCT": pct,
             "WT_SWEOMMD_PROC": str(self.t / "proc"), **env}
        r = subprocess.run([sys.executable, "-I", str(SCRIPT), "--root", str(self.root), "--base", str(self.base),
                            "--now", str(self.now), *a], capture_output=True, text=True, env=e, cwd=self.t, timeout=120)
        self.err = r.stderr
        return r.returncode, r.stdout.strip().splitlines()

    @staticmethod
    def classes(out):
        return {pathlib.Path(x.split()[1]).name: x.split()[0] for x in out if x.startswith(("DEL ", "KEEP "))}

    def test_classify_and_apply(self):
        old = self.sandbox("20261219-210724", 30)
        triage = self.sandbox("triage-rg-183645", 48)
        recent = self.sandbox("20261220-180000", 2)
        busy_proc = self.sandbox("qa-v09acc", 40)
        busy_pane = self.sandbox("triage-model", 40)
        brief = self.sandbox("qa-brief", 100)
        outside = self.sandbox("outside-target", 100, parent=self.t)
        (self.base / "link-out").symlink_to(outside)
        (self.base / "link-in").symlink_to(old)
        (self.base / "typescript").write_text("一般檔案不處理")
        os.utime(self.base / "typescript", (self.now - 100 * H,) * 2)
        FP.add(self.t / "proc", 301, comm="sleep", cmdline=("sleep", "300"), cwd=str(busy_proc), unreadable=("exe",))   # 假 /proc：qa-v09acc 被行程佔用，不讀本機行程
        self.panes([str(busy_pane)])
        rc, out = self.run_gc()
        self.assertEqual(rc, 0, out)
        self.assertTrue(out[0].startswith("MODE normal "), out[0])
        self.assertIn("保留 24 小時", out[0])
        self.assertEqual(self.classes(out), {"20261219-210724": "DEL", "triage-rg-183645": "DEL", "20261220-180000": "KEEP",
                                             "qa-v09acc": "KEEP", "triage-model": "KEEP", "qa-brief": "KEEP",
                                             "link-out": "KEEP", "link-in": "KEEP"}, out)
        self.assertRegex(out[-1], r"^SANDBOX-GC DRY remove=2 keep=6 size=[\d.]+G mode=normal$")
        self.assertTrue(old.exists() and triage.exists(), "乾跑不刪")
        rc, out = self.run_gc("--apply")
        self.assertEqual(rc, 0, out)
        self.assertRegex(out[-1], r"^SANDBOX-GC DONE removed=2 skipped=0 freed=[\d.]+G mode=normal$")
        self.assertFalse(old.exists() or triage.exists())
        for d in (recent, busy_proc, busy_pane, brief, outside):
            self.assertTrue((d / "f").exists(), d)
        self.assertTrue((self.base / "link-out").is_symlink() and (self.base / "link-in").is_symlink(), "符號連結本身也不刪")
        self.assertTrue((self.base / "typescript").exists())

    def test_unreadable_ommd_protects_only_its_sandbox(self):
        """D-187：讀不到 cwd／exe 的同使用者 ommd，PWD 在 held 內 → held KEEP（列 pid）；無關 free 照常 DEL。"""
        held, free = self.sandbox("qa-held", 40), self.sandbox("qa-free", 40)
        proc = self.t / "proc"
        FP.add(proc, 301, environ={"PWD": str(held)})
        rc, out = self.run_gc(WT_SWEOMMD_PROC=str(proc))
        self.assertEqual(rc, 0, out)
        self.assertEqual(self.classes(out), {"qa-held": "KEEP", "qa-free": "DEL"}, out)
        self.assertTrue(any("pid 301" in x for x in out), out)
        self.assertTrue(held.exists() and free.exists())

    def test_registered_ommd_protects_its_sandbox(self):
        """PR-834 review：cwd／exe／environ 都讀不到、以絕對路徑啟動的 ommd，依登記保護；登記讀不到時全部不刪並印原因。"""
        held, free = self.sandbox("qa-held", 40), self.sandbox("qa-free", 40)
        proc = self.t / "proc"
        FP.add(proc, 303, cmdline=("/home/u/.cargo/bin/ommd",), unreadable=("cwd", "exe", "environ"), start=77)
        reg = FP.register(self.t, 303, 77, held, "/home/u/.cargo/bin/ommd")
        rc, out = self.run_gc(WT_SWEOMMD_PROC=str(proc))
        self.assertEqual(self.classes(out), {"qa-held": "KEEP", "qa-free": "DEL"}, out)
        (reg / "303").write_text("broken\n")
        rc, out = self.run_gc("--apply", WT_SWEOMMD_PROC=str(proc))
        self.assertEqual(self.classes(out), {"qa-held": "KEEP", "qa-free": "KEEP"}, out)
        self.assertIn("格式錯誤", self.err)
        self.assertTrue(held.exists() and free.exists())

    def test_pane_evidence_kept_at_apply_recheck(self):
        """PR-796 review：刪除前重查也以 herdr pane cwd 作為證據（HERDR_PANE_ID→pane cwd）；規劃與重查結果一致。"""
        held = self.sandbox("qa-pane", 40)
        proc = self.t / "proc"
        FP.add(proc, 302, environ={"HERDR_PANE_ID": "wp1"})
        (self.t / "panes.json").write_text(json.dumps({"result": {"panes": [
            {"pane_id": "wp1", "tab_id": "t1", "cwd": str(held)}]}}), encoding="utf-8")
        rc, out = self.run_gc(WT_SWEOMMD_PROC=str(proc))
        self.assertEqual(self.classes(out), {"qa-pane": "KEEP"}, out)
        rc, out = self.run_gc("--apply", WT_SWEOMMD_PROC=str(proc))
        self.assertEqual(self.classes(out), {"qa-pane": "KEEP"}, out)
        self.assertTrue(held.exists())

    def test_newest_mtime_one_level_down(self):
        d = self.sandbox("20261219-000000", 30)
        os.utime(d / ".git", (self.now - H, self.now - H))   # 例：沙盒內剛 commit
        rc, out = self.run_gc()
        self.assertEqual(self.classes(out), {"20261219-000000": "KEEP"}, out)

    def test_pressure_shortens_retention(self):
        d = self.sandbox("20261220-100000", 10)
        rc, out = self.run_gc()
        self.assertEqual(self.classes(out), {"20261220-100000": "KEEP"}, "normal：< 24 小時保留")
        rc, out = self.run_gc(pct="0")
        self.assertTrue(out[0].startswith("MODE pressure ") and "保留 6 小時" in out[0], out[0])
        self.assertEqual(self.classes(out), {"20261220-100000": "DEL"}, out)
        rc, out = self.run_gc(SANDBOX_KEEP_H="5")
        self.assertEqual(self.classes(out), {"20261220-100000": "DEL"}, "SANDBOX_KEEP_H 可調")
        rc, out = self.run_gc(SANDBOX_GC_KEEP_RE="^2026")
        self.assertEqual(self.classes(out)["20261220-100000"], "KEEP", "SANDBOX_GC_KEEP_RE 可調")
        self.assertTrue(d.exists())

    def test_cap_on_stamped_sandboxes(self):
        """時間戳沙盒最新 3 個以外：閒置 ≥ 2 小時就刪（normal 模式也是）；使用中、剛動過、其他名稱不受上限影響。"""
        names = [f"20261227-0{i}0000" for i in range(1, 8)]
        for n in names:
            self.sandbox(n, 3)
        fresh, busy = names[0], self.base / names[1]
        os.utime(self.base / fresh / "f", (self.now - H,) * 2)
        proc = self.t / "proc"   # 假 /proc：不受本機執行中的 ommd 影響
        FP.add(proc, 306, comm="sleep", cmdline=("sleep", "300"), cwd=busy, exe="/usr/bin/sleep", unreadable=())
        env = {"WT_SWEOMMD_PROC": str(proc)}
        other = self.sandbox("qa-other", 3)
        (self.base / "20261227-990000").symlink_to(other)
        want = {n: "KEEP" for n in names[4:] + names[:2]} | {names[2]: "DEL", names[3]: "DEL"}
        rc, out = self.run_gc(**env)
        self.assertEqual(self.classes(out), want | {"qa-other": "KEEP", "20261227-990000": "KEEP"}, out)
        rc, out = self.run_gc("--stamps-only", SANDBOX_KEEP_MAX="0", SANDBOX_CAP_IDLE_H="0", **env)
        self.assertEqual({n for n, c in self.classes(out).items() if c == "KEEP"}, {names[1], "20261227-990000"}, "--stamps-only 不列其他名稱")
        rc, out = self.run_gc("--apply", **env)
        self.assertRegex(out[-1], r"^SANDBOX-GC DONE removed=2 ")
        self.assertEqual({n for n in names if (self.base / n).exists()}, {n for n, c in want.items() if c == "KEEP"})
        self.assertTrue(other.exists())

    def test_regress_pinned_ommd_does_not_block_all(self):
        """回歸固定執行檔（沒有登記、環境讀不到）不涵蓋所有沙盒；一般 ommd 沒有登記時照舊全部不刪。"""
        free = self.sandbox("qa-free", 40)
        proc = self.t / "proc"
        FP.add(proc, 304, cmdline=("/tmp/regress-pin-ab12/ommd", "x"), unreadable=("cwd", "exe", "environ"), start=1)
        rc, out = self.run_gc(WT_SWEOMMD_PROC=str(proc))
        self.assertEqual(self.classes(out), {"qa-free": "DEL"}, out)
        FP.add(proc, 305, cmdline=("/home/u/.cargo/bin/ommd",), unreadable=("cwd", "exe", "environ"), start=1)
        rc, out = self.run_gc("--apply", WT_SWEOMMD_PROC=str(proc))
        self.assertEqual(self.classes(out), {"qa-free": "KEEP"}, out)
        self.assertTrue(free.exists())

    def test_apply_refused_when_herdr_fails(self):
        d = self.sandbox("20261219-210724", 30)
        (self.t / "herdr-fail").write_text("")
        rc, out = self.run_gc()
        self.assertEqual(rc, 0)
        self.assertTrue(any(x.startswith("WARN herdr") for x in out), out)
        rc, out = self.run_gc("--apply")
        self.assertEqual(rc, 1)
        self.assertTrue(out[-1].startswith("SANDBOX-GC FAIL herdr"), out[-1])
        self.assertTrue(d.exists())

    def test_missing_base(self):
        e = {"PATH": f"{self.bin}:/usr/bin:/bin", "FAKE_DIR": str(self.t)}
        r = subprocess.run([sys.executable, "-I", str(SCRIPT), "--root", str(self.root), "--base", str(self.t / "none"), "--apply"],
                           capture_output=True, text=True, env=e, timeout=60)
        self.assertEqual((r.returncode, r.stdout.strip()), (0, f"SANDBOX-GC SKIP {self.t / 'none'} 不存在"))


if __name__ == "__main__":
    unittest.main()
