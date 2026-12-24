"""停放中的任務不自動重派（TLA+ 缺陷 1，handoff/PROC-tla-swe-lifecycle-coordinator.md；2026-12-24）。

情境：task PR 檢查沒過（verify-fail 比合併單新）後，lead 在該任務最新的 swe 派工單寫 `**等前置 PR：** #N`，
  park_wait.py 判 CLOSE、推進器關掉原 swe tab；規則 10 下一輪呼叫 swe-fix-start.sh。
預期：#N 仍 OPEN → `SWE-FIX SKIP <ID> 等前置 PR #N（停放中）`、不建 tab；verifyfail_route.py 記一次 log、不推 triage。
  #N 已 MERGED／CLOSED，或最新的 swe 派工單沒有標記 → 照舊開新 swe（合入後由規則 2b 的 park_wait scan 通知 lead）。
沙盒：拋棄式 git repo、沙盒版 scripts/（lib-roles.sh 的 ROOT 改指沙盒）、假 herdr／gh；不碰真 herdr、handoff/、gh。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_park_no_redispatch.py'
"""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

from test_swe_facts_stage_order import LBL, TID, Repo, age

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import park_wait as PW  # noqa: E402
import pr_lib as L  # noqa: E402
import verifyfail_route as V  # noqa: E402

FAKE_HERDR = """#!/bin/sh
echo "$*" >> "$FAKE/calls"
case "$1 $2" in
  "tab list") echo '{"result":{"tabs":[]}}' ;;
  "tab create") echo '{"result":{"root_pane":{"pane_id":"wD:p99"}}}' ;;
  "pane list") echo '{"result":{"panes":[]}}' ;;
  "agent get") echo '{"result":{"agent":{"agent_status":"idle","agent":"claude"}}}' ;;
esac
exit 0
"""
PARK_LINE = f"SWE-FIX SKIP {TID} 等前置 PR #736（停放中）"


class Sandbox(Repo):
    def setUp(self):
        super().setUp()
        base = pathlib.Path(self.tmp.name)
        self.fake = base / "fake"
        self.fake.mkdir()
        (self.fake / "herdr").write_text(FAKE_HERDR)
        (self.fake / "gh").write_text('#!/bin/sh\necho "$*" >> "$FAKE/gh-calls"\ncat "$FAKE/state"\n')
        for f in ("herdr", "gh"):
            (self.fake / f).chmod(0o755)
        self.state("OPEN")
        shutil.copytree(SCRIPTS, self.root / "scripts", ignore=shutil.ignore_patterns("__pycache__", "tests", "formal"))
        lib = self.root / "scripts" / "lib-roles.sh"
        lib.write_text(re.sub(r"(?m)^ROOT=.*$", f"ROOT={self.root}", lib.read_text()))
        self.env = dict(os.environ, FAKE=str(self.fake), PATH=f"{self.fake}:{os.environ['PATH']}", OMMD_PARK_GH=str(self.fake / "gh"),
                        MEM_GATE_MIN_MB="0", TMP_WARN_PCT="0", HOME=str(base), PARK_PR_TTL="300")
        self._gh = os.environ.get("OMMD_PARK_GH")
        os.environ["OMMD_PARK_GH"] = str(self.fake / "gh")
        # 規則 10 的前置條件：PR 紀錄、比它新的 verify-fail、之後的修正 commit、lead 在派工單寫停放標記
        self.record(ago=900)
        self.vf.write_text(f"**Task ID:** {TID}\n（head {self.head}）\n")
        age(self.vf, 600)
        (self.wt / "s.sh").write_text("echo 2\n")
        self.git("commit", "-qam", f"{TID}: fix", cwd=self.wt)
        self.ticket.write_text(f"**Task ID:** {TID}\n**等前置 PR：** #736\n\n## Reply\n")
        age(self.ticket, 300)

    def tearDown(self):
        if self._gh is None:
            os.environ.pop("OMMD_PARK_GH", None)
        else:
            os.environ["OMMD_PARK_GH"] = self._gh
        super().tearDown()

    def state(self, s):
        (self.fake / "state").write_text(s + "\n")

    def fix_start(self):
        r = subprocess.run(["bash", "-c", f"bash {self.root}/scripts/swe-fix-start.sh {TID} 2>&1 | tail -1"],
                           capture_output=True, text=True, env=self.env, check=False, timeout=200)
        return r.stdout.strip()

    def created(self):
        p = self.fake / "calls"
        return "tab create" in (p.read_text() if p.exists() else "")


