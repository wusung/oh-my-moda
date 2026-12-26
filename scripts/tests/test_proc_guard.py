"""scripts/py/proc_guard.py 的 unittest（D-187：讀不到 cwd／exe 的同使用者行程；假 /proc，不碰真行程）。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_proc_guard.py'
"""
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

PY = pathlib.Path(__file__).resolve().parents[1] / "py"
sys.path.append(str(PY))
sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import fake_proc as FP  # noqa: E402
import proc_guard as PG  # noqa: E402

SCRIPT = PY / "proc_guard.py"


class ProcGuard(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.t = pathlib.Path(os.path.realpath(self.td.name))
        self.proc = self.t / "proc"
        self.proc.mkdir()
        self.wt = self.t / "wt" / "A-1"
        env = mock.patch.dict(os.environ, {"HOME": str(self.t / "home")})   # 不讀這台機器真正的登記
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop("XDG_STATE_HOME", None)

    def tearDown(self):
        self.td.cleanup()

    HIDDEN = ("cwd", "exe", "environ")

    def hidden(self, pid, *argv, start=77):
        FP.add(self.proc, pid, cmdline=argv or ("/home/u/.cargo/bin/ommd",), unreadable=self.HIDDEN, start=start)

    def test_registered_directories_are_evidence(self):
        """PR-834 review：絕對路徑啟動、cwd／exe／environ 都讀不到，只有登記說得出它在哪裡。"""
        self.hidden(520)
        FP.register(self.t / "home", 520, 77, self.wt / "oh-my-moda", "/home/u/.cargo/bin/ommd")
        for u in (PG.probe(self.proc / "520"), *PG.unknowns(str(self.proc))):
            self.assertTrue(u.covers(self.wt))
            self.assertFalse(u.covers(self.t / "other"))

    def test_unregistered_ommd_covers_everything(self):
        self.hidden(521)
        FP.register(self.t / "home", 521, 1, self.wt)   # pid 被重用：登記不屬於這個行程
        u = PG.probe(self.proc / "521")
        self.assertTrue(u.covers(self.t / "other"))
        self.assertIn("原因=沒有登記", u.line())

    def test_development_build_only_covers_its_worktree(self):
        for pid, exe in ((522, "target/debug/ommd"), (523, "target/x86_64-unknown-linux-gnu/release/ommd")):
            self.hidden(pid, str(self.wt / exe))
            u = PG.probe(self.proc / str(pid))
            self.assertTrue(u.covers(self.wt), exe)
            self.assertFalse(u.covers(self.t / "other"), exe)

    def test_broken_entry_of_a_live_process_covers_everything(self):
        self.hidden(524)
        FP.register(self.t / "home", 524, 77, text="unparseable\n")
        for u in (PG.probe(self.proc / "524"), PG.unknowns(str(self.proc))[0]):
            self.assertTrue(u.covers(self.t / "other"))
            self.assertIn("格式錯誤", u.line())

    def test_broken_entry_of_a_dead_process_is_ignored(self):
        FP.register(self.t / "home", 525, 77, text="77\t/a\nexe\t/b\n")
        self.assertEqual(PG.unknowns(str(self.proc)), [])

    def test_unreadable_registry_covers_everything(self):
        d = FP.register(self.t / "home", 526, 77, self.wt)
        d.chmod(0)
        try:
            u = PG.unknowns(str(self.proc))
        finally:
            d.chmod(0o700)
        self.assertTrue(PG.covering(u, self.t / "other"))
        self.assertIn("讀不到", u[0].line())

    def test_unreadable_same_uid_ommd_with_pwd_evidence(self):
        FP.add(self.proc, 500, environ={"PWD": str(self.wt / "oh-my-moda")})
        u = PG.probe(self.proc / "500")
        self.assertIsNotNone(u)
        self.assertTrue(u.ommd)
        self.assertTrue(u.covers(self.wt))
        self.assertFalse(u.covers(self.wt / "oh-my-moda" / "target"), "證據在候選之下（PWD=oh-my-moda）→ 不涵蓋其上層以外的 target 子路徑")
        self.assertFalse(u.covers(self.t / "wt" / "A-2"))
        self.assertTrue(u.covers(self.t / "wt"), "候選是證據的上層（行程在其內）→ 涵蓋")

    def test_unlistable_proc_covers_everything(self):
        """PR-796 review：/proc 不可列舉 → 哨兵涵蓋所有路徑（fail closed），不得回 []。"""
        u = PG.unknowns(str(self.t / "no-such-proc"))
        self.assertEqual(len(u), 1)
        self.assertTrue(PG.covering(u, "/any/where/worktree"))

    def test_readable_process_not_unknown(self):
        FP.add(self.proc, 501, unreadable=(), cwd=str(self.wt), exe="/usr/bin/x")
        self.assertIsNone(PG.probe(self.proc / "501"))

    def test_other_uid_ignored(self):
        FP.add(self.proc, 502, uid=os.getuid() + 1)
        self.assertIsNone(PG.probe(self.proc / "502"))

    def test_kernel_thread_no_cmdline_ignored(self):
        FP.add(self.proc, 503, cmdline=())
        self.assertIsNone(PG.probe(self.proc / "503"))

    def test_missing_stat_is_gone(self):
        d = FP.add(self.proc, 504)
        (d / "stat").unlink()
        self.assertIsNone(PG.probe(d))

    def test_unlocated_ommd_covers_all_unlocated_other_covers_none(self):
        FP.add(self.proc, 505, cmdline=("ommd",))
        FP.add(self.proc, 506, comm="sshd-session", cmdline=("sshd-session",))
        unk = {u.pid: u for u in PG.unknowns(str(self.proc))}
        self.assertEqual(sorted(unk), [505, 506])
        self.assertTrue(unk[505].covers(self.wt))
        self.assertFalse(unk[506].covers(self.wt))
        self.assertIn("無，無法定位", unk[506].line())

    def test_argv_path_and_pane_evidence(self):
        FP.add(self.proc, 507, cmdline=("ommd", f"--settings={self.wt}/x.json"), environ={"HERDR_PANE_ID": "wD:p7"})
        u = PG.unknowns(str(self.proc), pane_cwds={"wD:p7": [str(self.wt)]})[0]
        self.assertEqual(u.pid, 507)
        self.assertTrue(u.covers(self.wt))
        self.assertEqual(PG.unknowns(str(self.proc))[0].covers(self.wt), True, "無 pane 表時仍有 argv 證據")
        self.assertFalse(PG.unknowns(str(self.proc))[0].covers(self.t / "other"))

    def test_home_like_evidence_does_not_cover_children(self):
        FP.add(self.proc, 508, environ={"PWD": str(self.t), "HOME": str(self.t)})
        u = PG.probe(self.proc / "508")
        self.assertFalse(u.covers(self.wt), "證據是候選的上層（家目錄）不涵蓋其下的 worktree")

    def test_cli_covers_and_list(self):
        FP.add(self.proc, 509, environ={"PWD": str(self.wt)})
        FP.add(self.proc, 510, comm="sshd-session", cmdline=("sshd-session",))
        FP.add(self.proc, 511, cmdline=("ommd",))
        paths = f"{self.wt}\n{self.t / 'other'}\n"
        r = subprocess.run([sys.executable, "-I", str(SCRIPT), "covers", "--proc", str(self.proc)], input=paths,
                           capture_output=True, text=True, timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        got = dict(x.split("\t") for x in r.stdout.splitlines())
        self.assertEqual(got, {str(self.wt): "509,511", str(self.t / "other"): "511"}, "無 ommd 證據的 510 不涵蓋；無證據 ommd 涵蓋全部")
        r = subprocess.run([sys.executable, "-I", str(SCRIPT), "list", "--proc", str(self.proc)],
                           capture_output=True, text=True, timeout=60)
        self.assertIn("UNKNOWN pid=510 comm=sshd-session", r.stdout)


if __name__ == "__main__":
    unittest.main()
