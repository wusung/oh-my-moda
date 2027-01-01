"""swe_close.py：推進器規則 2 關 swe tab 前核對改派與背景工作（2026-12-24 PUMP-close-reused-swe）。
起因：2026-12-23 22:48:08 swe-20262346 的 D-224 PR 已合入就被關 tab，當時已由 lead 改派 D-217、畫面 `2 shells still running`。
拋棄式 git repo＋<root>-wt/<分支> worktree；herdr 以 pr_lib.run／run_json 替身（假 pane 畫面），/proc 與 transcript 目錄改指暫存目錄。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import contextlib
import io
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import swe_close as S  # noqa: E402

ENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
       "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
LBL, TID, PANE, TAB, SESS = "swe-46", "D-224", "wD:pX46", "wD:tX46", "11111111-2222-3333-4444-555555555555"
OTHER, OTID = "swe-35", "D-217"
IDLE = "● 已完成 D-224，PR #735 已合入。\n\n✻ Worked for 3m\n\n> \n  ⏵⏵ auto mode on"
BUSY = "● 測試在背景執行中。\n\n✻ done … 2 shells still running\n\n> \n  ⏵⏵ auto mode on · 2 shells"


class FakeHerdr:
    def __init__(self, text=IDLE):
        self.text, self.calls = text, []

    def run_json(self, cmd, timeout=60, cwd=None):
        self.calls.append(cmd)
        if cmd[:3] == ["herdr", "pane", "list"]:
            return {"result": {"panes": [{"pane_id": PANE, "tab_id": TAB, "agent_session": {"kind": "id", "value": SESS}}]}}
        if cmd[:3] == ["herdr", "tab", "list"]:
            return {"result": {"tabs": [{"tab_id": TAB, "label": LBL}, {"tab_id": "wD:tOM", "label": "swe-ommd"}]}}
        return None

    def run(self, cmd, timeout=120, input=None, cwd=None, env=None):
        if cmd[:1] != ["herdr"]:
            return self.real(cmd, timeout=timeout, input=input, cwd=cwd, env=env)
        self.calls.append(cmd)
        if cmd[:3] == ["herdr", "pane", "read"]:
            return 0, self.text, ""
        if cmd[:3] == ["herdr", "tab", "close"]:
            return 0, "", ""
        return 1, "", "unexpected"

    def closed(self):
        return [c[3] for c in self.calls if c[:3] == ["herdr", "tab", "close"]]


class SweClose(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        base = pathlib.Path(self.tmp.name).resolve()
        self.root = base / "repo"
        self.root.mkdir()
        self._env = {k: os.environ.get(k) for k in ENV}
        os.environ.update(ENV)
        self.addCleanup(self.restore_env)
        L._CACHE.clear()
        self.addCleanup(L._CACHE.clear)
        self.git("init", "-q", "-b", "main")
        (self.root / "f").write_text("x\n")
        self.git("add", "f")
        self.git("commit", "-qm", "base")
        self.ctx = L.Ctx(self.root)
        self.hd = self.ctx.handoff
        self.hd.mkdir()
        self.ctx.coord.mkdir(parents=True)
        self.proc, self.proj = base / "proc", base / "projects"
        self.proc.mkdir()
        self.proj.mkdir()
        self.h = FakeHerdr()
        self.h.real = L.run
        for target, attr, val in ((L, "run", self.h.run), (L, "run_json", self.h.run_json), (S, "PROC", self.proc), (S, "PROJECTS", self.proj)):
            p = mock.patch.object(target, attr, val)
            p.start()
            self.addCleanup(p.stop)
        self.ticket(f"{TID}-{LBL}.md", f"**Task ID:** {TID}\n**To:** {LBL}\n", age=600)

    def restore_env(self):
        for k, v in self._env.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v

    def git(self, *a, cwd=None):
        return subprocess.run(["git", "-C", str(cwd or self.root), *a], capture_output=True, text=True, check=True).stdout.strip()

    def ticket(self, name, text, age=0):
        p = self.hd / name
        p.write_text(text, encoding="utf-8")
        t = time.time() - age
        os.utime(p, (t, t))
        return p

    def other_task(self, opened):
        """別人的 D-217 worktree 有 1 個 commit；opened → PR 紀錄 Head＝分支 HEAD（wait），否則尚未開 PR（handoff）。"""
        br = f"{OTID}-{OTHER}"
        wt = pathlib.Path(f"{self.root}-wt") / br
        self.git("worktree", "add", "-q", "-b", br, str(wt), "main")
        (wt / "g").write_text("y\n")
        self.git("add", "g", cwd=wt)
        self.git("commit", "-qm", f"{OTID} fix", cwd=wt)
        self.ticket(f"{OTID}-{OTHER}.md", f"**Task ID:** {OTID}\n**To:** {OTHER}\n", age=3600)
        if opened:
            self.ticket(f"{OTID}-merge-platform.md", f"**分支：** {br}\n**Worktree:** {wt}\n**Head：** {self.git('rev-parse', 'HEAD', cwd=wt)}\n")

    def transcript(self, *prompts):
        d = self.proj / "-home-x"
        d.mkdir(exist_ok=True)
        rows = [{"type": "user", "message": {"role": "user", "content": p}} for p in prompts]
        rows.append({"type": "user", "message": {"role": "user", "content": [{"type": "tool_result", "content": "handoff/X-swe-9.md"}]}})
        (d / f"{SESS}.jsonl").write_text("\n".join(json.dumps(r, ensure_ascii=False) for r in rows) + "\n", encoding="utf-8")

    def fake_proc(self, pid, pane, cmd):
        d = self.proc / str(pid)
        d.mkdir()
        (d / "cmdline").write_bytes(cmd.encode().replace(b" ", b"\0"))
        (d / "environ").write_bytes(f"HOME=/x\0HERDR_PANE_ID={pane}\0".encode())

    def run_main(self, stage="wait"):
        return S.main(["--root", str(self.root), LBL, TAB, PANE, stage, TID])

    def log(self):
        try:
            return self.ctx.log_file.read_text(encoding="utf-8")
        except OSError:
            return ""

    # ---- 驗收 ----
    def test_merged_no_background_closes(self):
        """PR 已合入、沒有背景工作、沒有改派 → 照常關 tab，log 沿用原句。"""
        self.assertEqual(self.run_main(), 0)
        self.assertEqual(self.h.closed(), [TAB])
        self.assertIn(f"{LBL} {TID} 已開 task PR（wait）或 PR 已合入（done）：wait → tab close", self.log())
        self.assertFalse(S.defer_file(self.ctx, LBL).exists())

    def test_merged_with_background_screen_defers(self):
        """畫面有「2 shells still running」→ 不關，記延後計時檔與一行 log。"""
        self.h.text = BUSY
        self.assertEqual(self.run_main("done"), 1)
        self.assertEqual(self.h.closed(), [])
        self.assertTrue(S.defer_file(self.ctx, LBL).exists())
        self.assertIn("2 shells still running", self.log())
        self.assertIn("不關 tab", self.log())

    def test_background_process_defers(self):
        """畫面看不出、但 pane 仍有 Claude Code shell snapshot 行程 → 不關；別的 pane 的行程不算。"""
        self.fake_proc(9001, "wD:pOTHER", "/bin/bash -c source /home/u/.claude/shell-snapshots/snapshot-bash-a.sh && cargo test")
        self.assertEqual(self.run_main(), 0)
        self.h.calls.clear()
        self.ticket(f"{TID}-{LBL}.md", f"**Task ID:** {TID}\n", age=600)
        self.fake_proc(9002, PANE, "/bin/bash -c source /home/u/.claude/shell-snapshots/snapshot-bash-b.sh && cargo test")
        self.assertEqual(self.run_main(), 1)
        self.assertEqual(self.h.closed(), [])
        self.assertIn("1 個背景 shell", self.log())

    def test_reassigned_by_executor_line_defers(self):
        """較新的交接單寫「執行者：swe-46」、該任務尚未開 PR → 不關。"""
        self.other_task(opened=False)
        self.ticket(f"{OTID}-{OTHER}.md", f"**Task ID:** {OTID}\n\n## 解衝突輪 — lead（執行者：{LBL}）\n")
        self.assertEqual(self.run_main(), 1)
        self.assertEqual(self.h.closed(), [])
        self.assertIn(f"已改派 {OTID}", self.log())

    def test_reassigned_by_prompt_defers(self):
        """最近一則引用交接單的 prompt 指向 D-217（尚未完成）→ 不關；之後的「繼續」不蓋掉。"""
        self.other_task(opened=False)
        self.transcript(f"請 Read /r/handoff/{TID}-{LBL}.md 開工", f"D-224 完成了，請接手 /r/handoff/{OTID}-{OTHER}.md 的解衝突輪", "繼續")
        self.assertEqual(self.run_main(), 1)
        self.assertEqual(self.h.closed(), [])
        self.assertIn("最近 prompt", self.log())

    def test_owner_of_rel_swe(self):
        """rel-swe 派工單檔名（Task ID 含 -backport-v…）→ label 為 rel-swe-N，不是 swe-N（PR-743 review 第 3 輪）。"""
        self.assertEqual(S.owner_of(self.ctx, "D-180-backport-v0.10.0-rel-swe-20262296.md"), "rel-swe-20262296")
        self.assertEqual(S.owner_of(self.ctx, f"{OTID}-{OTHER}.md"), OTHER)

    def test_reassigned_to_rel_swe_defers(self):
        """最近 prompt 指向未完成的 rel-swe 派工單（無 Reply）→ 不關。"""
        rt = "D-180-backport-v0.10.0-rel-swe-77.md"
        self.ticket(rt, "**Task ID:** D-180-backport-v0.10.0\n**To:** rel-swe-77\n", age=60)
        self.transcript(f"請 Read /r/handoff/{TID}-{LBL}.md 開工", f"請接手 /r/handoff/{rt}")
        self.assertEqual(self.run_main(), 1)
        self.assertEqual(self.h.closed(), [])

    def test_reassigned_task_done_closes(self):
        """改派的任務也已開 PR（wait）→ 照常關。"""
        self.other_task(opened=True)
        self.transcript(f"請接手 handoff/{OTID}-{OTHER}.md")
        self.assertEqual(self.run_main(), 0)
        self.assertEqual(self.h.closed(), [TAB])

    def test_prompt_only_own_ticket_closes(self):
        """最近 prompt 只引用本人的單據（含 D-224-merge-platform.md）→ 不算改派。"""
        self.other_task(opened=False)
        self.ticket(f"{TID}-merge-platform.md", "**分支：** D-224-swe-46\n")
        self.transcript(f"handoff/{OTID}-{OTHER}.md 是舊任務", f"推進器：看 handoff/{TID}-merge-platform.md 與 handoff/{TID}-{LBL}.md")
        self.assertEqual(self.run_main(), 0)

    def test_old_executor_ticket_ignored(self):
        """「執行者」單比本人派工單舊 → 不算改派。"""
        self.other_task(opened=False)
        self.ticket(f"{OTID}-{OTHER}.md", f"（執行者：{LBL}）\n", age=7200)
        self.assertEqual(self.run_main(), 0)

    def test_defer_timeout_closes(self):
        """背景工作延後滿 BUSY_MAX → 仍關 tab 並記上限。"""
        self.h.text = BUSY
        f = S.defer_file(self.ctx, LBL)
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(f"{int(time.time() - S.BUSY_MAX - 5)} {TID} busy\n", encoding="utf-8")
        self.assertEqual(self.run_main(), 0)
        self.assertEqual(self.h.closed(), [TAB])
        self.assertIn("達上限", self.log())
        self.assertFalse(f.exists())

    def test_defer_restarts_after_gap_or_new_task(self):
        """計時檔距上次延後超過 DEFER_GAP，或 Task ID 不同 → 重新起算，不立即關。"""
        self.h.text = BUSY
        f = S.defer_file(self.ctx, LBL)
        f.parent.mkdir(parents=True, exist_ok=True)
        old = time.time() - S.BUSY_MAX - 5
        f.write_text(f"{int(old)} {TID} busy\n", encoding="utf-8")
        os.utime(f, (old, time.time() - S.DEFER_GAP - 5))
        self.assertEqual(self.run_main(), 1)
        f.write_text(f"{int(old)} D-999 busy\n", encoding="utf-8")
        self.assertEqual(self.run_main(), 1)
        self.assertEqual(self.h.closed(), [])

    def test_reassign_cap_longer_than_busy(self):
        """改派延後用 REASSIGN_MAX：滿 BUSY_MAX 但未滿 REASSIGN_MAX → 仍不關。"""
        self.other_task(opened=False)
        self.ticket(f"{OTID}-{OTHER}.md", f"（執行者：{LBL}）\n")
        f = S.defer_file(self.ctx, LBL)
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(f"{int(time.time() - S.BUSY_MAX - 5)} {TID} r\n", encoding="utf-8")
        self.assertEqual(self.run_main(), 1)
        f.write_text(f"{int(time.time() - S.REASSIGN_MAX - 5)} {TID} r\n", encoding="utf-8")
        self.assertEqual(self.run_main(), 0)

    def test_screen_busy_patterns(self):
        for t in ("done … 2 shells still running", "auto mode on · 1 shell", "3 bashes running", "1 background task"):
            self.assertTrue(S.screen_busy(t), t)
        for t in ("0 shells", "沒有背景工作", "shellscript 2shells", "D-224 已完成",
                  "● Ran 2 shell commands", "Ran 3 bash commands", "1 bash scripts/x.sh", "  ⎿  2 shells: cargo test, rg",
                  "1 background task completed"):
            self.assertFalse(S.screen_busy(t), t)

    def test_screen_busy_stale_scrollback(self):
        """舊完成列「2 shells still running」之後有較新的完成列、狀態列沒有 shells → 不算忙。"""
        stale = "✻ done … 2 shells still running\n\n● 測試完成。\n\n✻ Worked for 1m\n\n> \n  ⏵⏵ auto mode on"
        self.assertFalse(S.screen_busy(stale))
        self.assertTrue(S.screen_busy(stale + " · 1 shell"))

    def test_command_summary_screen_closes(self):
        """畫面只有 CC 合併工具呼叫摘要列（Ran 2 shell commands）→ 照常關 tab。"""
        self.h.text = "● Ran 2 shell commands\n  ⎿  1 bash scripts/x.sh\n\n✻ Worked for 3m\n\n> \n  ⏵⏵ auto mode on"
        self.assertEqual(self.run_main("done"), 0)
        self.assertEqual(self.h.closed(), [TAB])
        self.assertFalse(S.defer_file(self.ctx, LBL).exists())

    def test_close_failure_keeps_tab_state(self):
        """herdr tab close 失敗 → 回 1、不寫關閉 log。"""
        self.h.run = lambda cmd, **k: (1, "", "x") if cmd[:3] == ["herdr", "tab", "close"] else FakeHerdr.run(self.h, cmd, **k)
        with mock.patch.object(L, "run", self.h.run):
            self.assertEqual(self.run_main(), 1)
        self.assertNotIn("tab close", self.log())

    # ---- TLA+ 缺陷 4～6（2026-12-24 PROC-tla-swe-lifecycle）----
    def pump_decide_line(self, screen_text):
        """以假 herdr（PATH）跑 pump.sh 規則 2 decide 逾時那一行；回傳 herdr 呼叫紀錄。"""
        line = next(x for x in (SCRIPTS / "pump.sh").read_text(encoding="utf-8").splitlines() if '"${SWE_DECIDE_ESC:-7200}" ] &&' in x)
        fake = pathlib.Path(self.tmp.name) / "fake"
        fake.mkdir(exist_ok=True)
        (fake / "screen").write_text(screen_text, encoding="utf-8")
        pl = {"result": {"panes": [{"pane_id": PANE, "tab_id": TAB, "agent_session": {"kind": "id", "value": SESS}}]}}
        (fake / "panes").write_text(json.dumps(pl), encoding="utf-8")
        (fake / "herdr").write_text('#!/bin/sh\necho "$*" >> "$FAKE/calls"\ncase "$1 $2" in\n  "pane list") cat "$FAKE/panes" ;;\n'
                                    '  "pane read") cat "$FAKE/screen" ;;\nesac\nexit 0\n', encoding="utf-8")
        (fake / "herdr").chmod(0o755)
        if not (self.root / "scripts").exists():
            (self.root / "scripts").symlink_to(SCRIPTS)
        d = fake / "dec"
        d.write_text("")
        t = time.time() - 8000
        os.utime(d, (t, t))
        env = dict(os.environ, FAKE=str(fake), PATH=f"{fake}:{os.environ['PATH']}", HOME=str(pathlib.Path(self.tmp.name)))
        body = line.strip().split(" ;;")[0]
        subprocess.run(["bash", "-c", f'ROOT={self.root} d={d} tab={TAB} pane={PANE} label={LBL} id={TID} pcwd= pfcwd= CD={fake} COORD_PANE=x NS=; '
                        f'push() {{ echo "push $1" >> "$FAKE/calls"; }}; {body}'], env=env, check=False, timeout=60)
        try:
            return (fake / "calls").read_text(encoding="utf-8")
        except OSError:
            return ""

    def test_pump_decide_timeout_busy_defers(self):
        """缺陷 4：decide 逾 SWE_DECIDE_ESC、畫面「2 shells still running」→ 不關 tab、不通知 coordinator，記延後 log。"""
        calls = self.pump_decide_line(BUSY)
        self.assertNotIn(f"tab close {TAB}", calls)
        self.assertNotIn("push swe-", calls)
        self.assertIn("decide 逾時待關 tab，但畫面顯示背景工作", self.log())
        self.assertTrue(S.defer_file(self.ctx, LBL).exists())

    def test_pump_decide_timeout_idle_closes(self):
        """缺陷 4 對照：decide 逾時、無背景工作、無改派 → 關 tab、通知 coordinator，log 記 decide 句。"""
        calls = self.pump_decide_line(IDLE)
        self.assertIn(f"tab close {TAB}", calls)
        self.assertIn(f"push swe-{LBL}-decide-esc", calls)
        self.assertIn(f"{LBL} {TID} decide 逾時 lead 未處理 → tab close 釋放名額", self.log())

    def test_decide_reassigned_defers(self):
        """缺陷 4：decide 逾時但已改派未完成任務 → 延後（同 wait／done 的改派核對）。"""
        self.other_task(opened=False)
        self.ticket(f"{OTID}-{OTHER}.md", f"**Task ID:** {OTID}\n（執行者：{LBL}）\n")
        self.assertEqual(self.run_main("decide"), 1)
        self.assertEqual(self.h.closed(), [])
        self.assertIn(f"{LBL} {TID} decide 逾時待關 tab，但已改派 {OTID}", self.log())

    def test_holder_finds_reassigned_tab(self):
        """缺陷 5：swe-46 已由「執行者」改派修 D-217（未完成）→ holder D-217＝swe-46；其他任務、swe-ommd 不算。"""
        self.other_task(opened=False)
        self.ticket(f"{OTID}-{OTHER}.md", f"**Task ID:** {OTID}\n（執行者：{LBL}）\n")
        self.assertEqual(S.holder(self.ctx, OTID), LBL)
        self.assertEqual(S.holder(self.ctx, "D-999"), "")
        self.assertEqual(S.holder(self.ctx, TID), "")   # tab 本身的任務交 swe-fix-start.sh 原有去重
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(S.main(["--root", str(self.root), "holder", OTID]), 0)
        self.assertEqual(out.getvalue(), f"{LBL}\n")

    def test_holder_main_exit_codes(self):
        """缺陷 5：改派任務已開 PR（wait）→ 不算持有，holder exit 1。"""
        self.other_task(opened=True)
        self.ticket(f"{OTID}-{OTHER}.md", f"**Task ID:** {OTID}\n（執行者：{LBL}）\n")
        self.assertEqual(S.main(["--root", str(self.root), "holder", OTID]), 1)

    def test_swe_fix_start_checks_holder_before_tab_create(self):
        """缺陷 5：swe-fix-start.sh 在建 tab 前呼叫 swe_close.py holder，找到 → SWE-FIX SKIP … 已在修（verifyfail_route 判 skip）。"""
        src = (SCRIPTS / "swe-fix-start.sh").read_text(encoding="utf-8")
        i = src.find('swe_close.py" --root "$ROOT" holder "$id")')
        self.assertGreater(i, 0)
        self.assertLess(i, src.find("herdr tab create"))
        self.assertIn('echo "SWE-FIX SKIP $hl 已在修 $id（改派）"', src)

    def test_reassign_not_masked_by_later_review_prompt(self):
        """缺陷 6：改派 D-217 後又收到只引用 PR-710-review.md 的 prompt → 仍判改派、不關。"""
        self.other_task(opened=False)
        self.ticket("PR-710-review.md", "**PR:** #710\n")
        self.transcript(f"請 Read /r/handoff/{TID}-{LBL}.md 開工", f"請接手 /r/handoff/{OTID}-{OTHER}.md", "參考 /r/handoff/PR-710-review.md 的意見")
        self.assertEqual(S.prompt_tickets(self.ctx, LBL, TID, PANE), [f"{OTID}-{OTHER}.md"])
        self.assertEqual(self.run_main(), 1)
        self.assertEqual(self.h.closed(), [])
        self.assertIn("最近 prompt", self.log())

    def test_review_prompt_after_own_ticket_closes(self):
        """缺陷 6 對照（低誤判）：較新 prompt 引用本人派工單，更舊才有別的任務 → 本人單據為準，不算改派。"""
        self.other_task(opened=False)
        self.ticket("PR-710-review.md", "**PR:** #710\n")
        self.transcript(f"請接手 /r/handoff/{OTID}-{OTHER}.md", f"回到 /r/handoff/{TID}-{LBL}.md", "參考 /r/handoff/PR-710-review.md")
        self.assertEqual(S.prompt_tickets(self.ctx, LBL, TID, PANE), [])
        self.assertEqual(self.run_main(), 0)

    def test_usage(self):
        self.assertEqual(S.main(["--root", str(self.root), LBL]), 2)


class IdleCheck(unittest.TestCase):
    """idle-check：restart-tabs／bypass-guard 送 /exit 前的背景工作檢查（0＝可重啟）。"""

    def run_(self, screen, procs=0):
        out = io.StringIO()
        with mock.patch.object(S, "screen", return_value=screen), mock.patch.object(S, "proc_busy", return_value=procs), \
                contextlib.redirect_stdout(out):
            return S.main(["idle-check", "wD:p1"]), out.getvalue()

    def test_idle(self):
        self.assertEqual(self.run_("❯\n  ⏵⏵ auto mode on (shift+tab to cycle)"), (0, ""))

    def test_shells_in_bar_or_process(self):
        self.assertEqual(self.run_("❯\n  ⏵⏵ auto mode on · 3 shells · esc to interrupt · ← 5 agents")[0], 1)
        self.assertEqual(self.run_("❯", procs=2)[0], 1)

    def test_unreadable_screen_is_not_idle(self):
        self.assertEqual(self.run_("")[0], 1)


if __name__ == "__main__":
    unittest.main()