class FixStart(Sandbox):
    def test_parked_open_skips(self):
        out = self.fix_start()
        self.assertEqual(out, PARK_LINE)
        self.assertFalse(self.created(), "停放中不得建 swe tab")
        self.assertEqual(list(self.hd.glob(f"{TID}-swe-*.md")), [self.ticket], "不得寫新的修正交接單")

    def test_gh_failure_still_parked(self):
        """PR #776 review：前置 PR 狀態查不到（gh 失敗）→ 不建 tab、不寫新派工單；不寫快取，下一輪重查。"""
        (self.fake / "gh").write_text('#!/bin/sh\necho "$*" >> "$FAKE/gh-calls"\nexit 1\n')
        out = self.fix_start()
        self.assertEqual(out, f"SWE-FIX SKIP {TID} 等前置 PR #736 狀態查不到（停放中）")
        self.assertFalse(self.created(), "狀態查不到不得建 swe tab")
        self.assertEqual(list(self.hd.glob(f"{TID}-swe-*.md")), [self.ticket], "不得寫新的修正交接單")
        self.assertFalse((L.Ctx(self.root).pump_dir / "park-pr-736").exists(), "查不到不寫快取")
        self.fix_start()
        self.assertEqual(len((self.fake / "gh-calls").read_text().splitlines()), 2, "下一輪重查 gh")
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(V.route(d, TID, out), "skip", "停放（查不到）行：記 log、不推 triage")

    def test_parked_uses_cache(self):
        self.assertEqual(self.fix_start(), PARK_LINE)
        self.assertEqual(self.fix_start(), PARK_LINE)
        self.assertEqual(len((self.fake / "gh-calls").read_text().splitlines()), 1, "第二輪讀 .pump/park-pr-736 快取")

    def test_prereq_merged_or_closed_redispatches(self):
        for s in ("MERGED", "CLOSED"):
            with self.subTest(s):
                self.state(s)
                shutil.rmtree(self.ctx.pump_dir, ignore_errors=True)
                for p in self.hd.glob(f"{TID}-swe-*.md"):
                    if p != self.ticket:
                        p.unlink()
                self.assertRegex(self.fix_start(), r"^SWE-FIX STARTED swe-")

    def test_marker_only_on_latest_ticket(self):
        newer = self.hd / f"{TID}-swe-90.md"
        newer.write_text(f"**Task ID:** {TID}\n\n## Reply\n")
        age(newer, 100)
        self.assertRegex(self.fix_start(), r"^SWE-FIX STARTED swe-", "較新的 swe 派工單沒有標記 → 不算停放")


class Parked(Repo):
    def setUp(self):
        super().setUp()
        self.gh = pathlib.Path(self.tmp.name) / "gh"
        self.gh.write_text("#!/bin/sh\necho OPEN\n")
        self.gh.chmod(0o755)
        self._gh = os.environ.get("OMMD_PARK_GH")
        os.environ["OMMD_PARK_GH"] = str(self.gh)

    def tearDown(self):
        if self._gh is None:
            os.environ.pop("OMMD_PARK_GH", None)
        else:
            os.environ["OMMD_PARK_GH"] = self._gh
        super().tearDown()

    def write(self, name, body):
        (self.hd / name).write_text(f"**Task ID:** {TID}\n{body}\n## Reply\n")

    def test_latest_by_number(self):
        self.write(f"{TID}-swe-83.md", "**等前置 PR：** #736\n")
        self.assertEqual(PW.parked(self.ctx, TID), (736, "OPEN"))
        self.write(f"{TID}-rel-swe-100.md", "")
        self.assertIsNone(PW.parked(self.ctx, TID), "rel-swe-100 比 swe-83 新且沒有標記")
        self.write(f"{TID}-swe-101.md", "**等前置 PR：** #740\n")
        self.assertEqual(PW.parked(self.ctx, TID), (740, "OPEN"))

    def test_other_task_prefix_ignored(self):
        self.write(f"{TID}-swe-83.md", "**等前置 PR：** #736\n")
        (self.hd / f"{TID}0-swe-99.md").write_text("**Task ID:** D-310\n")
        (self.hd / f"{TID}-x-swe-99.md").write_text("**Task ID:** D-31-x\n")
        self.assertEqual(PW.parked(self.ctx, TID), (736, "OPEN"))
        self.assertIsNone(PW.parked(self.ctx, "D-3"))

    def test_quoted_marker_and_no_ticket(self):
        self.write(f"{TID}-swe-83.md", "> **等前置 PR：** #736\n")
        self.assertIsNone(PW.parked(self.ctx, TID))
        self.assertIsNone(PW.parked(self.ctx, "D-404"))

    def test_cli(self):
        self.write(f"{TID}-swe-83.md", "**等前置 PR：** #736\n")
        run = lambda t: subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "park_wait.py"), "--root", str(self.root), "parked", t],
                                       capture_output=True, text=True, timeout=60)
        r = run(TID)
        self.assertEqual((r.returncode, r.stdout.strip()), (0, "736"))
        r = run("D-404")
        self.assertEqual((r.returncode, r.stdout.strip()), (1, ""))
        self.assertTrue((L.Ctx(self.root).pump_dir / "park-pr-736").is_file(), "CLI 用 PARK_PR_TTL 快取")


class Route(unittest.TestCase):
    def test_park_line_quiet_after_first(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(V.route(d, TID, PARK_LINE), "skip", "第一次停放：記 log、不推 triage")
            self.assertEqual(V.route(d, TID, PARK_LINE), "quiet", "同一停放：不記 log")
            self.assertEqual(V.route(d, TID, f"SWE-FIX SKIP {TID} 等前置 PR #740（停放中）"), "skip", "改等別的 PR：再記一行")
            self.assertEqual(V.route(d, "D-3", PARK_LINE), "triage", "別的任務的停放行不算")
            self.assertEqual(V.route(d, TID, "SWE-FIX SKIP 找不到 worktree（停放中）"), "triage", "只含「停放中」字樣不算")


if __name__ == "__main__":
    unittest.main()
