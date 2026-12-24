"""審查佇列優先級（review_prio.py）與審查收尾快速路徑（review_next.py）；REVIEW-QUEUE-throughput 2026-12-23。
herdr、gh 一律用假的（PATH 前置 fake bin）；review-start.sh 以 mock 攔截 pr_pump.spawn，不真的開 tab。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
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
import pr_pump as P  # noqa: E402
import review_next as N  # noqa: E402
import review_prio as R  # noqa: E402
import review_queue as Q  # noqa: E402
import review_state as S  # noqa: E402

H1, H2, H3, H4 = "a" * 40, "b" * 40, "c" * 40, "d" * 40


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "repo"
        self.ctx = L.Ctx(self.root)
        self.ctx.handoff.mkdir(parents=True)
        self.ctx.pump_dir.mkdir(parents=True)
        self.bin = pathlib.Path(self.tmp.name) / "bin"
        self.bin.mkdir()
        self._path = os.environ.get("PATH", "")
        os.environ["PATH"] = f"{self.bin}:{self._path}"
        L._CACHE.clear()

    def tearDown(self):
        os.environ["PATH"] = self._path
        self.tmp.cleanup()

    def fake(self, name, body):
        f = self.bin / name
        f.write_text("#!/usr/bin/env bash\n" + body + "\n")
        f.chmod(0o755)

    def age(self, p, sec):
        t = time.time() - sec
        os.utime(p, (t, t))

    def blocker(self, name, tid, extra="", reply=""):
        f = self.ctx.handoff / name
        f.write_text(f"**Task ID:** {tid}\n**To:** swe-3\n**Background:** {extra or '出版阻斷：v0.8.0-rc.17'}\n\n## Reply\n" + reply,
                     encoding="utf-8")
        return f

    def rows(self, *rs):
        """rs：(n, 分支, head, 開始等幾秒前)；寫 prq-scan 與 review-wait 標記。"""
        P.results_path(self.ctx).write_text("".join(f"{n}\t{br}\t{h}\tPR WAIT #{n} u {h}\t\n" for n, br, h, _ in rs))
        for n, _, h, ago in rs:
            w = self.ctx.pump_dir / f"review-wait-{n}-{h[:12]}"
            w.touch()
            self.age(w, ago)


class Prio(Base):
    def test_branch_kinds(self):
        for br, want in (("RELEASE-v0.8.0-unseal", 0), ("REGRESS-x", 0), ("FIX-y", 0), ("pr/backport-unseal", 0), ("SA-70-backport-v0.7.0", 0),
                         ("pr/foo", 1), ("SA-200-swe-1", 1), ("pr/backporting", 1)):
            with self.subTest(br=br):
                self.assertEqual(R.priority(self.ctx, br, set())[0], want)

    def test_blocker_ticket_ids(self):
        self.blocker("D-117-swe-20262001.md", "D-117")
        self.blocker("D-118-swe-20262002.md", "D-118", reply="**Done：** 已修，PR #630\n")  # swe Done＝已交 PR、等審 → 仍算
        self.blocker("D-124-swe-20262006.md", "D-124", reply="**作廢：** lead 裁決排除\n")  # 撤銷 → 不算
        self.blocker("D-125-swe-20262007.md", "D-125", reply="- **取消** 需求撤回\n")       # 撤銷 → 不算
        old = self.blocker("D-119-swe-20262003.md", "D-119")
        self.age(old, 8 * 86400)                                                           # 超過 7 天 → 不算
        self.blocker("D-120-swe-20262004.md", "D-120", extra="一般修正")                   # 沒有出版阻斷字樣 → 不算
        self.blocker("D-121-merge-platform.md", "D-121")                                   # PR 紀錄（作者可自寫）→ 不算
        self.blocker("D-122-swe-20262005.md", "D-122", extra="RELEASE-fail-v0.9.0-rc.6-triage.md 的阻擋項")
        (self.ctx.handoff / "D-123-lead.md").write_text("**Task ID:** D-123\n**To:** lead\n出版阻斷\n", encoding="utf-8")   # 不是派給 swe → 不算
        ids = R.blocker_ids(self.ctx)
        self.assertEqual(ids, {"D-117", "D-118", "D-122"})
        self.assertEqual(R.priority(self.ctx, "D-117-swe-20262001", ids), (0, "D-117 為出版阻斷單的任務"))
        self.assertEqual(R.priority(self.ctx, "D-124-swe-20262006", ids)[0], 1)

    def test_blocker_negated_wording(self):
        """否定寫法不算出版阻斷（同規則 3e 的 blocker_ref.refs_blocker；D-193「不擋出版」，PR #714 review）。"""
        self.blocker("D-193-swe-20262301.md", "D-193", extra="D-193 修正（不擋出版）")
        self.blocker("D-194-swe-20262302.md", "D-194", extra="非出版阻斷，排一般優先序")
        self.blocker("D-195-swe-20262303.md", "D-195", extra="not blocking the release; release is not blocked")
        self.blocker("D-196-swe-20262304.md", "D-196", extra="不卡出版，也不阻斷出版")
        self.blocker("D-197-swe-20262305.md", "D-197", extra="本項不擋出版；但 RELEASE-fail-v0.9.0-rc.6-triage.md 擋出版")   # 肯定與否定並存 → 仍算
        ids = R.blocker_ids(self.ctx)
        self.assertEqual(ids, {"D-197"})
        self.assertEqual(R.priority(self.ctx, "D-193-swe-20262301", ids)[0], 1)
        items = [(100, 5, "5", "pr/foo", H1), (300, 9, "9", "D-193-swe-20262301", H2)]
        self.assertEqual([x[2] for x in R.order(self.ctx, items)], ["5", "9"])   # 不插隊：同級依開始等的時間（5 較早）

    def test_done_blocker_pr_waiting_review_first(self):
        # swe 寫完 Done 才開 PR（D-084 PR #630 實例）：PR 仍等審 → 照樣先審
        self.blocker("D-118-swe-20262002.md", "D-118", reply="**Done：** 已修，PR #630\n")
        items = [(50, 3, "3", "pr/foo", H1), (100, 5, "5", "SA-1-swe-1", H2), (300, 8, "8", "D-118-swe-20262002", H3)]
        self.assertEqual([x[2] for x in R.order(self.ctx, items)], ["8", "3", "5"])

    def test_order_blocker_first_then_oldest(self):
        self.blocker("D-117-swe-1.md", "D-117")
        items = [(100, 5, "5", "SA-1-swe-1", H1), (300, 9, "9", "pr/backport-unseal", H2), (200, 7, "7", "D-117-swe-1", H3),
                 (50, 3, "3", "pr/foo", H4)]
        self.assertEqual([x[2] for x in R.order(self.ctx, items)], ["7", "9", "3", "5"])

    def test_review_queue_position_uses_priority(self):
        now = time.time()
        self.rows(("5", "SA-1-swe-1", H1, 900), ("9", "pr/backport-unseal", H2, 60))
        rows = P.read_results(self.ctx)
        self.assertEqual(Q.waiting(self.ctx, rows, now), ["9", "5"])
        self.assertEqual(Q.position(self.ctx, rows, "5", now), (2, 2))


