"""park_wait.py：等前置 PR 的 swe 停放（PROC-park-waiting-swe，2026-12-24；實例 D-194／swe-20262332 等 #736）。
派工單 `**等前置 PR：** #N`（``` 區塊／引用內不算）＋前置 PR OPEN＋worktree 乾淨＋沒有執行中程序 → CLOSE（hook 放行 tab close、推進器關 tab）；
有標記且 OPEN 但有改動／程序 → HOLD（不催、不關）；沒有標記、前置 PR 已合入／關閉 → NO（照現行規則）。scan：合入／關閉 → 通知 lead。
拋棄式 git repo、假 gh（OMMD_PARK_GH）、假 /proc 目錄；不碰真 handoff/、herdr、gh。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import subprocess
import sys
import unittest

from test_swe_facts_stage_order import Repo, age

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import park_wait as PW  # noqa: E402

LBL, TID, TAB = "swe-83", "D-31", "wD:t9"
PANES = json.dumps({"result": {"panes": [{"pane_id": "wD:p90", "tab_id": TAB, "agent_status": "done"},
                                         {"pane_id": "wD:p11", "tab_id": "wD:t1", "agent_status": "working"}]}})


class Marker(unittest.TestCase):
    def test_plain_and_variants(self):
        self.assertEqual(PW.marker("# 派工\n**等前置 PR：** #736\n"), 736)
        self.assertEqual(PW.marker("**等前置 PR:** #12（D-225）\n"), 12)
        self.assertEqual(PW.marker("**等前置 PR：** #1\n\n## Reply\n**等前置 PR：** #2\n"), 2)   # 多行取最後一行

    def test_fence_and_quote_do_not_count(self):
        self.assertIsNone(PW.marker("```\n**等前置 PR：** #736\n```\n"))
        self.assertIsNone(PW.marker("~~~md\n**等前置 PR：** #736\n~~~\n"))
        self.assertIsNone(PW.marker("> **等前置 PR：** #736\n"))
        self.assertIsNone(PW.marker("  >**等前置 PR：** #736\n"))
        self.assertEqual(PW.marker("```\nx\n```\n**等前置 PR：** #5\n"), 5)   # 區塊結束後的才算
        self.assertIsNone(PW.marker("```\n~~~\n**等前置 PR：** #5\n```x\n"))   # 不同圍欄字元不結束區塊

    def test_absent(self):
        self.assertIsNone(PW.marker("前置 PR #736 未合入\n"))
        self.assertIsNone(PW.marker(""))


class Park(Repo):
    def setUp(self):
        super().setUp()
        self.ticket.write_text(f"**Task ID:** {TID}\n**等前置 PR：** #736\n\n## Reply\n")
        age(self.ticket, 3600)
        b = pathlib.Path(self.tmp.name) / "bin"
        b.mkdir()
        self.states, self.calls = b / "states", b / "calls"
        self.gh = b / "gh"
        self.gh.write_text(f"#!/bin/sh\necho \"$*\" >> {self.calls}\nawk -v n=\"$3\" '$1==n{{print $2}}' {self.states}\n")
        self.gh.chmod(0o755)
        self.set_state("OPEN")
        self._gh = os.environ.get("OMMD_PARK_GH")
        os.environ["OMMD_PARK_GH"] = str(self.gh)
        self.proc = pathlib.Path(self.tmp.name) / "proc"
        self.proc.mkdir()

    def tearDown(self):
        if self._gh is None:
            os.environ.pop("OMMD_PARK_GH", None)
        else:
            os.environ["OMMD_PARK_GH"] = self._gh
        super().tearDown()

    def set_state(self, s, n=736):
        self.states.write_text(f"{n} {s}\n")

    def fake_proc(self, pid, comm, cwd=None, exe="/usr/bin/x", pane=""):
        d = self.proc / str(pid)
        d.mkdir()
        (d / "comm").write_text(comm + "\n")
        os.symlink(str(cwd or self.wt), d / "cwd")
        os.symlink(exe, d / "exe")
        (d / "environ").write_bytes(b"PATH=/usr/bin\0" + (f"HERDR_PANE_ID={pane}\0".encode() if pane else b""))

    def ev(self, panes=PANES, ttl=0):
        return PW.evaluate(self.ctx, LBL, TAB, str(self.wt), panes, ttl, str(self.proc))

    def test_close_when_open_clean_idle(self):
        v, why = self.ev()
        self.assertEqual(v, "CLOSE", why)
        self.assertIn("#736", why)

    def test_no_marker_or_fenced_or_quoted(self):
        for body in ("**Task ID:** D-31\n", "```\n**等前置 PR：** #736\n```\n", "> **等前置 PR：** #736\n"):
            self.ticket.write_text(body)
            self.assertEqual(self.ev()[0], "NO", body)

    def test_prereq_merged_closed_or_unknown(self):
        for s in ("MERGED", "CLOSED", "WEIRD"):
            self.set_state(s)
            self.assertEqual(self.ev()[0], "NO", s)

    def test_dirty_or_untracked_holds(self):
        (self.wt / "s.sh").write_text("changed\n")
        self.assertEqual(self.ev()[0], "HOLD")
        self.git("checkout", "--", "s.sh", cwd=self.wt)
        (self.wt / "new.txt").write_text("u\n")
        v, why = self.ev()
        self.assertEqual(v, "HOLD")
        self.assertIn("未提交", why)

    def test_agent_working_holds(self):
        p = PANES.replace('"agent_status": "done"', '"agent_status": "working"')
        self.assertEqual(self.ev(p)[0], "HOLD")
        self.assertEqual(self.ev("not json")[0], "HOLD")

    def test_own_pane_shell_and_agent_allowed(self):
        self.fake_proc(101, "fish", cwd=self.wt / "sub", pane="wD:p90")
        self.fake_proc(102, "claude", pane="wD:p90")
        self.fake_proc(103, "vim", cwd="/elsewhere", pane="wD:p11")
        self.assertEqual(self.ev()[0], "CLOSE")

    def test_running_processes_hold(self):
        for pid, kw in ((201, {"comm": "cargo", "pane": "wD:p90"}), (202, {"comm": "claude", "pane": "wD:p11"}),
                        (203, {"comm": "bash"}), (204, {"comm": "t", "cwd": "/x", "exe": f"{self.wt}/target/debug/t", "pane": "wD:p90"})):
            self.fake_proc(pid, **kw)
            v, why = self.ev()
            self.assertEqual(v, "HOLD", kw)
            self.assertIn(str(pid), why)
            for f in (self.proc / str(pid)).iterdir():
                f.unlink()
            (self.proc / str(pid)).rmdir()

    def test_missing_worktree_holds(self):
        v, _ = PW.evaluate(self.ctx, LBL, TAB, "", PANES, 0, str(self.proc))
        self.assertEqual(v, "HOLD")

    def test_cache_ttl(self):
        self.assertEqual(PW.pr_state(self.ctx, 736, ttl=300), "OPEN")
        self.set_state("MERGED")
        self.assertEqual(PW.pr_state(self.ctx, 736, ttl=300), "OPEN")   # 快取內
        self.assertEqual(PW.pr_state(self.ctx, 736, ttl=0), "MERGED")   # hook：即時
        self.assertEqual(len(self.calls.read_text().splitlines()), 2)

    def run_cli(self, *a, stdin=PANES):
        return subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "park_wait.py"), "--root", str(self.root), *a],
                              input=stdin, capture_output=True, text=True, timeout=60)

    def test_cli_check_exit_codes(self):
        r = self.run_cli("check", LBL, TAB, str(self.wt))
        self.assertEqual((r.returncode, r.stdout.split()[:2]), (0, ["PARK", "CLOSE"]), r.stderr)
        (self.wt / "new.txt").write_text("u\n")
        self.assertEqual(self.run_cli("check", LBL, TAB, str(self.wt)).returncode, 3)
        self.set_state("MERGED")
        r = self.run_cli("check", LBL, TAB, str(self.wt))
        self.assertEqual((r.returncode, r.stdout.split()[:2]), (1, ["PARK", "NO"]))

    def test_cli_pump_no_marker_exit1(self):
        self.ticket.write_text("**Task ID:** D-31\n")
        self.assertEqual(self.run_cli("pump", LBL, TAB, str(self.wt)).returncode, 1)
        self.ticket.write_text("**Task ID:** D-31\n**等前置 PR：** #736\n")
        (self.wt / "new.txt").write_text("u\n")
        r = self.run_cli("pump", LBL, TAB, str(self.wt))
        self.assertEqual((r.returncode, r.stdout.strip()), (0, "HOLD"))

    def test_scan(self):
        self.assertEqual(PW.scan(self.ctx, 0), [])   # OPEN → 不通知
        self.set_state("MERGED")
        out = PW.scan(self.ctx, 0)
        self.assertEqual([k for k, _ in out], [f"park-{TID}-pr736-merged"])
        self.assertIn("接續", out[0][1])
        self.set_state("CLOSED")
        out = PW.scan(self.ctx, 0)
        self.assertEqual([k for k, _ in out], [f"park-{TID}-pr736-closed"])
        self.assertIn("裁決", out[0][1])

    def test_scan_stops_after_redispatch_or_pr(self):
        self.set_state("MERGED")
        nt = self.hd / f"{TID}-swe-99.md"
        nt.write_text(f"**Task ID:** {TID}\n接續\n")
        self.assertEqual(PW.scan(self.ctx, 0), [])   # 同 Task ID 有更新的派工單
        nt.unlink()
        self.record(ago=600)   # PR 紀錄 **分支：** D-31-swe-83
        self.assertEqual(PW.scan(self.ctx, 0), [])   # 已開 task PR
        self.mr.unlink()
        self.ticket.write_text(f"**Task ID:** {TID}\n```\n**等前置 PR：** #736\n```\n")
        self.assertEqual(PW.scan(self.ctx, 0), [])   # 區塊內不算

    def test_scan_pr_opened_then_reply_written(self):
        """review #757：開 PR 後再寫派工單 Reply／接續段（派工單比 PR 紀錄新）→ 仍以紀錄內容判已開 PR，不再通知。"""
        self.set_state("MERGED")
        self.record(ago=3000)
        with self.ticket.open("a") as f:
            f.write("\n### 接續 2\n步驟 6 已開 PR；步驟 7 寫 Reply。\n")
        self.assertGreater(self.ticket.stat().st_mtime, self.mr.stat().st_mtime)
        self.assertEqual(PW.scan(self.ctx, 0), [])
        self.mr.unlink()
        arc = self.hd / "archive"
        arc.mkdir()
        self.record(path=arc / f"{TID}-merge-platform-pr420.md", merged=True)
        self.assertEqual(PW.scan(self.ctx, 0), [], "紀錄已歸檔（含 -pr<n> 尾碼）也算")
        for f in arc.iterdir():
            f.unlink()
        self.record(branch="D-31-swe-1")   # 別的分支（舊嘗試）的紀錄不算
        self.assertEqual(len(PW.scan(self.ctx, 0)), 1)

    def test_scan_backlog_not_in_progress_stops(self):
        bl = self.root / "oh-my-moda" / "docs" / "requirements" / "backlog.md"
        bl.parent.mkdir(parents=True)
        self.set_state("CLOSED")
        for st, n in (("In Progress", 1), ("Pending", 0), ("Done", 0)):
            bl.write_text(f"| ID | Source | Item | Status |\n|---|---|---|---|\n| {TID} | sa | x | {st} |\n")
            self.assertEqual(len(PW.scan(self.ctx, 0)), n, st)

    def test_scan_closed_stops_after_lead_decision(self):
        """review #757：前置 PR 被關閉 → lead 在標記之後寫裁決（作廢／Done／新派工單路徑）即停止；標記之前 swe 的 **完成：** 不算。"""
        self.set_state("CLOSED")
        self.ticket.write_text(f"**Task ID:** {TID}\n\n## Reply\n**完成：** 實作已提交\n\n**等前置 PR：** #736\n")
        self.assertEqual([k for k, _ in PW.scan(self.ctx, 0)], [f"park-{TID}-pr736-closed"])
        with self.ticket.open("a") as f:
            f.write("**作廢：** lead 裁決，前置做法放棄\n")
        self.assertEqual(PW.scan(self.ctx, 0), [])
        self.ticket.write_text(f"**Task ID:** {TID}\n**等前置 PR：** #736\n改派 {self.hd}/D-32-swe-90.md\n")
        self.assertEqual(PW.scan(self.ctx, 0), [])
        self.set_state("MERGED")
        self.ticket.write_text(f"**Task ID:** {TID}\n**等前置 PR：** #736\n\n## Reply\n**完成：** x\n")
        self.assertEqual(len(PW.scan(self.ctx, 0)), 1, "MERGED 不看結案行（swe 的 Reply 不擋接續通知）")

if __name__ == "__main__":
    unittest.main()
