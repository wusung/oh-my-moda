"""TLA+ 反例（scripts/formal/README.md「反例與修正」）對照真實腳本的回歸測試。

拋棄式 git repo、假 herdr／gh、沙盒版 scripts/（ROOT 改指沙盒）；不碰真 herdr、handoff/、gh。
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
from concurrent.futures import ThreadPoolExecutor
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "tests"))
sys.path.append(str(SCRIPTS / "py"))
from test_swe_facts_stage_order import LBL, TID, Repo, age  # noqa: E402

import park_wait as PW  # noqa: E402
import swe_close as SC  # noqa: E402
import swe_facts as SF  # noqa: E402
import swe_slot as SL  # noqa: E402

TAB, PANE = "wD:t9", "wD:p90"
NO_TABS = json.dumps({"result": {"tabs": []}})
OPEN_TABS = json.dumps({"result": {"tabs": [{"tab_id": TAB, "label": LBL}]}})
PANES = json.dumps({"result": {"panes": [{"pane_id": PANE, "tab_id": TAB, "agent_status": "done"}]}})
FAKE_HERDR = """#!/bin/sh
echo "$*" >> "$FAKE/calls"
case "$1 $2" in
  "tab list") cat "$FAKE/tabs" ;;
  "tab create") echo '{"result":{"root_pane":{"pane_id":"wD:p99"}}}' ;;
  "pane list") cat "$FAKE/panes" ;;
  "pane read") cat "$FAKE/screen" 2>/dev/null ;;
  "agent get") echo '{"result":{"agent":{"agent_status":"idle","agent":"claude"}}}' ;;
