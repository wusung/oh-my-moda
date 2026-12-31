"""review tab 卡住回收（scripts/py/review_stuck.py、pr_pump.review_tab 的 abort、review_start 的 dontAsk 啟動參數與 gated）。
herdr 以 pr_lib.run_json／run 替身，不連真 herdr。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import sys
import tempfile
import time
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import pr_lib as L  # noqa: E402
import pr_pump  # noqa: E402
import review_start as RS  # noqa: E402
import review_stuck as S  # noqa: E402


def setUpModule():
    """不讀本機的 agent-model 旗標檔（測試的預期值是沒有旗標時的預設模型）。"""
    p = mock.patch.object(RS, "agent_model_flag", return_value="")
    p.start()
    unittest.addModuleCleanup(p.stop)

H1 = "a" * 40
H2 = "b" * 40
SNAP = "\n".join(f"line {i}" for i in range(60)) + "\nDo you want to proceed?\n❯ 1. Yes\n  2. No"


class FakeHerdr:
    def __init__(self, status="working", pane="wD:pR", tab="wD:tR"):
        self.status, self.pane, self.tab, self.calls = status, pane, tab, []

    def run_json(self, cmd, timeout=60, cwd=None):
        self.calls.append(cmd)
        if cmd[:3] == ["herdr", "pane", "list"]:
            if self.status is None:
                return None
            return {"result": {"panes": [{"pane_id": self.pane, "tab_id": self.tab, "agent_status": self.status}]}}
        return None

    def run(self, cmd, timeout=120, input=None, cwd=None, env=None):
        self.calls.append(cmd)
        if cmd[:3] == ["herdr", "pane", "read"]:
            return 0, SNAP, ""
        if cmd[:3] == ["herdr", "tab", "close"]:
            return 0, "", ""
        return 1, "", "unexpected"

    def closed(self):
        return [c[3] for c in self.calls if c[:3] == ["herdr", "tab", "close"]]


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.ctx = L.Ctx(self.tmp.name)
        self.ctx.coord.mkdir(parents=True)
        self.ctx.handoff.mkdir(parents=True)
        self.ctx.pump_dir.mkdir()
        self.h = FakeHerdr()
        for name in ("run_json", "run"):
            p = mock.patch.object(L, name, getattr(self.h, name))
            p.start()
            self.addCleanup(p.stop)
        self.t0 = time.time()

    def rec(self, n=7, h=H1, pane="wD:pR", age=0, who="pr/x"):
        self.ctx.review_rec.write_text(f"{n} {h} {pane} {int(self.t0 - age)} {who}\n")
        past = self.t0 - age - 1
        os.utime(self.ctx.review_rec, (past, past))

    def tab(self, dt=0):
        """規則 10c 逐分頁判斷（pr_pump.review_tabs）的第一筆動作；沒有 → none。"""
        lines = pr_pump.review_tabs(self.ctx, "", now=self.t0 + dt)
        return lines[0].split("\t")[0] if lines else "none"

    def log(self):
        return self.ctx.log_file.read_text(encoding="utf-8") if self.ctx.log_file.exists() else ""


class Blocked(Base):
    def test_blocked_10min_aborts_and_requeues(self):
        self.rec(age=200)
        self.h.status = "blocked"
        self.assertEqual(self.tab(), "nudge", "剛看到 blocked → 開始計時，不回收")
        self.assertTrue((self.ctx.pump_dir / f"review-blocked-7-{H1[:12]}").exists())
        self.assertEqual(self.tab(599), "nudge", "未滿 600 秒")
        self.assertEqual(self.h.closed(), [])
        self.assertEqual(self.tab(600), "abort")
        self.assertEqual(self.h.closed(), ["wD:tR"], "關推進器開的 review tab")
        self.assertEqual(S.aborts(self.ctx, "7", H1), 1)
        self.assertFalse(S.gated(self.ctx, "7", H1), "第 1 次：之後仍可重審")
        stuck = (self.ctx.pump_dir / f"review-stuck-7-{H1[:12]}.txt").read_text(encoding="utf-8")
        self.assertIn("Do you want to proceed?", stuck)
        self.assertNotIn("line 22\n", stuck, "只留最後 40 行")
        self.assertIn("line 23\n", stuck)
        wait = self.ctx.pump_dir / f"review-wait-7-{H1[:12]}"
        self.assertAlmostEqual(wait.stat().st_mtime, self.t0 + 600, delta=1, msg="排到佇列最後")
        self.assertFalse((self.ctx.pump_dir / f"review-blocked-7-{H1[:12]}").exists())
        self.assertIn("review PR #7（head aaaaaaaaaaaa）卡住：herdr 狀態 blocked 已 10 分", self.log())
        self.assertFalse(S.ticket_path(self.ctx, "7").exists(), "第 1 次不交 coordinator")

    def test_unblocked_resets_timer(self):
        self.rec(age=200)
        self.h.status = "blocked"
        self.tab()
        self.h.status = "working"
        self.assertEqual(self.tab(300), "nudge")
        self.assertFalse((self.ctx.pump_dir / f"review-blocked-7-{H1[:12]}").exists())
        self.h.status = "blocked"
        self.assertEqual(self.tab(700), "nudge", "重新 blocked → 重新計時")
        self.assertEqual(self.tab(1299), "nudge")
        self.assertEqual(self.tab(1300), "abort")

    def test_herdr_unknown_keeps_timer(self):
        self.rec(age=200)
        self.h.status = "blocked"
        self.tab()
        self.h.status = None
        self.assertEqual(self.tab(650), "nudge", "herdr 查不到 → 狀態不明，不回收也不重設")
        self.assertTrue((self.ctx.pump_dir / f"review-blocked-7-{H1[:12]}").exists())
        self.assertEqual(self.tab(5000), "nudge", "開工已逾 45 分但查不到 tab → 不回收、不計次")
        self.assertEqual(S.aborts(self.ctx, "7", H1), 0)

    def test_verdict_closes_without_herdr(self):
        self.rec(age=5000)
        self.ctx.review_file(7).write_text(f"## Reply\n**Head：** {H1}\n**Review：** PASS\n")
        self.assertEqual(self.tab(), "close")
        self.assertEqual([c[:3] for c in self.h.calls], [["herdr", "pane", "list"]], "判定已成立 → 只查 pane 列表、不回收")

    def test_creating_pane_untouched(self):
        self.rec(pane="-", age=5000)
        self.assertEqual(self.tab(), "none")
        self.assertFalse([c for c in self.h.calls if c[:2] == ["herdr", "tab"] or c[:2] == ["herdr", "pane"] and c[2:3] == ["read"]])


class Timeout(Base):
    def test_no_verdict_45min_aborts(self):
        self.h.status = "idle"
        self.rec(age=2699)
        self.assertEqual(self.tab(), "nudge")
        self.assertEqual(self.tab(1), "abort")
        self.assertIn("開工 45 分仍無判定（狀態 idle）", self.log())

    def test_env_override(self):
        self.rec(age=200)
        with mock.patch.dict(os.environ, {"REVIEW_MAX_AGE": "100"}):
            self.assertEqual(self.tab(), "abort")


class SecondAbort(Base):
    def test_second_abort_writes_ticket_and_gates(self):
        self.h.status = "blocked"
        for _ in range(2):
            self.t0 += 1000
            self.rec(age=200)
            self.tab()
            self.assertEqual(self.tab(600), "abort")
        self.assertTrue(S.gated(self.ctx, "7", H1))
        self.assertFalse(S.gated(self.ctx, "7", H2), "新 head 重新計數")
        t = S.ticket_path(self.ctx, "7").read_text(encoding="utf-8")
        self.assertIn(f"**PR head：** {H1}", t)
        self.assertIn("Do you want to proceed?", t)
        self.assertIn(f"review-abort-7-{H1[:12]}", t)
        self.assertTrue(t.rstrip().endswith("## Reply"))
        self.assertIn("交 coordinator（不再自動重審此 head）", self.log())
        before = t
        self.t0 += 1000
        self.rec(age=200)
        self.tab()
        self.assertEqual(self.tab(600), "abort")
        self.assertEqual(S.ticket_path(self.ctx, "7").read_text(encoding="utf-8"), before, "同一 head 不重寫單")

    def test_review_start_refuses_gated_head(self):
        (self.ctx.pump_dir / f"review-abort-7-{H1[:12]}").write_text("2\n")
        with mock.patch.object(L, "ensure_commit", return_value=True):
            with self.assertRaises(RS.Skip) as e:
                RS.start(self.ctx, "pr/x", "7", H1)
        self.assertIn("已卡住被回收 2 次", e.exception.msg)
        self.assertEqual(e.exception.code, 0)
        self.assertFalse(self.ctx.review_rec.exists(), "不動開工紀錄、不開 tab")


class Launch(unittest.TestCase):
    def test_dont_ask_and_minimal_allow(self):
        f = pathlib.Path("/r/handoff/PR-9-review.md")
        s = RS.review_settings(f)["permissions"]
        self.assertEqual(s["defaultMode"], "dontAsk")
        self.assertEqual(s["allow"], ["Read", "Grep", "Glob", "Edit(//r/handoff/PR-9-review.md)"], "只允許 Edit 本 PR 的 review 單")
        self.assertFalse(any(a.startswith(("Bash", "Write", "WebFetch", "WebSearch")) for a in s["allow"]))
        self.assertIn("Write", s["deny"])
        self.assertIn("Read(~/.config/litellm-moda/**)", s["deny"])
        json.dumps(s)
        cmd = RS.launch_cmd("/r/x/review-settings.json")
        self.assertIn("--permission-mode dontAsk --settings '/r/x/review-settings.json'", cmd)
        self.assertNotIn("dangerously", cmd)
        dis = cmd.split("--disallowedTools '", 1)[1].rstrip("'").split(",")
        for t in ("Bash", "AskUserQuestion", "EnterPlanMode", "ExitPlanMode", "WebFetch", "Agent"):
            self.assertIn(t, dis)
        self.assertTrue(cmd.startswith(f"env OMMD_AGENT_ROLE=review CLAUDE_MODA_MODEL={RS.REVIEW_MODEL_DEFAULT} moda --setting-sources user "))


class ScanSkipsGated(Base):
    """pr_pump worker：最久等待的 head 已 gated → 跳過，改開下一張（不卡住佇列）。"""
    def test_gated_head_skipped(self):
        for n, h, age in (("7", H1, 9000), ("8", H2, 100)):
            w = self.ctx.pump_dir / f"review-wait-{n}-{h[:12]}"
            w.touch()
            os.utime(w, (self.t0 - age, self.t0 - age))
        (self.ctx.pump_dir / f"review-abort-7-{H1[:12]}").write_text("2\n")
        prs = [{"number": 7, "headRefName": "pr/a", "headRefOid": H1}, {"number": 8, "headRefName": "pr/b", "headRefOid": H2}]
        checks = {"pr/a": f"PR WAIT #7 u {H1}", "pr/b": f"PR WAIT #8 u {H2}"}

        def run(cmd, timeout=120, input=None, cwd=None, env=None):
            if cmd[:2] == ["bash", str(self.ctx.root / "scripts" / "pr-merge.sh")] and cmd[2] == "--check":
                return 0, checks[cmd[3]] + "\n", ""
            return 1, "", ""
        spawned = []
        with mock.patch.object(L, "gh_login", return_value="me"), \
                mock.patch.object(L, "run_json", return_value=prs), \
                mock.patch.object(L, "run", run), \
                mock.patch.object(L, "own_task_pr", return_value=False), \
                mock.patch.object(L, "own_pr", return_value=True), \
                mock.patch.object(L, "gh_repo", return_value=""), \
                mock.patch.object(L, "pane_ids", return_value=set()), \
                mock.patch.object(pr_pump, "land_merged_tasks", return_value=[]), \
                mock.patch.object(pr_pump, "main_ci", return_value=None), \
                mock.patch.object(pr_pump, "spawn", lambda cmd, log: spawned.append(cmd)):
            prs[0]["baseRefName"] = prs[1]["baseRefName"] = "main"
            self.assertEqual(pr_pump.worker(self.ctx, False, now=self.t0), 0)
        self.assertEqual([c[2:6] for c in spawned], [["--reserved", "pr/b", "8", H2]], "gated 的 #7 跳過，開 #8")


if __name__ == "__main__":
    unittest.main()
