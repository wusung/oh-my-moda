"""scripts/py/work_time.py：平常工作耗時（使用者 2026-12-27）。HOME 用暫存目錄，不查 GitHub。
執行：python3 scripts/tests/test_work_time.py
"""
import contextlib
import io
import json
import pathlib
import sys
import tempfile
import time
import unittest

sys.path.append(str(pathlib.Path(__file__).resolve().parents[1] / "py"))
import work_time as T  # noqa: E402

T0 = int(time.time()) - 7200


def iso(s):
    return time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(T0 + s))


class WorkTime(unittest.TestCase):
    def setUp(self):
        self.td = tempfile.TemporaryDirectory()
        self.addCleanup(self.td.cleanup)
        self.home = pathlib.Path(self.td.name)
        saved = T.HOME, T.STORE, T.prs
        self.addCleanup(lambda: [setattr(T, k, v) for k, v in zip(("HOME", "STORE", "prs"), saved)])
        T.HOME, T.STORE = self.home, self.home / "state/work-time.jsonl"
        T.prs = lambda: {"D-1-swe-1": (7, "MERGED"), "D-2-swe-2": (8, "OPEN")}
        (self.home / "docs/coordination").mkdir(parents=True)
        (self.home / ".moda/sessions").mkdir(parents=True)

    def run_cmd(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(T.main(list(argv)), 0)
        return out.getvalue()

    def collect(self):
        self.run_cmd("collect", "--root", str(self.home))
        return {(d["agent"], d["task"]): d for d in T.rows(T.STORE)}

    def claude(self, task, model="nim/x", name="a"):
        cwd = f"/w/oh-my-moda-wt/{task}/oh-my-moda"
        a = lambda s, i, m=model: {"type": "assistant", "timestamp": iso(s), "cwd": cwd, "message": {"id": i, "model": m, "usage": {"output_tokens": 5}, "content": []}}
        u = lambda s, c: {"type": "user", "timestamp": iso(s), "cwd": cwd, "message": {"content": c}}
        res = [{"type": "tool_result", "content": "x"}]
        ev = [u(0, "go"), a(10, "m1"), a(12, "m1"), u(42, res), a(50, "m2"), u(1050, "next"), a(1060, "m3")]   # 50→1050 閒置不計
        d = self.home / f".claude/projects/-w-oh-my-moda-wt-{task}"
        d.mkdir(parents=True, exist_ok=True)
        (d / f"{name}.jsonl").write_text("".join(json.dumps(x) + "\n" for x in ev) + '{"type": "assis', encoding="utf-8")

    def ommd(self, sid, task, start, name=None):
        s = self.home / ".moda/sessions"
        (s / f"{sid}.json").write_text(json.dumps({"id": sid, "created_unix": T0 + start, "last_used_unix": T0 + start + 5, "task": task, "name": name,
                                                   "cwd": f"/w/oh-my-moda-wt/{task}/oh-my-moda"}), encoding="utf-8")
        msgs = [{"type": "user", "text": "go"}, {"type": "assistant", "usage": {"api_duration_ms": 20000, "output_tokens": 3}}, {"type": "tool_result"}]
        (s / f"{sid}.messages.jsonl").write_text("".join(json.dumps(m) + "\n" for m in msgs), encoding="utf-8")

    def log(self, *rows):
        (self.home / "docs/coordination/patrol.log").write_text("".join(
            f"{time.strftime('%Y-%m-%d %H:%M:%S', time.localtime(T0 + s))} [ommd-report] p → {st}\n" for s, st in rows), encoding="utf-8")

    def test_claude_model_and_tool_time_without_idle(self):
        self.claude("D-1-swe-1")
        self.claude("D-1-swe-1", name="b")   # 第二個 session（退回修正）加總
        o = self.collect()[("claude", "D-1-swe-1")]
        self.assertEqual((o["model_s"], o["tool_s"], o["calls"], o["tools"], o["out"], o["sessions"]), (60, 60, 6, 2, 30, 2))
        self.assertEqual((o["model"], o["pr"], o["pr_state"]), ("nim/x", 7, "MERGED"))
        self.assertEqual(self.collect()[("claude", "D-1-swe-1")]["model_s"], 60, "重跑不重複累計")

    def test_ommd_active_time_ignores_test_runs_and_idle(self):
        self.ommd("s1", "D-2-swe-2", 0, name="D-2-swe-2")
        self.ommd("t1", "D-2-swe-2", 30)   # cargo test 起的 ommd：沒有 name，不切斷時段
        self.log((0, "working"), (100, "idle"), (500, "working"), (560, "blocked"))
        o = self.collect()[("ommd", "D-2-swe-2")]
        self.assertEqual((o["model_s"], o["tool_s"], o["calls"], o["tools"]), (20, 140, 1, 1))

    def test_next_ommd_task_ends_previous(self):
        self.ommd("s1", "D-1-swe-1", 0, name="D-1-swe-1")
        self.ommd("s2", "D-2-swe-2", 200, name="D-2-swe-2")
        self.log((0, "working"), (300, "idle"))
        got = self.collect()
        self.assertEqual((got[("ommd", "D-1-swe-1")]["tool_s"], got[("ommd", "D-2-swe-2")]["tool_s"]), (180, 80))

    def test_model_kept_after_ommd_exits_and_report_same_model_only(self):
        self.ommd("s1", "D-2-swe-2", 0, name="D-2-swe-2")
        self.log((0, "working"), (100, "idle"))
        self.addCleanup(setattr, T, "ommd_model", T.ommd_model)
        T.ommd_model = lambda sid: "nim/x"
        self.collect()
        T.ommd_model = lambda sid: ""
        self.assertEqual(self.collect()[("ommd", "D-2-swe-2")]["model"], "nim/x")
        self.claude("D-1-swe-1")
        self.claude("D-3-swe-3", model="haiku")
        self.collect()
        out = self.run_cmd("report")
        self.assertEqual(sum(line.startswith("| nim/x |") for line in out.splitlines()), 2)
        self.assertNotIn("haiku", out)
        self.assertIn("樣本不足", out)

    def test_every_skips_until_due(self):
        self.collect()
        self.assertIn("SKIP", self.run_cmd("collect", "--root", str(self.home), "--every", "3600"))


if __name__ == "__main__":
    unittest.main()
