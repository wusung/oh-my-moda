"""scripts/py/tmp_gc.py 的 unittest（推進器規則 16 (d)：/tmp 閒置 ommd-* 測試殘留回收＋閒置大檔只通知；2026-12-23 TMP-tmpfs-memory）。
暫存目錄模擬 /tmp 根；/proc 掃描以注入函式模擬（refs_fn）；大檔以稀疏檔模擬（truncate，不占空間）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

PY = pathlib.Path(__file__).resolve().parents[1] / "py"
sys.path.append(str(PY))
sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import fake_proc as FP  # noqa: E402
import tmp_gc as T  # noqa: E402
import ommd_active as OA  # noqa: E402

H = 3600


class Ctx:
    def __init__(self):
        self.lines = []

    def log(self, tag, msg):
        self.lines.append(f"[{tag}] {msg}")


class TmpGc(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.t = pathlib.Path(os.path.realpath(self.td.name))
        # 隔離 ommd 登記：HOME 指向暫存目錄，不讀真實使用者的登記
        self.home = self.t / "home"
        self.home.mkdir()
        self.oldhome = os.environ.get("HOME")
        self.oldxdg = os.environ.pop("XDG_STATE_HOME", None)   # 登記路徑：XDG_STATE_HOME 未設時用 HOME/.local/state
        os.environ["HOME"] = str(self.home)
        self.tmp = self.t / "tmp"
        self.out = self.t / "outside"
        self.tmp.mkdir()
        self.out.mkdir()
        self.now = time.time()
        self.refs = set()
        self.saved = {k: os.environ.pop(k) for k in list(os.environ) if k.startswith(("TMP_GC_", "TMP_BIG_"))}

    def tearDown(self):
        os.environ.update(self.saved)
        if self.oldhome is None:
            os.environ.pop("HOME", None)
        else:
            os.environ["HOME"] = self.oldhome
        if self.oldxdg is not None:
            os.environ["XDG_STATE_HOME"] = self.oldxdg
        self.td.cleanup()

    # ── ommd 登記（D-187）：假 /proc（<proc>/<pid>/stat）＋登記檔，不讀真實行程 ──
    def fake_proc(self, pid, start):
        d = self.t / "proc" / str(pid)
        d.mkdir(parents=True, exist_ok=True)
        (d / "stat").write_text(f"{pid} (ommd) " + " ".join(["S"] + ["0"] * 18 + [str(start)]) + "\n")
        return self.t / "proc"

    def register(self, pid, start, *paths):   # 列：cwd，再 exe（與 Rust active_registry 相同）
        d = self.home / ".local/state/oh-my-moda/active"
        d.mkdir(parents=True, exist_ok=True)
        (d / str(pid)).write_bytes("".join(f"{start}\t{p}\n" for p in paths).encode())

    def run_reg(self, proc):
        lines = []
        res = T.run(self.tmp, self.now, True, refs_fn=lambda _t: (set(), []),
                    reg_fn=lambda: OA.live_paths(proc=str(proc)), emit=lines.append)
        return res, lines

    def age(self, p, hours):
        t = self.now - hours * H
        os.utime(p, (t, t), follow_symlinks=False)

    def mkdir(self, name, hours, files=("a",)):
        d = self.tmp / name
        d.mkdir(parents=True)
        for f in files:
            (d / f).write_text("x")
            self.age(d / f, hours)
        self.age(d, hours)
        return d

    def big(self, rel, mb, hours):
        p = self.tmp / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        with open(p, "wb") as f:
            f.truncate(mb * 1024 * 1024)
        self.age(p, hours)
        return p

    def run_gc(self, apply=True, refs=None):
        lines = []
        res = T.run(self.tmp, self.now, apply, refs_fn=refs or (lambda _t: (set(self.refs), [])), emit=lines.append, reg_fn=lambda: [])
        return res, lines

    def test_old_unused_deleted_new_kept(self):
        old, new = self.mkdir("ommd-test-home-1", 7), self.mkdir("ommd-test-home-2", 1)
        res, lines = self.run_gc()
        self.assertFalse(old.exists(), lines)
        self.assertTrue(new.exists())
        self.assertEqual((res["removed"], res["keep"]), (1, 1))

    def test_recent_child_mtime_keeps(self):
        d = self.mkdir("ommd-d180-x", 10)
        self.age(d / "a", 0.5)   # 直接子項剛改過：目錄本身 mtime 舊也保留
        self.run_gc()
        self.assertTrue(d.exists())

    def test_in_use_kept(self):
        d = self.mkdir("ommd-sa049-home", 10, files=("a", "b"))
        (d / "sub").mkdir()
        self.refs = {str(d / "sub" / "open.log")}   # 行程開著其內深層檔案（cwd／exe／fd 同一判定）
        res, lines = self.run_gc()
        self.assertTrue(d.exists())
        self.assertIn("有行程", "\n".join(lines))

    def test_non_prefix_and_other_owner_kept(self):
        other = self.mkdir("pmbin-d195", 10)
        lookalike = self.mkdir("xommd-test", 10)
        res, lines = self.run_gc()
        self.assertTrue(other.exists() and lookalike.exists())
        self.assertEqual(lines, [])
        d = self.mkdir("ommd-test-home-9", 10)
        res = T.run(self.tmp, self.now, True, refs_fn=lambda _t: (set(), []), uid=os.getuid() + 1, emit=lambda _m: None, reg_fn=lambda: [])
        self.assertTrue(d.exists(), "擁有者不是目前使用者不刪")

    def test_symlink_not_followed(self):
        target = self.out / "keep-me"
        target.mkdir()
        (target / "data").write_text("x")
        link = self.tmp / "ommd-link"
        link.symlink_to(target)
        self.age(link, 10)
        inner = self.mkdir("ommd-test-home-3", 10)
        (inner / "esc").symlink_to(target)
        self.age(inner / "esc", 10)
        self.age(inner, 10)
        self.run_gc()
        self.assertFalse(os.path.lexists(link), "符號連結本身刪除")
        self.assertFalse(inner.exists())
        self.assertTrue((target / "data").exists(), "不跟隨、不刪目標")

    def test_cap_and_proc_failure(self):
        for i in range(5):
            self.mkdir(f"ommd-test-home-{i}", 10)
        os.environ["TMP_GC_MAX"] = "3"
        res, _ = self.run_gc()
        self.assertEqual((res["removed"], res["keep"]), (3, 2))
        res, _ = self.run_gc(refs=lambda _t: None)
        self.assertTrue(res["fail"])
        self.assertEqual(len(list(self.tmp.iterdir())), 2, "/proc 掃描失敗不刪")

    def test_shared_product_roots_kept(self):
        # /tmp/ommd-<uid>：深層 scratchpad 剛寫入、上兩層 mtime 舊、無 refs → 保留（PR-711 review）
        root = self.mkdir(f"ommd-{os.getuid()}", 10, files=())
        sp = root / "proj" / "sess-1" / "scratchpad"
        sp.mkdir(parents=True)
        (sp / "note.txt").write_text("x")
        for p in (sp, sp.parent, root / "proj", root):
            self.age(p, 10)
        old_root = self.mkdir("ommd-1234", 30)   # 整棵都舊也不刪
        tr = self.mkdir("ommd-0f8fad5b-d9cb-469f-a165-70867728950e", 30, files=())
        (tr / "tool-results").mkdir()
        self.age(tr / "tool-results", 30)
        self.age(tr, 30)
        res, lines = self.run_gc()
        for p in (sp / "note.txt", old_root, tr / "tool-results"):
            self.assertTrue(p.exists(), lines)
        self.assertEqual((res["removed"], res["keep"]), (0, 3))
        self.assertIn("產品共用項目", "\n".join(lines))

    def test_settings_override_kept(self):
        # ommd --settings '<JSON>' 寫的 <TMP>/ommd-settings-override.json，session 中途重讀（PR-711 review 第 3 輪）
        p = self.tmp / "ommd-settings-override.json"
        p.write_text("{}")
        self.age(p, 30)
        other = self.tmp / "ommd-settings-override.json.bak"
        other.write_text("{}")
        self.age(other, 30)
        res, lines = self.run_gc()
        self.assertTrue(p.exists(), lines)
        self.assertFalse(other.exists(), "只保留完全同名")
        self.assertEqual((res["removed"], res["keep"]), (1, 1))

    def test_deep_recent_write_keeps(self):
        d = self.mkdir("ommd-test-home-deep", 10)
        deep = d / "x" / "y"
        deep.mkdir(parents=True)
        (deep / "f").write_text("x")   # 深層剛寫入
        self.age(deep, 10)
        self.age(deep.parent, 10)
        self.age(d, 10)
        self.run_gc()
        self.assertTrue((deep / "f").exists(), "遞迴最新 mtime 未滿閒置門檻不刪")

    def test_refresh_failure_stops(self):
        for i in range(4):
            self.mkdir(f"ommd-test-home-{i}", 10)
        calls = []

        def refs(_t):
            calls.append(1)
            return (set(), []) if len(calls) == 1 else None
        old = T.REFRESH
        T.REFRESH = 2
        try:
            res, _ = self.run_gc(refs=refs)
        finally:
            T.REFRESH = old
        self.assertTrue(res["fail"])
        self.assertEqual(res["removed"], 1)
        self.assertEqual(len(list(self.tmp.iterdir())), 3, "中途重掃失敗即停止刪除")

    def test_refresh_rejudges_current(self):
        ds = [self.mkdir(f"ommd-test-home-{i}", 10) for i in range(3)]
        calls = []

        def refs(_t):
            calls.append(1)
            return ((set(), []) if len(calls) == 1 else ({str(ds[1] / "a")}, []))   # 重掃時第 2 項剛被使用
        old = T.REFRESH
        T.REFRESH = 2
        try:
            res, lines = self.run_gc(refs=refs)
        finally:
            T.REFRESH = old
        self.assertFalse(res["fail"])
        self.assertTrue(ds[1].exists(), lines)
        self.assertFalse(ds[0].exists() or ds[2].exists())
        self.assertEqual((res["removed"], res["keep"]), (2, 1))

    def test_big_inside_ommd_protected(self):
        inner = self.big("ommd-pmbin-x/bin/ommd", 150, 10)
        self.age(inner.parent, 10)
        self.age(self.tmp / "ommd-pmbin-x", 10)
        top = self.big("ommd-big.bin", 150, 10)
        res, lines = self.run_gc()
        self.assertTrue(inner.exists() and top.exists(), lines)
        self.assertEqual(res["removed"], 0)
        self.assertEqual(sorted(p for _, p in res["big"]), sorted([str(inner), str(top)]), "大檔仍通知")

    def test_dry_run_deletes_nothing(self):
        d = self.mkdir("ommd-test-home-1", 10)
        res, lines = self.run_gc(apply=False)
        self.assertTrue(d.exists())
        self.assertEqual(res["removed"], 1)
        self.assertTrue(lines[0].startswith("DEL "))

    def test_big_files_warn_only(self):
        old = self.big("pmbin-main314", 150, 3)
        deep = self.big("d164-a/x/y/ommd", 260, 3)   # 深度 4
        too_deep = self.big("a/b/c/d/ommd", 260, 3)   # 深度 5：不列
        fresh = self.big("sa-135/om/ommd-d135", 260, 1)
        small = self.big("small.bin", 50, 3)
        used = self.big("d137bp/ommd-fixed", 260, 3)
        (self.tmp / "biglink").symlink_to(old)
        self.refs = {str(used)}
        res, lines = self.run_gc()
        got = [p for _, p in res["big"]]
        self.assertEqual(sorted(got), sorted([str(old), str(deep)]))
        for p in (old, deep, too_deep, fresh, small, used):
            self.assertTrue(p.exists(), "大檔只警告不刪")
        ctx = Ctx()
        push = T.pump(ctx, self.now, tmp=str(self.tmp), refs_fn=lambda _t: ({str(used)}, []), reg_fn=lambda: [])
        self.assertEqual(len(push), 1)
        k, cd, pane, msg = push[0]
        self.assertEqual((k, cd, pane), ("tmp-big", 3600, "wD:p12"))
        self.assertIn(str(deep), msg)
        self.assertIn("ommd-sandbox", msg)
        self.assertRegex(ctx.lines[0], r"^\[gc\] TMP removed=0 keep=0 skipped=0 big=2 pct=\d+%$")

    def test_pump_no_big_no_push(self):
        self.mkdir("ommd-test-home-1", 10)
        ctx = Ctx()
        self.assertEqual(T.pump(ctx, self.now, tmp=str(self.tmp), refs_fn=lambda _t: (set(), []), reg_fn=lambda: []), [])
        self.assertIn("removed=1", ctx.lines[0])

    def test_proc_refs_sees_own_child(self):
        d = self.mkdir("ommd-test-home-cwd", 10)
        p = subprocess.Popen(["sleep", "30"], cwd=d)
        try:
            refs, _unk = T.proc_refs(self.tmp)
            self.assertIsNotNone(refs)
            self.assertIn(str(d), refs)
        finally:
            p.kill()
            p.wait()

    def fake_proc_gc(self, *procs):
        """假 /proc（D-187）：procs＝(pid, kwargs)；→ 假 /proc 路徑。"""
        f = self.t / "proc"
        f.mkdir()
        for pid, kw in procs:
            FP.add(f, pid, **kw)
        return f

    def test_unknown_with_evidence_keeps_only_its_path(self):
        held = self.mkdir("ommd-held-home", 10)
        free = self.mkdir("ommd-free-home", 10)
        f = self.fake_proc_gc((500, {"environ": {"PWD": str(held / "sub")}}))
        lines = []
        res = T.run(self.tmp, self.now, True, refs_fn=lambda t: T.proc_refs(t, proc=str(f)), emit=lines.append, reg_fn=lambda: [])
        self.assertTrue(held.exists(), "讀不到 cwd／exe 的行程 PWD 在其中 → 不刪")
        self.assertFalse(free.exists(), "無關目錄照常回收")
        self.assertEqual(res["unknown"], [500])
        self.assertTrue(any(ln.startswith("UNKNOWN pid=500 ") for ln in lines), lines)
        self.assertTrue(any(ln.startswith("KEEP ") and "pid 500" in ln for ln in lines), lines)
        self.assertEqual((res["removed"], res["keep"]), (1, 1))

    def test_unknown_cmdline_path_protects(self):
        d = self.mkdir("ommd-settings-x", 10)
        f = self.fake_proc_gc((501, {"cmdline": ("ommd", "--data", str(d / "cfg.json"))}))
        res = T.run(self.tmp, self.now, True, refs_fn=lambda t: T.proc_refs(t, proc=str(f)), emit=lambda _m: None, reg_fn=lambda: [])
        self.assertTrue(d.exists())
        self.assertEqual(res["removed"], 0)

    def test_unlocated_unknown_keeps_everything(self):
        d = self.mkdir("ommd-test-home-u", 10)
        f = self.fake_proc_gc((502, {"cmdline": ("ommd",)}))   # 無 cwd／exe 證據、無 PWD：無法定位 → 全部保留
        res = T.run(self.tmp, self.now, True, refs_fn=lambda t: T.proc_refs(t, proc=str(f)), emit=lambda _m: None, reg_fn=lambda: [])
        self.assertTrue(d.exists())
        self.assertEqual((res["removed"], res["unknown"]), (0, [502]))

    def test_readable_known_process_still_uses_links(self):
        d = self.mkdir("ommd-test-home-k", 10)
        other = self.t / "elsewhere"
        other.mkdir()
        f = self.fake_proc_gc((503, {"unreadable": (), "cwd": str(other), "exe": str(other / "x")}))
        res = T.run(self.tmp, self.now, True, refs_fn=lambda t: T.proc_refs(t, proc=str(f)), emit=lambda _m: None, reg_fn=lambda: [])
        self.assertFalse(d.exists())
        self.assertEqual(res["unknown"], [])

    def test_unlocated_non_ommd_does_not_block(self):
        d = self.mkdir("ommd-test-home-s", 10)
        f = self.fake_proc_gc((506, {"comm": "sshd-session", "cmdline": ("sshd-session",)}))   # 系統守護程序：無證據不涵蓋
        lines = []
        res = T.run(self.tmp, self.now, True, refs_fn=lambda t: T.proc_refs(t, proc=str(f)), emit=lines.append, reg_fn=lambda: [])
        self.assertFalse(d.exists())
        self.assertEqual(res["unknown"], [506])
        self.assertTrue(any(ln.startswith("UNKNOWN pid=506 ") for ln in lines), lines)

    def test_pump_log_names_unknown_pid(self):
        self.mkdir("ommd-test-home-p", 10)
        ctx = Ctx()
        f = self.fake_proc_gc((504, {"environ": {"PWD": "/nowhere-else"}}))
        T.pump(ctx, self.now, tmp=str(self.tmp), refs_fn=lambda t: T.proc_refs(t, proc=str(f)), reg_fn=lambda: [])
        self.assertIn("unknown=504", ctx.lines[0])

    def test_proc_refs_seen_unknown_is_not_failure(self):
        f = self.fake_proc_gc((505, {}))
        got = T.proc_refs(self.tmp, proc=str(f))
        self.assertIsNotNone(got)
        self.assertEqual([u.pid for u in got[1]], [505])

    def test_cli_dry(self):
        self.mkdir("ommd-test-home-1", 10)
        r = subprocess.run([sys.executable, "-I", str(PY / "tmp_gc.py"), "--tmp", str(self.tmp), "--now", str(self.now)],
                           capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertRegex(r.stdout.splitlines()[-1], r"^TMP-GC DRY removed=1 keep=0 skipped=0 big=0 pct=\d+%$")
        self.assertTrue((self.tmp / "ommd-test-home-1").exists())

    # R1：ommd 執行中（登記存活、pid_start 相符）→ 其工作目錄不刪
    def test_registry_live_ommd_cwd_kept(self):
        old = self.mkdir("ommd-test-home-r1", 7)
        self.register(4242, 777, old)
        res, lines = self.run_reg(self.fake_proc(4242, 777))
        self.assertTrue(old.exists(), lines)
        self.assertEqual((res["removed"], res["keep"], res["fail"]), (0, 1, ""))

    # R6：登記的 exe 在 TMP 內、pid 存活、pid_start 相符（cwd 在別處）→ 該 TMP 目錄不刪
    def test_registry_live_ommd_exe_kept(self):
        old = self.mkdir("ommd-test-home-r6", 7)
        self.register(4242, 777, self.t / "elsewhere", old / "bin" / "ommd")
        res, lines = self.run_reg(self.fake_proc(4242, 777))
        self.assertTrue(old.exists(), lines)
        self.assertEqual((res["removed"], res["keep"], res["fail"]), (0, 1, ""))

    # R2：沒有登記目錄 → 與改動前相同，閒置目錄照刪
    def test_no_registry_deletes_as_before(self):
        old = self.mkdir("ommd-test-home-r2", 7)
        res, _ = self.run_gc()
        self.assertFalse(old.exists())
        self.assertEqual((res["removed"], res["fail"]), (1, ""))

    # R3：pid 存在但 pid_start 不符（pid 被重用）→ 不視為使用中，照舊清除
    def test_registry_pid_reuse_not_in_use(self):
        old = self.mkdir("ommd-test-home-r3", 7)
        self.register(4242, 999, old)
        res, lines = self.run_reg(self.fake_proc(4242, 777))
        self.assertFalse(old.exists(), lines)
        self.assertEqual((res["removed"], res["fail"]), (1, ""))

    # R4：登記目錄不可讀（此處以「非目錄」模擬）→ 不刪、回報原因
    def test_registry_unreadable_fails_closed(self):
        old = self.mkdir("ommd-test-home-r4", 7)
        base = self.home / ".local/state/oh-my-moda"
        base.mkdir(parents=True)
        (base / "active").write_text("not a directory")
        res, lines = self.run_reg(self.fake_proc(4242, 777))
        self.assertTrue(old.exists(), lines)
        self.assertEqual(res["removed"], 0)
        self.assertIn("ommd 登記讀取失敗", res["fail"])

    # R4b：登記檔格式錯誤 → 同樣失敗關閉
    def test_registry_malformed_fails_closed(self):
        old = self.mkdir("ommd-test-home-r4b", 7)
        (self.home / ".local/state/oh-my-moda/active").mkdir(parents=True)
        (self.home / ".local/state/oh-my-moda/active/4242").write_text("garbage\n")
        res, lines = self.run_reg(self.fake_proc(4242, 777))
        self.assertTrue(old.exists(), lines)
        self.assertIn("格式錯誤", res["fail"])


if __name__ == "__main__":
    unittest.main()