esac
exit 0
"""


class Sandbox(Repo):
    def setUp(self):
        super().setUp()
        base = pathlib.Path(self.tmp.name)
        self.fake = base / "fake"
        self.fake.mkdir()
        (self.fake / "herdr").write_text(FAKE_HERDR)
        (self.fake / "gh").write_text('#!/bin/sh\ncat "$FAKE/state"\n')
        for f in ("herdr", "gh"):
            (self.fake / f).chmod(0o755)
        (self.fake / "tabs").write_text(NO_TABS)
        (self.fake / "panes").write_text(PANES)
        self.state("OPEN")
        shutil.copytree(SCRIPTS, self.root / "scripts", ignore=shutil.ignore_patterns("__pycache__", "tests", "formal"))
        lib = self.root / "scripts" / "lib-roles.sh"
        lib.write_text(re.sub(r"(?m)^ROOT=.*$", f"ROOT={self.root}", lib.read_text()))
        self.env = dict(os.environ, FAKE=str(self.fake), PATH=f"{self.fake}:{os.environ['PATH']}", OMMD_PARK_GH=str(self.fake / "gh"),
                        MEM_GATE_MIN_MB="0", TMP_WARN_PCT="0", HOME=str(base))
        p = mock.patch.dict(os.environ, {"FAKE": str(self.fake), "OMMD_PARK_GH": str(self.fake / "gh")})
        p.start()
        self.addCleanup(p.stop)

    def state(self, s):
        (self.fake / "state").write_text(s + "\n")

    def sh(self, cmd):
        return subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, env=self.env, check=False, timeout=200).stdout.strip()

    def commit_more(self):
        (self.wt / "s.sh").write_text("echo 2\n")
        self.git("commit", "-qam", f"{TID}: fix", cwd=self.wt)

    def park_ticket(self, ago):
        self.ticket.write_text(f"**Task ID:** {TID}\n**等前置 PR：** #736\n\n## Reply\n")
        age(self.ticket, ago)


class Counterexamples(Sandbox):
    def test_1_parked_task_is_not_redispatched(self):
        """停放中（標記＋前置 PR OPEN＋原 tab 已關）且 verify-fail 較新 → swe-fix-start.sh 不開新 swe。"""
        self.record(ago=900)
        self.vf.write_text(f"**Task ID:** {TID}\n（head {self.head}）\n")
        age(self.vf, 600)
        self.commit_more()
        self.park_ticket(300)          # lead 在修正單寫上停放標記
        self.assertEqual(SF.facts(self.ctx, LBL)[0], "handoff")
        # pump.sh 規則 10 的前置條件：合併單判 fail
        self.assertEqual(self.sh(f". {self.root}/scripts/lib-roles.sh; merge_facts {self.mr} | cut -f1"), "fail")
        self.assertEqual(PW.evaluate(self.ctx, LBL, TAB, str(self.wt), PANES)[0], "CLOSE")
        out = self.sh(f"bash {self.root}/scripts/swe-fix-start.sh {TID} 2>&1 | tail -1")
        self.assertRegex(out, r"^SWE-FIX SKIP .*等前置 PR #736")
        self.state("MERGED")           # 對照：前置 PR 有結果就恢復派修
        for cache in (self.root / "docs/coordination/.pump").glob("park-*"):
            cache.unlink()             # PR 狀態快取 300 秒
        out = self.sh(f"bash {self.root}/scripts/swe-fix-start.sh {TID} 2>&1 | tail -1")
        self.assertRegex(out, r"^SWE-FIX STARTED swe-")

    def test_2_previous_pr_record_does_not_hide_resume(self):
        """同一分支已有舊 PR 紀錄（修正輪）的停放任務：前置 PR 合入後 2b 仍通知 lead。"""
        self.record(ago=900)
        self.commit_more()
        self.park_ticket(300)
        self.assertEqual(SF.facts(self.ctx, LBL)[0], "handoff")
        self.assertEqual(PW.evaluate(self.ctx, LBL, TAB, str(self.wt), PANES)[0], "CLOSE")
        self.state("MERGED")
        self.assertEqual(len(PW.scan(self.ctx, 0, NO_TABS)), 1)

    def test_2_archived_record_does_not_hide_resume(self):
        """紀錄已歸檔（task PR 作廢）後同一 worktree 重做並停放：仍通知 lead。"""
        self.record(ago=900, path=self.hd / "archive" / f"{TID}-merge-platform.md")
        self.commit_more()
        self.park_ticket(300)
        self.assertEqual(SF.facts(self.ctx, LBL)[0], "handoff")
        self.state("MERGED")
        self.assertEqual(len(PW.scan(self.ctx, 0, NO_TABS)), 1)

    def test_3_closed_notice_tells_lead_the_tab_is_open(self):
        """前置 PR 關閉、原 tab 仍開著：2b 通知 lead（PR #778 裁決），並要求先由原 swe 收尾，不另派第二個 swe。"""
        self.park_ticket(300)
        self.state("CLOSED")
        PW.decided_after_marker(self.ctx, TID, 736, self.ticket.read_text(), str(self.hd) + "/", str(self.ticket), "OPEN")
        (key, msg), = PW.scan(self.ctx, 0, OPEN_TABS)
        self.assertEqual(key, f"park-{TID}-pr736-closed")
        self.assertIn("仍開著", msg)
        self.assertNotIn("仍開著", PW.scan(self.ctx, 0, NO_TABS)[0][1])

    def test_5_dedupe_sees_reassigned_tab(self):
        """swe-83 已被改派修 D-99（swe_close 認得），swe-fix-start.sh D-99 不再開一個 swe。"""
        other = pathlib.Path(f"{self.root}-wt") / "D-99-swe-90"
        self.git("worktree", "add", "-q", "-b", "D-99-swe-90", str(other), "main")
        (other / "t.sh").write_text("t\n")
        self.git("add", "t.sh", cwd=other)
        self.git("commit", "-qm", "D-99: t", cwd=other)
        h = self.git("rev-parse", "HEAD", cwd=other)
        self.record(head=h, path=self.hd / "D-99-merge-platform.md", branch="D-99-swe-90", ago=900)
        vf = self.hd / "D-99-verify-fail.md"
        vf.write_text(f"**Task ID:** D-99\n執行者：{LBL}\n（head {h}）\n")
        age(vf, 600)
        (self.fake / "tabs").write_text(OPEN_TABS)
        self.assertIn("D-99", SC.reassigned(self.ctx, LBL, TID, PANE, []))
        out = self.sh(f"bash {self.root}/scripts/swe-fix-start.sh D-99 2>&1 | tail -1")
        self.assertRegex(out, r"^SWE-FIX SKIP")
        self.assertNotIn("tab create", (self.fake / "calls").read_text())

    def test_6_lead_reservation_blocks_auto_fix(self):
        """lead 的 hook 已放行（預約）但 tab 還沒建立 → 自動派修不得用掉同一個名額。"""
        self.record(ago=900)
        self.vf.write_text(f"**Task ID:** {TID}\n（head {self.head}）\n")
        age(self.vf, 600)
        cap = self.sh(f". {self.root}/scripts/lib-roles.sh; echo $CAP")
        tabs = [{"tab_id": f"wD:t{i}", "label": f"swe-{900 + i}"} for i in range(int(cap) - 1)]
        (self.fake / "tabs").write_text(json.dumps({"result": {"tabs": tabs}}))
        self.assertRegex(self.sh(f". {self.root}/scripts/lib-roles.sh; swe_slot swe-999 $CAP"), rf"^SWE-SLOT OK {cap}/{cap}$")
        fix = f"bash {self.root}/scripts/swe-fix-start.sh {TID} 2>&1 | tail -1"
        self.assertRegex(self.sh(fix), rf"^SWE-FIX SKIP .*{cap}/{cap}")
        (self.root / "docs/coordination/.pump/swe-slot.json").unlink()      # 對照：沒有預約就會開
        self.assertRegex(self.sh(fix), r"^SWE-FIX STARTED swe-")

    def test_7_woken_agent_is_not_closed(self):
        """推進器本輪開頭 agent 閒置，核對後才被喚醒 → 停放與一般路徑都不關 tab。"""
        self.park_ticket(300)
        for status, closed in (("working", 0), ("blocked", 0), ("idle", 1)):
            with self.subTest(status=status):
                (self.fake / "calls").write_text("")
                (self.fake / "panes").write_text(PANES.replace("done", status))
                self.sh(f"python3 -I {self.root}/scripts/py/park_wait.py --root {self.root} pump {LBL} {TAB} {self.wt} <<<'{PANES}'")
                self.assertEqual((self.fake / "calls").read_text().count(f"tab close {TAB}"), closed)

    def test_7_unknown_status_counts_as_working(self):
        with mock.patch.object(SC.L, "run_json", return_value=None):
            self.assertTrue(SC.tab_working(TAB))


