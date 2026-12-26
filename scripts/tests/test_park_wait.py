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
import tempfile
import unittest
from unittest import mock

from test_swe_facts_stage_order import Repo, age

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import park_wait as PW  # noqa: E402
sys.path.append(str(SCRIPTS / "tests"))
import fake_proc as FP  # noqa: E402
import swe_close as SC  # noqa: E402

LBL, TID, TAB = "swe-83", "D-31", "wD:t9"
TABS = json.dumps({"result": {"tabs": [{"tab_id": "wD:t1", "label": "lead"}]}})   # 原 swe-83 的 tab 已關
TABS_OPEN = json.dumps({"result": {"tabs": [{"tab_id": TAB, "label": LBL}]}})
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

    def fake_proc(self, pid, comm, cwd=None, exe="/usr/bin/x", pane="", ppid=1, cmdline=b"x"):
        d = self.proc / str(pid)
        d.mkdir()
        (d / "comm").write_text(comm + "\n")
        (d / "stat").write_text(f"{pid} ({comm}) S {ppid} 0 0\n")
        (d / "cmdline").write_bytes(cmdline)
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

    def test_prereq_merged_or_unknown(self):
        for s in ("MERGED", "WEIRD"):
            self.set_state(s)
            self.assertEqual(self.ev()[0], "NO", s)

    def test_prereq_closed_parks_like_open(self):
        """review PR #778：前置 PR CLOSED 不催開 PR（同 OPEN 的停放）；乾淨閒置 → CLOSE 讓 tab 關，裁決由 scan 通知 lead；dirty → HOLD。"""
        self.set_state("CLOSED")
        self.assertEqual(self.ev()[0], "CLOSE")
        (self.wt / "dirty.txt").write_text("x")
        self.assertEqual(self.ev()[0], "HOLD")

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
        self.fake_proc(101, "fish", cwd=self.wt / "sub", pane="wD:p90", ppid=1)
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

    def test_unreadable_ommd_in_worktree_holds(self):
        """D-187：讀不到 cwd／exe 的 ommd，PWD 在 worktree 內 → HOLD（列 pid）；無證據的其他守護程序不擋。"""
        FP.add(self.proc, 301, environ={"PWD": str(self.wt / "oh-my-moda")})
        FP.add(self.proc, 302, comm="sshd-session", cmdline=("sshd-session",))
        v, why = self.ev()
        self.assertEqual(v, "HOLD", why)
        self.assertIn("301", why)
        self.assertNotIn("302", why)

    def test_registered_ommd_in_worktree_holds(self):
        """PR-834 review：environ 也讀不到時依登記判斷；在別處的不擋。"""
        with tempfile.TemporaryDirectory() as home, mock.patch.dict(os.environ, {"HOME": home}):
            FP.add(self.proc, 303, cmdline=("/home/u/.cargo/bin/ommd",), unreadable=("cwd", "exe", "environ"), start=77)
            FP.register(home, 303, 77, "/elsewhere")
            self.assertEqual(self.ev()[0], "CLOSE")
            FP.register(home, 303, 77, self.wt / "oh-my-moda")
            v, why = self.ev()
        self.assertEqual(v, "HOLD", why)
        self.assertIn("303", why)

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
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])   # OPEN → 不通知
        self.set_state("MERGED")
        out = PW.scan(self.ctx, 0, TABS)
        self.assertEqual([k for k, _ in out], [f"park-{TID}-pr736-merged"])
        self.assertIn("接續", out[0][1])
        self.set_state("CLOSED")
        out = PW.scan(self.ctx, 0, TABS)
        self.assertEqual([k for k, _ in out], [f"park-{TID}-pr736-closed"])
        self.assertIn("裁決", out[0][1])

    def test_scan_stops_after_redispatch_or_pr(self):
        self.set_state("MERGED")
        nt = self.hd / f"{TID}-swe-99.md"
        nt.write_text(f"**Task ID:** {TID}\n接續\n")
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])   # 同 Task ID 有更新的派工單
        nt.unlink()
        self.record(ago=600)   # PR 紀錄 **分支：** D-31-swe-83
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])   # 已開 task PR
        self.mr.unlink()
        self.ticket.write_text(f"**Task ID:** {TID}\n```\n**等前置 PR：** #736\n```\n")
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])   # 區塊內不算

    def test_scan_pr_opened_then_reply_written(self):
        """review #757：開 PR 後再寫派工單 Reply／接續段（派工單比 PR 紀錄新）→ 仍以紀錄內容判已開 PR，不再通知。"""
        self.set_state("MERGED")
        self.record(ago=3000)
        with self.ticket.open("a") as f:
            f.write("\n### 接續 2\n步驟 6 已開 PR；步驟 7 寫 Reply。\n")
        self.assertGreater(self.ticket.stat().st_mtime, self.mr.stat().st_mtime)
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])
        self.mr.unlink()
        arc = self.hd / "archive"
        arc.mkdir()
        self.record(path=arc / f"{TID}-merge-platform-pr420.md", merged=True)
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [], "紀錄已歸檔（含 -pr<n> 尾碼）也算")
        for f in arc.iterdir():
            f.unlink()
        self.record(branch="D-31-swe-1")   # 別的分支（舊嘗試）的紀錄不算
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1)

    def test_scan_backlog_not_in_progress_stops(self):
        bl = self.root / "oh-my-moda" / "docs" / "requirements" / "backlog.md"
        bl.parent.mkdir(parents=True)
        self.set_state("CLOSED")
        for st, n in (("In Progress", 1), ("Redo", 1), ("Pending", 0), ("Pending-Impact", 0), ("Deployed", 0), ("Done", 0)):
            bl.write_text(f"| ID | Source | Item | Status |\n|---|---|---|---|\n| {TID} | sa | x | {st} |\n")
            self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), n, st)

    def test_scan_redo_still_notifies(self):
        """PR #757 review：Redo 任務開發期間 backlog 仍是 Redo（swe-redo-start.sh 不改 backlog），MERGED、CLOSED 都要通知 lead。"""
        bl = self.root / "oh-my-moda" / "docs" / "requirements" / "backlog.md"
        bl.parent.mkdir(parents=True)
        bl.write_text(f"| ID | Source | Item | Status |\n|---|---|---|---|\n| {TID} | sa | x | Redo |\n")
        for st in ("MERGED", "CLOSED"):
            self.set_state(st)
            self.assertEqual([k for k, _ in PW.scan(self.ctx, 0, TABS)], [f"park-{TID}-pr736-{st.lower()}"], st)

    def test_scan_closed_stops_after_lead_decision(self):
        """review #757：前置 PR 被關閉 → lead 在標記之後新寫裁決（作廢／Done／新 swe 派工單路徑）即停止；停放時已有的 **完成：** 不算。"""
        self.ticket.write_text(f"**Task ID:** {TID}\n\n## Reply\n**完成：** 實作已提交\n\n**等前置 PR：** #736\n")
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])   # OPEN：記快照
        self.set_state("CLOSED")
        self.assertEqual([k for k, _ in PW.scan(self.ctx, 0, TABS)], [f"park-{TID}-pr736-closed"])
        with self.ticket.open("a") as f:
            f.write("**作廢：** lead 裁決，前置做法放棄\n")
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])
        self.set_state("MERGED")
        self.ticket.write_text(f"**Task ID:** {TID}\n**等前置 PR：** #736\n\n## Reply\n**完成：** x\n")
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1, "MERGED 不看結案行（swe 的 Reply 不擋接續通知）")

    def test_background_node_and_child_shell_hold(self):
        """PR #757 review：node 與 agent 開的背景 shell（父程序同 pane）不豁免；pane 的根殼層仍豁免。"""
        self.fake_proc(101, "fish", pane="wD:p90", ppid=1)
        self.fake_proc(102, "claude", pane="wD:p90", ppid=101)
        self.assertEqual(self.ev()[0], "CLOSE")
        self.fake_proc(103, "node", pane="wD:p90", ppid=102)
        v, why = self.ev()
        self.assertEqual(v, "HOLD")
        self.assertIn("103（node）", why)
        for f in (self.proc / "103").iterdir():
            f.unlink()
        (self.proc / "103").rmdir()
        self.fake_proc(104, "bash", pane="wD:p90", ppid=102)
        self.assertEqual(self.ev()[0], "HOLD")

    def guard(self):
        return PW.close_guard(self.ctx, LBL, TAB, PANES)

    def patch_sc(self):
        old = (SC.PROC, SC.screen, SC.PROJECTS, SC.pane_session)   # 不碰真 herdr／transcript
        SC.PROC, SC.screen, SC.PROJECTS = self.proc, (lambda pane: ""), pathlib.Path(self.tmp.name) / "projects"
        SC.pane_session = lambda pane: ""

        def restore():
            SC.PROC, SC.screen, SC.PROJECTS, SC.pane_session = old
        self.addCleanup(restore)

    def test_close_guard_clean(self):
        self.patch_sc()
        self.assertEqual(self.guard(), "")

    def test_close_guard_background_shell_elsewhere(self):
        """背景 shell／測試的 cwd 在沙盒或別的 worktree（busy_procs 掃不到）→ swe_close.busy 成立 → HOLD。"""
        self.patch_sc()
        self.fake_proc(301, "bash", cwd="/tmp/sandbox", pane="wD:p90", cmdline=b"bash\0-c\0. /h/.claude/shell-snapshots/snapshot-bash-1.sh; cargo test\0")
        self.assertEqual(self.ev()[0], "CLOSE")   # worktree 內沒有程序
        self.assertIn("背景 shell", self.guard())

    def test_close_guard_screen_busy(self):
        self.patch_sc()
        SC.screen = lambda pane: "✻ Worked for 3m\n  done · 2 shells still running\n"
        self.assertIn("背景工作", self.guard())

    def test_close_guard_reassigned(self):
        """lead 以交接單「執行者：swe-83」改派到尚未完成的 D-40（派工單 D-40-swe-77.md）→ HOLD。"""
        self.patch_sc()
        t = self.hd / "D-40-swe-77.md"
        t.write_text("**Task ID:** D-40\n**執行者：** swe-83\n")
        self.assertIn("已改派 D-40", self.guard())

    def test_pump_hold_does_not_close(self):
        calls = []
        orig_guard, orig_run = PW.close_guard, PW.L.run
        PW.close_guard = lambda *a: "畫面顯示背景工作「2 shells still running」"
        PW.L.run = lambda cmd, **kw: (calls.append(cmd), orig_run(cmd, **kw))[1]
        self.addCleanup(setattr, PW, "close_guard", orig_guard)
        self.addCleanup(setattr, PW.L, "run", orig_run)
        import io
        import contextlib
        buf, sin = io.StringIO(), sys.stdin
        sys.stdin = io.StringIO(PANES)
        try:
            with contextlib.redirect_stdout(buf):
                rc = PW.main(["--root", str(self.root), "pump", LBL, TAB, str(self.wt)])
        finally:
            sys.stdin = sin
        self.assertEqual((rc, buf.getvalue().strip()), (0, "HOLD"))
        self.assertFalse([c for c in calls if c[:3] == ["herdr", "tab", "close"]])

    def test_scan_merged_skips_when_tab_open(self):
        """PR #757 review：原 swe 的 tab 還開著 → 不推 lead 接續（交規則 2 催原 swe）；tab list 無法解析 → 本輪不發。"""
        self.set_state("MERGED")
        self.assertEqual(PW.scan(self.ctx, 0, TABS_OPEN), [])
        self.assertEqual(PW.scan(self.ctx, 0, "not json"), [])
        out = PW.scan(self.ctx, 0, TABS)
        self.assertEqual(len(out), 1)
        self.assertIn("tab 已關", out[0][1])

    def test_scan_old_ticket_edited_after_redispatch(self):
        """選配：lead 派出 swe-99 新單後又改舊單（舊單 mtime 較新）→ 仍以 swe 編號判斷已派接續，不通知。"""
        self.set_state("MERGED")
        nt = self.hd / f"{TID}-swe-99.md"
        nt.write_text(f"**Task ID:** {TID}\n接續\n")
        age(nt, 7200)
        with self.ticket.open("a") as f:
            f.write("lead 補註\n")
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])

    def test_scan_closed_existing_content_not_decision(self):
        """PR #757 review：停放時已有的內容不算裁決——接續步驟引用既有單據（PR-710-review.md）、標記在單首後 swe 寫 **完成：**。"""
        (self.hd / "PR-710-review.md").write_text("x\n")
        self.ticket.write_text(f"**Task ID:** {TID}\n**等前置 PR：** #736\n\n## 接續\n1. 讀 {self.hd}/PR-710-review.md\n")
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])   # OPEN：記快照
        with self.ticket.open("a") as f:
            f.write("\n## Reply\n**完成：** 實作已提交\n")   # swe 在 OPEN 期間寫
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])
        self.set_state("CLOSED")
        self.assertEqual([k for k, _ in PW.scan(self.ctx, 0, TABS)], [f"park-{TID}-pr736-closed"])
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1, "再一輪仍通知")
        with self.ticket.open("a") as f:
            f.write(f"參考 {self.hd}/PR-710-review.md 第二次\n")   # 新行但只引用非派工單 → 不算
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1)
        (self.hd / "D-50-swe-120.md").write_text("**Task ID:** D-50\n")
        with self.ticket.open("a") as f:
            f.write(f"改派：{self.hd}/D-50-swe-120.md\n")   # 明確改派到另一張 swe 派工單 → 裁決
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])

    def commit_more(self):
        (self.wt / "s.sh").write_text("echo 2\n")
        self.git("commit", "-qam", f"{TID}: fix", cwd=self.wt)

    def test_scan_previous_round_record_does_not_suppress(self):
        """TLA+ 缺陷 2：同分支有上一輪的 PR 紀錄（Head＝舊 commit），本輪修正已提交後停放 → 前置 PR 合入仍通知 lead；
        紀錄 Head 已含分支目前 commit（本輪已開／重推 PR）→ 不通知。"""
        self.set_state("MERGED")
        self.record(ago=900)            # 上一輪 PR 紀錄，Head＝self.head
        self.commit_more()              # 本輪修正
        self.assertEqual([k for k, _ in PW.scan(self.ctx, 0, TABS)], [f"park-{TID}-pr736-merged"])
        self.record(head=self.git("rev-parse", "HEAD", cwd=self.wt))   # task_pr.py 重推：Head＝分支 HEAD
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])
        self.record(head="0" * 40)      # Head 不是分支 commit 的後代 → 不算
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1)
        self.record(head=None, body="")
        self.mr.write_text(self.mr.read_text().replace("**Head：**", "**Old：**"))   # 沒有 Head 欄（舊格式）→ 不算
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1)

    def test_scan_record_head_descendant_counts(self):
        """PR 紀錄 Head 是分支目前 commit 的後代（例：worktree 落後遠端 PR head）→ 算已開 PR。"""
        self.set_state("MERGED")
        self.commit_more()
        newer = self.git("rev-parse", "HEAD", cwd=self.wt)
        self.git("reset", "-q", "--hard", self.head, cwd=self.wt)
        self.record(head=newer)
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])

    def test_scan_archived_abandoned_record_does_not_suppress(self):
        """TLA+ 缺陷 2：task PR 作廢、紀錄移入 archive/（沒有 **已合入：**）後同 worktree 重做並停放 → 仍通知；
        歸檔紀錄有 **已合入：** 且 Head 含分支 commit → 不通知；worktree 與分支已清掉 → 只看 **已合入：**。"""
        self.set_state("MERGED")
        arc = self.hd / "archive"
        self.record(path=arc / f"{TID}-merge-platform.md", ago=900)
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1, "Head 相同但已作廢歸檔 → 不算")
        self.commit_more()
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1)
        self.record(path=arc / f"{TID}-merge-platform.md", merged=True, head=self.git("rev-parse", "HEAD", cwd=self.wt))
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [])
        self.git("worktree", "remove", "--force", str(self.wt))
        self.git("branch", "-D", f"{TID}-{LBL}")
        self.assertEqual(PW.scan(self.ctx, 0, TABS), [], "worktree／分支已清掉：歸檔紀錄有 **已合入：** → 不通知")
        self.record(path=arc / f"{TID}-merge-platform.md", ago=900)
        self.assertEqual(len(PW.scan(self.ctx, 0, TABS)), 1, "worktree／分支已清掉、紀錄未合入 → 通知")

    def test_scan_closed_notifies_even_when_tab_open(self):
        """review PR #778 第三輪：前置 PR 關閉、原 swe tab 仍開著（HOLD：未提交改動）→ 仍通知 lead（訊息註明 tab 開著）；tab list 無法解析 → 本輪不發。"""
        self.assertEqual(PW.scan(self.ctx, 0, TABS_OPEN), [])   # OPEN：記快照
        self.set_state("CLOSED")
        opened = PW.scan(self.ctx, 0, TABS_OPEN)
        self.assertEqual([k for k, _ in opened], [f"park-{TID}-pr736-closed"])
        self.assertIn("仍開著", opened[0][1])
        self.assertEqual(PW.scan(self.ctx, 0, "not json"), [])
        self.assertEqual(PW.scan(self.ctx, 0, ""), [])
        closed_tab = [k for k, m in PW.scan(self.ctx, 0, TABS)]
        self.assertEqual(closed_tab, [f"park-{TID}-pr736-closed"])
        self.assertNotIn("仍開著", PW.scan(self.ctx, 0, TABS)[0][1])


if __name__ == "__main__":
    unittest.main()