class Next(Base):
    def setUp(self):
        super().setUp()
        self.spawned = []
        p = mock.patch.object(P, "spawn", side_effect=lambda cmd, log: self.spawned.append(cmd))
        p.start()
        self.addCleanup(p.stop)
        self.herdr(status="idle")
        self.gh({})

    def herdr(self, status="idle", panes='[{"pane_id":"wD:pR","tab_id":"t9"}]'):
        log = pathlib.Path(self.tmp.name) / "herdr.log"
        self.fake("herdr", f"""echo "$*" >> {log}
case "$1 $2" in
  "pane list") echo '{{"result":{{"panes":{panes}}}}}' ;;
  "agent get") echo '{{"result":{{"agent":{{"agent_status":"{status}"}}}}}}' ;;
  "tab close") exit 0 ;;
esac""")

    def gh(self, prs):
        """prs：{編號: (state, head)}。"""
        cases = "".join(f'  {n}) echo \'{{"state":"{s}","headRefOid":"{h}"}}\' ;;\n' for n, (s, h) in prs.items())
        self.fake("gh", f'case "$3" in\n{cases}  *) exit 1 ;;\nesac')

    def herdr_log(self):
        p = pathlib.Path(self.tmp.name) / "herdr.log"
        return p.read_text() if p.exists() else ""

    def verdict(self, n, h, v="PASS", pane="wD:pR"):
        self.ctx.review_rec.write_text(f"{n} {h} {pane} {int(time.time()) - 60} pr/x\n")
        self.age(self.ctx.review_rec, 60)
        self.ctx.review_file(n).write_text(f"# review\n## Reply\n**Head：** {h}\n**Review：** {v}\n", encoding="utf-8")

    def test_verdict_idle_closes_and_starts_blocker_first(self):
        """判定成立＋閒置 → 記錄判定、關 tab、開下一張（擋出版先審，即使等得較短）；另啟動 PR 掃描 worker。"""
        self.verdict("4", H4)
        self.rows(("4", "pr/x", H4, 2000), ("5", "SA-1-swe-1", H1, 900), ("9", "pr/backport-unseal", H2, 60))
        self.gh({"5": ("OPEN", H1), "9": ("OPEN", H2)})
        self.assertEqual(N.run(self.ctx), "closed #4 STARTED #9 #5", "關 #4 後空位 3：依優先序開 #9、#5")
        self.assertIn("tab close t9", self.herdr_log())
        self.assertEqual(L.verdict_file(self.ctx, "4", H4).read_text().split(), ["PASS", H4])
        starts = [c[:6] for c in self.spawned if c[0] == "bash"]   # 末項為 --tok=<token>
        self.assertEqual(starts, [["bash", str(self.root / "scripts" / "review-start.sh"), "--reserved", "pr/backport-unseal", "9", H2],
                                  ["bash", str(self.root / "scripts" / "review-start.sh"), "--reserved", "SA-1-swe-1", "5", H1]])
        self.assertTrue(any("worker" in c for c in self.spawned), "關 tab 後啟動 PR 掃描 worker")
        log = self.ctx.log_file.read_text()
        self.assertIn("review PR #4 已判定 PASS（快速路徑", log)
        self.assertRegex(log, r"\[pump\] review PR #4 .*→ tab close")   # review_queue.LOG_RE 認得
        self.assertIn("backport 分支", log)
        self.assertTrue((self.ctx.pump_dir / f"review-try-9-{H2[:12]}").exists())

    def test_verdict_busy_waits_for_idle(self):
        """判定成立但分頁未閒置：該分頁占名額、不關；上限 1 時沒有空位 → WAIT-IDLE；寫入滿 grace 後關並開下一張。"""
        self.herdr(status="working")
        self.verdict("4", H4)
        self.rows(("5", "SA-1-swe-1", H1, 900))
        with mock.patch.dict(os.environ, {"REVIEW_CAP": "1"}):
            self.assertEqual(N.run(self.ctx), "WAIT-IDLE")
            self.assertNotIn("tab close", self.herdr_log())
            self.assertEqual(self.spawned, [])
            self.age(self.ctx.review_file("4"), 400)   # 判定寫入滿 REVIEW_CLOSE_GRACE（300）→ 不等閒置
            self.gh({"5": ("OPEN", H1)})
            self.assertEqual(N.run(self.ctx), "closed #4 STARTED #5")

    def test_no_verdict_running_cap_one(self):
        self.ctx.review_rec.write_text(f"4 {H4} wD:pR {int(time.time())} pr/x\n")
        self.rows(("5", "SA-1-swe-1", H1, 900))
        with mock.patch.dict(os.environ, {"REVIEW_CAP": "1"}):
            self.assertEqual(N.run(self.ctx), "RUNNING", "上限 1 已被審查中的分頁佔滿")
        self.assertEqual(self.spawned, [])

    def test_no_verdict_second_slot_opens(self):
        """上限 3：審查中的一個分頁不擋其他空位（多分頁）。"""
        self.ctx.review_rec.write_text(f"4 {H4} wD:pR {int(time.time())} pr/x\n")
        self.gh({"5": ("OPEN", H1)})
        self.rows(("5", "SA-1-swe-1", H1, 900))
        self.assertEqual(N.run(self.ctx), "STARTED #5")
        self.assertEqual(len(self.ctx.review_rec.read_text().splitlines()), 2, "原分頁紀錄保留，新增一筆")

    def test_cap_five_queue_opens_three(self):
        """佇列 5 張、上限 3（預設）→ 一次開 3 張，其餘等下一輪；每張各一個分頁紀錄（同 PR head 去重）。"""
        self.rows(("5", "pr/a", H1, 900), ("6", "pr/b", H2, 800), ("7", "pr/c", H3, 700), ("8", "pr/d", H4, 600), ("9", "pr/e", "e" * 40, 500))
        self.gh({str(n): ("OPEN", h) for n, h in (("5", H1), ("6", H2), ("7", H3), ("8", H4), ("9", "e" * 40))})
        self.assertEqual(N.run(self.ctx), "STARTED #5 #6 #7")
        self.assertEqual([c[4] for c in self.spawned if c[0] == "bash"], ["5", "6", "7"])
        self.assertEqual(len(self.ctx.review_rec.read_text().splitlines()), 3)
        self.assertEqual(N.run(self.ctx), "RUNNING", "滿了：再觸發不再開")
        self.assertEqual(len([c for c in self.spawned if c[0] == "bash"]), 3)

    def test_queue_zero_and_one(self):
        self.assertEqual(N.run(self.ctx), "EMPTY")
        self.rows(("5", "pr/a", H1, 900))
        self.gh({"5": ("OPEN", H1)})
        self.assertEqual(N.run(self.ctx), "STARTED #5")
        self.assertEqual(len([c for c in self.spawned if c[0] == "bash"]), 1)

    def test_verdict_for_other_head_not_closed(self):
        """判定須對應分頁紀錄的 head：Head 欄是舊 head → 判定不成立、不關 tab。"""
        self.verdict("4", H4)
        self.ctx.review_file("4").write_text(f"## Reply\n**Head：** {H3}\n**Review：** PASS\n", encoding="utf-8")
        self.assertEqual(N.run(self.ctx), "EMPTY")
        self.assertNotIn("tab close", self.herdr_log())

    def test_pane_gone_starts_next_skips_stale(self):
        """review tab 已不在 → 直接開下一張；結果檔過期（已關閉、head 已變）的跳過；600 秒內試過的跳過。"""
        self.ctx.review_rec.write_text(f"4 {H4} wD:pGONE {int(time.time()) - 900} pr/x\n")
        self.rows(("5", "pr/a", H1, 900), ("6", "pr/b", H2, 800), ("7", "pr/c", H3, 700), ("8", "pr/d", H4, 600))
        (self.ctx.pump_dir / f"review-try-7-{H3[:12]}").touch()
        self.gh({"5": ("CLOSED", H1), "6": ("OPEN", H3), "8": ("OPEN", H4)})
        self.assertEqual(N.run(self.ctx), "STARTED #8")
        self.assertEqual([c[4] for c in self.spawned if c[0] == "bash"], ["8"])

    def test_empty_and_batch(self):
        self.assertEqual(N.run(self.ctx), "EMPTY")
        self.rows(("5", "pr/a", H1, 900))
        (self.ctx.pump_dir / "prstate-20261223-0100").write_text(f"PR WAIT #3 u {H3}\n")
        (self.ctx.handoff / "BATCH-20261223-0100-platform.md").write_text("x\n")
        self.assertEqual(N.run(self.ctx), "BATCH", "批次 PR 等 review → 批次優先，交推進器")
        self.assertEqual(self.spawned, [])

    def test_two_runs_do_not_burn_next_review_try(self):
        """上限 1：首次開 #5（預留紀錄）後再觸發 → RUNNING，不耗掉下一張的 review-try（PR #657 review）；預留逾時（STARTING_MAX）後才開下一張。"""
        self.ctx.review_rec.write_text(f"4 {H4} wD:pGONE {int(time.time()) - 900} pr/x\n")
        self.rows(("5", "pr/a", H1, 900), ("6", "pr/b", H2, 800))
        self.gh({"5": ("OPEN", H1), "6": ("OPEN", H2)})
        with mock.patch.dict(os.environ, {"REVIEW_CAP": "1"}):
            self.assertEqual(N.run(self.ctx), "STARTED #5")
            self.assertEqual(N.run(self.ctx), "RUNNING")
            self.assertFalse((self.ctx.pump_dir / f"review-try-6-{H2[:12]}").exists())
            self.assertEqual([c[4] for c in self.spawned if c[0] == "bash"], ["5"])
            self.ctx.review_rec.write_text(f"5 {H1} - {int(time.time()) - S.STARTING_MAX - 10} pr/a\n")   # 預留逾時 → 視為失效
            self.assertEqual(N.run(self.ctx), "STARTED #6")

    def test_state_unreadable_fail_closed(self):
        """.review-started 格式不符 → 不開新分頁（fail closed）。"""
        self.ctx.review_rec.write_text("garbage line\n")
        self.rows(("5", "pr/a", H1, 900))
        self.gh({"5": ("OPEN", H1)})
        self.assertEqual(N.run(self.ctx), "RUNNING")
        self.assertEqual(self.spawned, [])

    def test_herdr_unknown_fail_closed(self):
        """herdr 查不到分頁列表 → 不開新分頁（視為全部占用）。"""
        self.herdr(panes="null")
        self.rows(("5", "pr/a", H1, 900))
        self.gh({"5": ("OPEN", H1)})
        self.assertEqual(N.run(self.ctx), "RUNNING")
        self.assertEqual(self.spawned, [])

    def test_lock_held_fail_closed(self):
        """.review-started.lock 被佔住 → 取不到鎖 → 不開（fail closed），不耗 review-try。"""
        import fcntl
        self.rows(("5", "pr/a", H1, 900))
        self.gh({"5": ("OPEN", H1)})
        with open(self.ctx.coord / ".review-started.lock", "w") as f:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
            with mock.patch.object(S, "LOCK_WAIT", 0.2):
                self.assertEqual(N.run(self.ctx), "RUNNING")
        self.assertEqual(self.spawned, [])
        self.assertFalse((self.ctx.pump_dir / f"review-try-5-{H1[:12]}").exists())
        self.assertEqual(N.run(self.ctx), "STARTED #5")

    def test_lock_busy(self):
        import fcntl
        with open(self.ctx.pump_dir / "review-next.lock", "w") as f:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.assertEqual(N.run(self.ctx), "BUSY")


if __name__ == "__main__":
    unittest.main()