class Slot(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.state = pathlib.Path(d.name) / "p" / "swe-slot.json"

    def take(self, label, tabs=(), cap=2, now=1000):
        return SL.take(self.state, tabs, label, cap, now)

    def test_reservation_counts_until_it_expires(self):
        self.assertEqual(self.take("swe-1", ["swe-9"]), (True, 2))
        self.assertEqual(self.take("swe-2", ["swe-9"]), (False, 2))
        self.assertEqual(self.take("swe-1", ["swe-9"]), (True, 2), "同一 label 不重複計")
        self.assertEqual(self.take("swe-2", ["swe-9", "swe-1"]), (False, 2), "tab 出現後不重複計")
        self.assertEqual(self.take("swe-2", ["swe-9"], now=1000 + SL.TTL), (True, 2), "過期")

    def test_kinds_do_not_share_slots(self):
        tabs = ["swe-ommd", "lead", "swe-foo", "rel-swe-3"]
        self.assertEqual(self.take("swe-1", tabs), (True, 2), "非數字命名佔名額；swe-ommd 與 rel-swe 不佔")
        self.assertEqual(self.take("rel-swe-4", tabs), (True, 2))

    def test_damaged_state_falls_back_to_tabs(self):
        self.take("swe-1")
        for text in ("{", "[]", '{"swe-1": null}'):
            self.state.write_text(text)
            self.assertEqual(self.take("swe-2", ["swe-9"]), (True, 2))

    def test_concurrent_takers_never_exceed_the_cap(self):
        with ThreadPoolExecutor(16) as pool:
            got = list(pool.map(lambda i: self.take(f"swe-{i}", cap=3), range(16)))
        self.assertEqual(sum(ok for ok, _ in got), 3)

    def test_cli_exit_codes(self):
        def cli(label, stdin):
            return subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "swe_slot.py"), "--root", str(self.state.parent), "take", label, "--cap", "1"],
                                  input=stdin, capture_output=True, text=True, check=False)
        self.assertEqual((cli("swe-1", NO_TABS).stdout, cli("swe-2", NO_TABS).stdout), ("SWE-SLOT OK 1/1\n", "SWE-SLOT FULL 1/1\n"))
        self.assertEqual([cli("swe-1", ""), cli("lead", NO_TABS)][0].returncode, 2)
        self.assertEqual(cli("lead", NO_TABS).returncode, 2)


if __name__ == "__main__":
    unittest.main()
