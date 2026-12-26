"""scripts/py/work_audit.py 的 unittest（工作歸屬稽核：各類型的未結／STALE／ORPHAN／已結、角色對照與 reference/roles.md 交叉比對、推進器動作與升級）。
gh、herdr 一律用假的（暫存目錄的 PATH 前置假指令）；不連網、不送 herdr 訊息。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
REPO = SCRIPTS.parent
sys.path.append(str(SCRIPTS / "py"))
import work_audit as W  # noqa: E402

GENV = {"GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_NOSYSTEM": "1", "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
        "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid"}
RESIDENT = {"1": "wD:p12", "lead": "wD:pT", "pm": "wD:pW", "sa": "wD:p18", "platform": "wD:pZ", "triage": "wD:pF8", "architect": "wD:p3BK"}
BACKLOG_HEAD = "# Backlog\n\n| ID | Source | Item | Status | Priority | Work Stream | Notes |\n|----|----|----|----|----|----|----|\n"
FAKE_HERDR = """#!/bin/sh
case "$1 $2" in
  "tab list") cat "$FAKE_TABS" ;;
  "pane list") cat "$FAKE_PANES" ;;
  *) echo "herdr $*" >> "$FAKE_LOG"; exit 1 ;;
esac
"""
FAKE_GH = """#!/bin/sh
echo "gh $*" >> "$FAKE_LOG"
case "$1 $2" in
  "pr list") [ -n "$FAKE_GH_PRS_FAIL" ] && exit 1; cat "$FAKE_GH_PRS" ;;
  "api user") [ -n "$FAKE_GH_LOGIN_FAIL" ] && exit 1; echo "${FAKE_GH_LOGIN:-me}" ;;
  *) exit 1 ;;
esac
"""


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.root = t / "repo"
        self.h = self.root / "handoff"
        self.bin = t / "bin"
        self.pump = self.root / "docs" / "coordination" / ".pump"
        for d in (self.h, self.bin, self.pump, self.root / "oh-my-moda" / "crates", self.root / "oh-my-moda" / "docs" / "requirements"):
            d.mkdir(parents=True, exist_ok=True)
        for n, s in (("herdr", FAKE_HERDR), ("gh", FAKE_GH)):
            (self.bin / n).write_text(s)
            (self.bin / n).chmod(0o755)
        self.now = int(time.time())
        self.log = t / "fake.log"
        self.files = {"tabs": t / "tabs.json", "panes": t / "panes.json", "prs": t / "prs.json"}
        self.set_tabs(RESIDENT)
        self.set_prs([])
        self.backlog([])
        (self.root / "oh-my-moda" / "crates" / "a.rs").write_text("fn a() {}\n")
        self.git("init", "-q", "-b", "main")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "init")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a):
        return subprocess.run(["git", "-C", str(self.root), *a], env={**os.environ, **GENV}, capture_output=True, text=True, check=True).stdout

    def env(self, **kw):
        return {"PATH": f"{self.bin}:/usr/bin:/bin", "HOME": self.tmp.name, "FAKE_TABS": str(self.files["tabs"]),
                "FAKE_PANES": str(self.files["panes"]), "FAKE_GH_PRS": str(self.files["prs"]), "FAKE_LOG": str(self.log),
                "WORKAUDIT_NOW": str(self.now), **GENV, **kw}

    def set_tabs(self, tabs):
        """tabs：label → pane（None＝tab 在但沒有 pane 資訊）。"""
        self.files["tabs"].write_text(json.dumps({"result": {"tabs": [{"tab_id": f"t{i}", "label": k} for i, k in enumerate(tabs)]}}))
        self.files["panes"].write_text(json.dumps({"result": {"panes": [{"pane_id": p, "tab_id": f"t{i}"} for i, (k, p) in enumerate(tabs.items()) if p]}}))

    def set_prs(self, prs):
        self.files["prs"].write_text(json.dumps(prs))

    def backlog(self, rows):
        body = "".join(f"| {i} | sa | item {i} | {st} | High | lead | n |\n" for i, st in rows)
        (self.root / "oh-my-moda" / "docs" / "requirements" / "backlog.md").write_text(BACKLOG_HEAD + body)

    def ticket(self, name, body="", age_min=10, reply=None):
        p = self.h / name
        txt = f"# {name}\n\n**From：** coordinator　**To：** x\n\n{body}\n"
        if reply is not None:
            txt += f"\n## Reply\n{reply}\n"
        p.write_text(txt)
        self.age(p, age_min)
        return p

    def age(self, p, age_min):
        t = self.now - age_min * 60
        os.utime(p, (t, t))

    def run_wa(self, cmd="report", **kw):
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "work_audit.py"), "--root", str(self.root), cmd],
                           capture_output=True, text=True, env=self.env(**kw), timeout=60)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r.stdout

    def rows(self, out=None):
        out = self.run_wa() if out is None else out
        return [ln.split("\t") for ln in out.splitlines() if not ln.startswith(("#", "WORKAUDIT"))]

    def status(self, id_, out=None):
        """id 的 (狀態, 類型, 負責)；沒有列出 → None。"""
        for r in self.rows(out):
            if len(r) >= 4 and r[2] == id_:
                return r[0], r[1], r[3]
            if len(r) >= 3 and r[0] == "EXPIRED" and r[2] == id_:
                return "EXPIRED", r[1], ""
        return None

    def age_branch_tip(self, b, age_min):
        t = self.now - age_min * 60
        self.git("checkout", "-q", b)
        env = {**os.environ, **GENV, "GIT_COMMITTER_DATE": f"@{t} +0000", "GIT_AUTHOR_DATE": f"@{t} +0000"}
        subprocess.run(["git", "-C", str(self.root), "commit", "-q", "--allow-empty", "-m", "old"], env=env, check=True)
        self.git("checkout", "-q", "main")

    def branch(self, name, merged=False):
        self.git("checkout", "-q", "-b", name)
        if not merged:
            (self.root / "oh-my-moda" / "crates" / f"{name}.rs").write_text("fn b() {}\n")
            self.git("add", f"oh-my-moda/crates/{name}.rs")
            self.git("commit", "-q", "-m", f"{name} work")
        self.git("checkout", "-q", "main")


class Handoff(Base):
    def test_open_stale_closed(self):
        self.ticket("A-lead.md", age_min=10)
        self.ticket("B-lead.md", age_min=90)
        self.ticket("C-lead.md", age_min=90, reply="**Done：** 已處理")
        self.ticket("D-lead.md", age_min=90, reply=f"已派 {self.h}/D-swe-1.md")
        self.ticket("E-lead.md", age_min=90, reply="**決策：** 先做 X，之後再派工")   # 只有決策、沒有派出 → 仍未結（PR-PER-TASK 情境）
        self.ticket("F-lead.md", age_min=90, reply=f"見 {self.h}/F-lead.md")           # 只引用自己 → 不算派出
        out = self.run_wa()
        self.assertEqual(self.status("A-lead", out), ("OK", "handoff", "lead"))
        self.assertEqual(self.status("B-lead", out), ("STALE", "handoff", "lead"))
        self.assertIsNone(self.status("C-lead", out))
        self.assertIsNone(self.status("D-lead", out))
        self.assertEqual(self.status("E-lead", out)[0], "STALE")
        self.assertEqual(self.status("F-lead", out)[0], "STALE")

    def test_round_limit_close_in_tail_section(self):
        """輪數上限單：pr_lib.round_limit 把「## 退回第 N 次」段追加在 ## Reply 之後，lead 在檔尾寫的結案要認（2026-12-18 SA-096）。"""
        sec = lambda n, h: f"## 退回第 {n} 次（head {h * 40}）\n**來源：** 推進器：分支 `X-swe-1` 的 PR #9 第 {n} 次退回：x\n**已達輪數上限 6：** y\n"
        self.ticket("R1-round-limit-lead.md", body="x\n\n## Reply\n" + sec(7, "a") + "**Done：** PR #9 已合併", age_min=90)
        self.ticket("R2-round-limit-lead.md", body="x\n\n## Reply\n" + sec(7, "a") + "**Done：** 舊段\n" + sec(8, "b"), age_min=90)
        self.ticket("R3-lead.md", body="x\n\n## Reply\n\n## 其他\n**Done：** 非退回段不算", age_min=90)
        self.ticket("R4-round-limit-lead.md", body="x\n\n## Reply\n" + sec(7, "a") + f"已派 {self.h}/R4-swe-2.md", age_min=90)
        out = self.run_wa()
        self.assertIsNone(self.status("R1-round-limit-lead", out), "檔尾退回段後的 Done → 已結")
        self.assertEqual(self.status("R2-round-limit-lead", out)[0], "STALE", "Done 在舊段、之後又追加新退回段 → 未結")
        self.assertEqual(self.status("R3-lead", out)[0], "STALE", "最後一段不是退回段 → 照舊只看 Reply 區")
        self.assertIsNone(self.status("R4-round-limit-lead", out), "檔尾退回段後引用派出單 → 已結")

    def test_round_limit_closed_when_task_landed(self):
        """輪數上限單不在等 lead（自動續做／已裁決）且 main 有該 Task ID 的程式碼 commit → 已結；仍在等 lead 裁決 → 不算。"""
        auto = "## 退回第 4 次（head " + "a" * 40 + "）\n**來源：** 推進器：分支 `S1-swe-1` 的 PR #9 第 4 次退回：x\n**自動續做：** y\n"
        stop = "## 退回第 7 次（head " + "b" * 40 + "）\n**來源：** 推進器：分支 `S2-swe-1` 的 PR #8 第 7 次退回：x\n**已達輪數上限 6：** y\n"
        self.ticket("S1-round-limit-lead.md", body="x\n\n## Reply\n" + auto, age_min=90)
        self.ticket("S2-round-limit-lead.md", body="x\n\n## Reply\n" + stop, age_min=90)
        self.ticket("S3-round-limit-lead.md", body="x\n\n## Reply\n" + auto.replace("S1", "S3"), age_min=90)
        for tid in ("S1", "S2"):
            (self.root / "oh-my-moda" / "crates" / f"{tid}.rs").write_text("fn s() {}\n")
            self.git("add", f"oh-my-moda/crates/{tid}.rs")
            self.git("commit", "-q", "-m", f"[{tid}] {tid}: 實作 (#9)")
        out = self.run_wa()
        self.assertIsNone(self.status("S1-round-limit-lead", out), "自動續做中＋已合入 → 已結")
        self.assertIsNotNone(self.status("S2-round-limit-lead", out), "停下等 lead 裁決 → 仍列")
        self.assertEqual(self.status("S3-round-limit-lead", out)[0], "STALE", "沒有合入 → 未結")

    def test_orphan_when_role_pane_missing(self):
        self.ticket("A-pm.md", age_min=5)
        self.set_tabs({k: v for k, v in RESIDENT.items() if k != "pm"})
        self.assertEqual(self.status("A-pm"), ("ORPHAN", "handoff", "pm"))

    def test_herdr_failure_is_not_orphan(self):
        self.ticket("A-pm.md", age_min=5)
        self.files["tabs"].write_text("not json")
        out = self.run_wa()
        self.assertEqual(self.status("A-pm", out)[0], "OK")
        self.assertIn("herdr tab／pane list 失敗", out)

    def test_progress_evidence_derived_swe_ticket(self):
        self.ticket("X-PLAN-lead.md", age_min=120)
        self.ticket("SA-9-swe-3.md", body=f"**Task ID:** SA-9\n來源：{self.h}/X-PLAN-lead.md", age_min=5)
        out = self.run_wa()
        st = self.status("X-PLAN-lead", out)
        self.assertEqual(st[0], "OK", out)
        self.assertIn("衍生 swe 單 SA-9-swe-3.md", out)

    def test_progress_evidence_commit(self):
        self.ticket("Y-FIX-lead.md", age_min=120)
        (self.root / "x.txt").write_text("x")
        self.git("add", "x.txt")
        self.git("commit", "-q", "-m", "Y-FIX 實作")
        self.assertEqual(self.status("Y-FIX-lead")[0], "OK")

    def test_nofix_re_same_as_pump_awk(self):
        """NOFIX_RE 與 pump.sh is_reply_done 的 awk、rel_start.py 的 NOFIX_RE 判定一致（2026-12-19：**不需修：理由** 沒被認，單一直 STALE）。"""
        import rel_start as R
        line = next(x for x in (SCRIPTS / "pump.sh").read_text(encoding="utf-8").splitlines() if x.startswith("is_reply_done()"))
        prog = re.search(r"awk -v h=\"\$HANDOFF_DIR/\" '([^']+)'", line).group(1)
        for t in ("**不需修：** 誤報", "**不需修:** x", "**不需修：**", "**裁決：** **不需修：windows-build 不擋，CI PASS**",
                  "**不需修：只開粗體", "不需修：沒有粗體", "**Done：** 完成", "**不需修**：冒號在粗體外"):
            want = bool(W.NOFIX_RE.search(t))
            self.assertEqual(bool(R.NOFIX_RE.search(t)), want, t)
            with tempfile.NamedTemporaryFile("w", suffix=".md", encoding="utf-8") as f:
                f.write(f"## Reply\n{t}\n")
                f.flush()
                rc = subprocess.run(["awk", "-v", "h=/nonexistent-handoff/", prog, f.name]).returncode
            self.assertEqual(rc == 0, want, t)
        self.assertTrue(W.NOFIX_RE.search("**裁決：** **不需修：windows-build 不擋，CI PASS**"))
        self.assertFalse(W.NOFIX_RE.search("**不需修：只開粗體"))

    def test_triage_uses_is_reply_done(self):
        self.ticket("T1-triage.md", age_min=90, reply="**Done：** 只寫 Done 不算（規則 3c 要絕對路徑或不需修）")
        self.ticket("T2-triage.md", age_min=90, reply="**不需修：** 誤報")
        self.ticket("T3-triage.md", age_min=90, reply=f"派 {self.h}/T3-fix-swe-2.md")
        self.ticket("T4-triage.md", age_min=90, reply="處理中\n## 補充\n**不需修：** 寫在 Reply 之後的段落不算")
        self.ticket("T5-triage.md", age_min=90, reply="**不需修:** 半形冒號也算")
        self.ticket("T6-triage.md", age_min=90, reply="**裁決：** **不需修：windows-build 不擋，CI PASS**")   # 2026-12-19：粗體包整句
        self.ticket("T7-triage.md", age_min=90, reply="**不需修：只開粗體沒有收尾")
        out = self.run_wa()
        self.assertIsNone(self.status("T5-triage", out))
        self.assertIsNone(self.status("T6-triage", out), out)
        self.assertEqual(self.status("T7-triage", out)[0], "STALE")
        self.assertIn("**不需修：**", W.NEXT["handoff-triage"])   # triage 單的提示不得叫人寫 Done（2026-12-10 無限升級）
        self.assertNotIn("**Done：**", W.NEXT["handoff-triage"])
        self.assertEqual(self.status("T1-triage", out)[0], "STALE")
        self.assertIsNone(self.status("T2-triage", out))
        self.assertIsNone(self.status("T3-triage", out))
        self.assertEqual(self.status("T4-triage", out)[0], "STALE")

    def test_window_and_skipped_names(self):
        self.ticket("OLD-lead.md", age_min=73 * 60)
        self.ticket("ACCEPT-procedure-pm.md", age_min=90)
        self.ticket("X-update.md", age_min=90)
        self.ticket("SA-1-swe-ommd.md", age_min=90)
        out = self.run_wa()
        for i in ("OLD-lead", "ACCEPT-procedure-pm", "X-update", "SA-1-swe-ommd"):
            self.assertIsNone(self.status(i, out), i)

    def test_batch_ticket(self):
        self.ticket("BATCH-20261209-1000-platform.md", age_min=90)
        self.ticket("BATCH-20261209-1100-platform.md", age_min=90)
        self.branch("batch-20261209-1000")
        self.age_branch_tip("batch-20261209-1000", 90)
        out = self.run_wa()
        self.assertEqual(self.status("BATCH-20261209-1000-platform", out), ("STALE", "batch", "platform"))
        self.assertEqual(self.status("BATCH-20261209-1100-platform.md", out)[0], "EXPIRED")


class Swe(Base):
    def test_four_states(self):
        self.set_tabs({**RESIDENT, "swe-1": "wD:pS1", "swe-2": "wD:pS2"})
        self.ticket("SA-1-swe-1.md", body="**Task ID:** SA-1", age_min=10)
        self.ticket("SA-2-swe-2.md", body="**Task ID:** SA-2", age_min=90)
        self.ticket("SA-3-swe-3.md", body="**Task ID:** SA-3", age_min=10)
        self.ticket("SA-4-swe-4.md", body="**Task ID:** SA-4", age_min=10)
        self.ticket("SA-4-merge-platform.md", body="**Branch:** SA-4-swe-4", age_min=5)
        out = self.run_wa()
        self.assertEqual(self.status("SA-1-swe-1", out), ("OK", "swe", "swe-1（lead 督導）"))
        self.assertEqual(self.status("SA-2-swe-2", out), ("STALE", "swe", "swe-2（lead 督導）"))
        self.assertEqual(self.status("SA-3-swe-3", out)[0], "ORPHAN")
        self.assertIsNone(self.status("SA-4-swe-4", out))
        (self.h / "archive").mkdir(exist_ok=True)   # 2026-12-17：PR 紀錄已歸檔（含 -pr<n> 尾碼）＝已結案／作廢，不判 ORPHAN
        (self.h / "archive" / "SA-3-merge-platform-pr9.md").write_text("**Branch:** SA-3-swe-3\n")
        self.assertIsNone(self.status("SA-3-swe-3", self.run_wa()))

    def test_parked_waiting_prereq_pr(self):
        """PROC-park-waiting-swe（2026-12-24 D-194 等 #736）：tab 已關的 swe 派工單有 **等前置 PR：** #N →
        前置 PR 仍 OPEN 判 QUEUED；已不是 OPEN 歸 lead（推進器 2b 已通知）；標記在 ``` 區塊內不算 → 仍 ORPHAN。"""
        self.set_prs([{"number": 736, "title": "D-225", "headRefName": "D-225-swe-1", "headRefOid": "a" * 40, "author": {"login": "me"},
                       "isCrossRepository": False, "baseRefName": "main", "updatedAt": "2026-12-24T00:00:00Z", "statusCheckRollup": []}])
        self.ticket("SA-7-swe-3.md", body="**Task ID:** SA-7\n**等前置 PR：** #736", age_min=90)
        self.ticket("SA-8-swe-4.md", body="**Task ID:** SA-8\n**等前置 PR：** #735", age_min=90)
        self.ticket("SA-9-swe-5.md", body="**Task ID:** SA-9\n```\n**等前置 PR：** #736\n```", age_min=90)
        out = self.run_wa()
        self.assertEqual(self.status("SA-7-swe-3", out)[0], "QUEUED")
        self.assertIn("等前置 PR #736", out)
        st = self.status("SA-8-swe-4", out)
        self.assertNotEqual(st[0], "ORPHAN")
        self.assertIn("lead", st[2])
        self.assertEqual(self.status("SA-9-swe-5", out)[0], "ORPHAN")

    def test_ruled_queued_not_orphan(self):
        """2026-12-26 REGRESS-e2786c91f-rel-swe-20262455：tab 已關、結案段裁決行排隊 → QUEUED。
        標題不含關鍵字（實例格式）；區塊內、否定句、無「裁決」行、超過 RULED_MAX_MIN 未更新 → 仍 ORPHAN（PR #847 review）。"""
        real = ("### 結案：根因未定，需第 2 輪定位（lead）\n"
                "- **裁決：不結案為「已修」。** 重派第 2 輪，由 lead 排入 REL 佇列。\n\n"
                "### 稽核回覆（lead）\n- 無新進展。\n")
        self.ticket("SA-10-swe-1.md", body="**Task ID:** SA-10\n" + real, age_min=90)
        self.ticket("SA-11-swe-2.md", body="**Task ID:** SA-11\n```\n### 結案：排隊\n- **裁決：排入**\n```", age_min=90)
        self.ticket("SA-12-swe-3.md", body="**Task ID:** SA-12\n### 結案：不排隊\n- **裁決：不排入 REL 佇列**", age_min=90)
        self.ticket("SA-13-swe-4.md", body="**Task ID:** SA-13\n### 結案：x\n- 目前 cargo 名額排隊中", age_min=90)
        self.ticket("SA-14-swe-5.md", body="**Task ID:** SA-14\n" + real, age_min=2000)
        out = self.run_wa()
        self.assertEqual(self.status("SA-10-swe-1", out)[0], "QUEUED")
        self.assertIn("已結案並裁決排隊", out)
        self.assertEqual(self.status("SA-11-swe-2", out)[0], "ORPHAN")
        self.assertEqual(self.status("SA-12-swe-3", out)[0], "ORPHAN")
        self.assertEqual(self.status("SA-13-swe-4", out)[0], "ORPHAN")
        self.assertEqual(self.status("SA-14-swe-5", out)[0], "ORPHAN", "超過 RULED_MAX_MIN 未更新 → 不再排隊")

    def test_superseded_and_backlog_closed(self):
        self.backlog([("SA-5", "Pending"), ("SA-6", "In Progress")])
        self.ticket("SA-5-swe-1.md", body="**Task ID:** SA-5", age_min=90)
        self.ticket("SA-6-swe-1.md", body="**Task ID:** SA-6", age_min=90)
        self.ticket("SA-6-swe-2.md", body="**Task ID:** SA-6", age_min=80)
        out = self.run_wa()
        self.assertIsNone(self.status("SA-5-swe-1", out), "backlog 退回 Pending：由 backlog 項負責")
        self.assertIsNone(self.status("SA-6-swe-1", out), "同一 Task ID 有較新的派工單")
        self.assertEqual(self.status("SA-6-swe-2", out)[0], "ORPHAN")

    def test_non_backlog_task_id(self):
        # 派工單 Task ID 不是 backlog 格式（同 blk_tid）：同 ID 的較新派工單取代舊單；沒有 Task ID 欄時以檔名去掉 -swe-<n> 為 ID
        # 檔名主幹與 Task ID 不同（重派時另名）：只能靠 Task ID 欄認出同一任務
        self.ticket("DEV-REGRESS-abc1234-swe-7.md", body="**Task ID:** DEV-REGRESS-abc1234-fix（修正）", age_min=90)
        self.ticket("DEV-REGRESS-abc1234-retry-swe-8.md", body="**Task ID:** DEV-REGRESS-abc1234-fix（修正）", age_min=80)
        self.ticket("NOID-swe-9.md", body="無 Task ID 欄", age_min=90)
        self.ticket("NOID-merge-platform.md", body="**Branch:** NOID-swe-9", age_min=5)
        out = self.run_wa()
        self.assertIsNone(self.status("DEV-REGRESS-abc1234-swe-7", out), "同一（非 backlog）Task ID 有較新的派工單")
        self.assertEqual(self.status("DEV-REGRESS-abc1234-retry-swe-8", out)[0], "ORPHAN")
        self.assertIsNone(self.status("NOID-swe-9", out), "檔名推得 Task ID NOID，已交合併單")

    def test_backport_ticket_sealed_or_superseded(self):
        # 2026-12-18 SA-070：backport 分支已 --seal（head＝tip）或同分支有較新派工單 → 已結（同 pump 規則 3e，scripts/py/blocker_backport.py）
        br = "SA-70-backport-v0.7.0"
        self.ticket(f"{br}-swe-5.md", body=f"**Task ID:** {br}-swe-5\n**Worktree:** /x/{br}", age_min=90)
        self.assertEqual(self.status(f"{br}-swe-5")[0], "ORPHAN", "未登記：仍列入")
        self.branch(br)
        head = self.git("rev-parse", br).strip()
        reg = pathlib.Path(self.tmp.name) / ".local/state/oh-my-moda/release/backports"
        reg.parent.mkdir(parents=True)
        reg.write_text(f"{br} SA-70 0.7.0 - x -\n")
        self.assertEqual(self.status(f"{br}-swe-5")[0], "ORPHAN", "已登記未封存：仍列入")
        reg.write_text(reg.read_text() + f"{br} SA-70 0.7.0 {head} x -\n")
        self.assertIsNone(self.status(f"{br}-swe-5"), "已封存且 head＝tip")
        reg.write_text(reg.read_text() + f"{br} SA-70 0.7.0 - x -\n")   # 重新登記（未封存）
        self.assertEqual(self.status(f"{br}-swe-5")[0], "ORPHAN")
        self.ticket(f"{br}-swe-6.md", body=f"**Task ID:** {br}-swe-6\n**Worktree:** /x/{br}", age_min=80)
        out = self.run_wa()
        self.assertIsNone(self.status(f"{br}-swe-5", out), "同分支有較新的派工單")
        self.assertEqual(self.status(f"{br}-swe-6", out)[0], "ORPHAN")

    def test_merge_ticket_named_differently(self):
        # 合併單檔名與 Task ID 不同（SA-205-merge-platform.md 交 SA-205-x-defect）：以合併單的 Task ID 欄認定已交
        self.ticket("SA-9-x-defect-swe-5.md", body="**Task ID:** SA-9-x-defect", age_min=90)
        self.ticket("SA-9-merge-platform.md", body="**Task ID:** SA-9-x-defect\n**Branch:** SA-9-swe-5", age_min=5)
        self.ticket("SA-8-y-defect-swe-6.md", body="**Task ID:** SA-8-y-defect", age_min=90)
        self.ticket("SA-8-merge-platform.md", body="**Task ID:** SA-8\n**Branch:** SA-8-swe-6", age_min=5)
        out = self.run_wa()
        self.assertIsNone(self.status("SA-9-x-defect-swe-5", out))
        self.assertEqual(self.status("SA-8-y-defect-swe-6", out)[0], "ORPHAN", "合併單 Task ID 不同 → 未交")


class Blocker(Base):
    def test_four_states_and_30_min_threshold(self):
        self.ticket("RELEASE-fail-v0.1.0-rc.1-triage.md", age_min=20)
        self.ticket("INTEGRATE-fail-aaaaaaa.md", age_min=20)
        out = self.run_wa()
        self.assertEqual(self.status("RELEASE-fail-v0.1.0-rc.1-triage", out), ("OK", "blocker", "rel-triage"), "出版線阻斷單 → rel-triage（2026-12-10）")
        self.assertEqual(self.status("INTEGRATE-fail-aaaaaaa", out), ("OK", "blocker", "triage"))
        self.age(self.h / "RELEASE-fail-v0.1.0-rc.1-triage.md", 45)   # 一般單 60 分才逾時；出版阻斷 30 分
        self.age(self.h / "INTEGRATE-fail-aaaaaaa.md", 45)
        out = self.run_wa()
        self.assertEqual(self.status("RELEASE-fail-v0.1.0-rc.1-triage", out)[0], "STALE")
        self.assertEqual(self.status("INTEGRATE-fail-aaaaaaa", out)[0], "STALE")
        self.set_tabs({k: v for k, v in RESIDENT.items() if k != "triage"})
        out = self.run_wa()
        self.assertEqual(self.status("INTEGRATE-fail-aaaaaaa", out)[0], "ORPHAN")
        self.assertEqual(self.status("RELEASE-fail-v0.1.0-rc.1-triage", out)[0], "STALE", "rel-triage 用完即關：tab 不在不算 ORPHAN（推送時開）")
        self.set_tabs(RESIDENT)
        self.ticket("RELEASE-fail-v0.1.0-rc.1-triage.md", age_min=45, reply="**不需修：** flaky")
        self.assertIsNone(self.status("RELEASE-fail-v0.1.0-rc.1-triage"))

    def test_rel_roles_ephemeral(self):
        """出版專用臨時角色（2026-12-10）：rel-pm／rel-triage 單推 label、tab 不在不算 ORPHAN；規劃單 RELEASE-PLAN-v*-pm 歸 rel-pm；rel-swe 單逾時交 rel-triage 督導。"""
        self.ticket("RELEASE-PLAN-v0.3.0-pm.md", age_min=90)
        self.ticket("X-rel-pm.md", age_min=90)
        self.ticket("Y-rel-triage.md", age_min=90)
        self.ticket("RELEASE-v0.2.0-fix-rel-swe-7.md", body="**Task ID:** RELEASE-v0.2.0-fix", age_min=90)
        self.ticket("Z-pm.md", age_min=90)
        out = self.run_wa()
        self.assertEqual(self.status("RELEASE-PLAN-v0.3.0-pm", out), ("STALE", "handoff", "rel-pm"))
        self.assertEqual(self.status("X-rel-pm", out), ("STALE", "handoff", "rel-pm"), "-rel-pm.md 不可比成 -pm.md")
        self.assertEqual(self.status("Y-rel-triage", out), ("STALE", "handoff", "rel-triage"))
        self.assertEqual(self.status("Z-pm", out), ("STALE", "handoff", "pm"))
        st = self.status("RELEASE-v0.2.0-fix-rel-swe-7", out)
        self.assertEqual(st[0], "ORPHAN", "rel-swe-7 tab 不存在")
        self.assertIn("rel-swe-7", st[2])
        self.set_tabs({**RESIDENT, "rel-swe-7": "wD:pX7"})
        st = self.status("RELEASE-v0.2.0-fix-rel-swe-7")
        self.assertEqual((st[0], st[2]), ("STALE", "rel-swe-7（rel-triage 督導）"))
        acts = {a[0]: a[:3] for a in (ln.split("\t") for ln in self.run_wa("pump").splitlines())}
        self.assertEqual(acts.get("workaudit-rel-pm"), ["workaudit-rel-pm", "3600", "rel-pm"])
        self.assertEqual(acts.get("workaudit-rel-triage"), ["workaudit-rel-triage", "3600", "rel-triage"])

    def test_rel_swe_queued_when_full(self):
        """2026-12-21 SA-111-backport-v0.8.0-rel-swe-20262150：rel-swe 名額已滿（REL_CAP）時 rel-triage 依設計排隊 → QUEUED；有空位 → ORPHAN。"""
        self.ticket("R-9-backport-v0.8.0-rel-swe-30.md", body="**Task ID:** R-9-backport-v0.8.0", age_min=90)
        self.set_tabs({**RESIDENT, "rel-swe-10": "wD:pR10", "rel-swe-11": "wD:pR11"})
        out = self.run_wa()
        row = next(r for r in self.rows(out) if len(r) > 2 and r[2] == "R-9-backport-v0.8.0-rel-swe-30")
        self.assertEqual(row[0], "QUEUED", out)
        self.assertIn(f"排隊：rel-swe 名額已滿（2/{W.REL_CAP}）", row[-1])
        self.assertNotIn("workaudit-coordinator", self.run_wa("pump"), "QUEUED 不交 coordinator")
        self.set_tabs({**RESIDENT, "rel-swe-10": "wD:pR10", "swe-12": "wD:pS12"})
        st = self.status("R-9-backport-v0.8.0-rel-swe-30")
        self.assertEqual(st[0], "ORPHAN", "rel-swe 1/2 有空位：仍 ORPHAN（一般 swe 不計入 rel-swe 名額）")

    def test_rule3d_set(self):
        self.ticket("DEVELOP-TEST-fail-aaaaaaa-triage.md", age_min=200)
        self.ticket("DEVELOP-TEST-fail-bbbbbbb-triage.md", age_min=100)
        self.ticket("REGRESS-1234567-triage.md", age_min=100)
        out = self.run_wa()
        self.assertEqual(self.status("DEVELOP-TEST-fail-bbbbbbb-triage", out)[1], "blocker")
        self.assertEqual(self.status("DEVELOP-TEST-fail-aaaaaaa-triage", out)[1], "handoff", "非最新一張不算出版阻斷（規則 3d）")
        self.assertEqual(self.status("REGRESS-1234567-triage", out)[1], "blocker", "release-status.sh 列出的")


class Merge(Base):
    def test_states_without_hold(self):
        self.branch("SA-1-swe-1")
        self.branch("SA-2-swe-2")
        self.branch("SA-3-swe-3", merged=True)
        self.ticket("SA-1-merge-platform.md", body="**Branch:** SA-1-swe-1", age_min=10)
        self.ticket("SA-2-merge-platform.md", body="- **分支**：`SA-2-swe-2`", age_min=90)
        self.age_branch_tip("SA-2-swe-2", 90)
        self.ticket("SA-3-merge-platform.md", body="**Branch:** SA-3-swe-3", age_min=90)
        self.ticket("SA-4-merge-platform.md", body="**Branch:** SA-4-swe-4", age_min=90)
        out = self.run_wa()
        self.assertEqual(self.status("SA-1", out), ("OK", "merge", "platform"))
        self.assertEqual(self.status("SA-2", out), ("STALE", "merge", "platform"))
        self.assertEqual(self.status("SA-3-merge-platform.md", out)[0], "EXPIRED")
        self.assertEqual(self.status("SA-4-merge-platform.md", out)[0], "EXPIRED")
        self.assertIn("EXPIRED 2", out.splitlines()[-1])

    def test_hold_batch_is_orphan_unless_pr(self):
        self.branch("SA-1-swe-1")
        self.branch("SA-2-swe-2")
        self.ticket("SA-1-merge-platform.md", body="**Branch:** SA-1-swe-1", age_min=5)
        self.ticket("SA-2-merge-platform.md", body="**Branch:** SA-2-swe-2", age_min=5)
        (self.pump / "hold-batch").write_text("")
        self.set_prs([{"number": 9, "title": "SA-2", "headRefName": "SA-2-swe-2", "headRefOid": "a" * 40, "author": {"login": "me"},
                       "isCrossRepository": False, "baseRefName": "main", "updatedAt": "2026-12-09T00:00:00Z"}])
        out = self.run_wa()
        self.assertEqual(self.status("SA-1", out), ("ORPHAN", "merge", "新流程（PR-PER-TASK）"))
        self.assertEqual(self.status("SA-2", out), ("QUEUED", "merge", "推進器（開 review tab）（task PR #9）"))
        self.assertIn("migrate_merge_tickets.py", out)

    def test_task_pr_record_goes_to_pr_owner(self):
        """PR-PER-TASK：有對應 task PR 的紀錄歸 PR 的負責方（不分 hold-batch），分支已不在本機也不判 EXPIRED。"""
        self.branch("SA-3-swe-3")
        rec = "**Task ID:** SA-3\n**PR:** #11 u\n**分支：** SA-3-swe-3\n<!-- task_pr.py：以下為 PR 說明 -->\nbody"
        self.ticket("SA-3-merge-platform.md", body=rec, age_min=300)
        self.ticket("SA-4-merge-platform.md", body="**分支：** SA-4-swe-4", age_min=300)   # 本機沒有分支、PR 開著
        self.ticket("SA-5-merge-platform.md", body="**分支：** SA-5-swe-5", age_min=300)   # 本機沒有分支、沒有 PR → 照舊 EXPIRED
        self.set_prs([pr(11, "SA-3-swe-3", now=self.now), pr(12, "SA-4-swe-4", now=self.now)])
        (self.pump / "prq-scan").write_text(f"12\tSA-4-swe-4\t{'a' * 40}\tPR WAIT #12 u {'a' * 40} user-merge（敏感路徑：.github/x）\t\n")
        for hold in (False, True):
            with self.subTest(hold=hold):
                if hold:
                    (self.pump / "hold-batch").write_text("")
                out = self.run_wa()
                self.assertEqual(self.status("SA-3", out), ("QUEUED", "merge", "推進器（開 review tab）（task PR #11）"))
                self.assertEqual(self.status("SA-4", out), ("QUEUED", "merge", "使用者（task PR #12）"))
                self.assertEqual(self.status("SA-5-merge-platform.md", out)[0], "EXPIRED")
                self.assertEqual(self.status("PR #11", out), ("OK", "pr", "推進器（開 review tab）"), "task PR 由 10b-pr 負責，不是 ORPHAN")
                self.assertNotIn("ORPHAN\tmerge", out)

    def test_hold_batch_without_task_pr(self):
        """hold-batch 存在、task PR 流程已上線：沒有 PR 的合併單 ORPHAN（下一步 migrate／lead）；外部帳號的同名 PR 不算 task PR；verify-fail 待修 → triage。"""
        self.branch("SA-6-swe-6")
        self.branch("SA-7-swe-7")
        self.ticket("SA-6-merge-platform.md", body="**分支：** SA-6-swe-6", age_min=5)
        self.ticket("SA-7-merge-platform.md", body="**分支：** SA-7-swe-7", age_min=30)
        self.ticket("SA-7-verify-fail.md", body="x", age_min=5)
        self.set_prs([pr(13, "SA-6-swe-6", login="other", now=self.now)])
        (self.pump / "hold-batch").write_text("")
        out = self.run_wa()
        self.assertEqual(self.status("SA-6", out), ("OK", "merge", "PR 流程"), "非本帳號 PR：交 pr 項（ORPHAN）判定")
        self.assertEqual(self.status("PR #13", out)[0], "ORPHAN")
        self.assertEqual(self.status("SA-7", out), ("OK", "merge", "triage"))
        self.set_prs([])
        out = self.run_wa()
        self.assertEqual(self.status("SA-6", out), ("ORPHAN", "merge", "新流程（PR-PER-TASK）"))

    def test_task_pr_record_without_open_pr(self):
        """B5：task_pr.py 的 PR 紀錄、分支沒有 OPEN PR → 依推進器結果分流：已合併未收尾 → 推進器／platform；已收尾 → EXPIRED；其他（已關閉）→ lead。"""
        self.branch("SA-9-swe-9")
        rec = "**Task ID:** SA-9\n**PR:** #21 u\n**分支：** SA-9-swe-9\n<!-- task_pr.py：以下為 PR 說明 -->\nbody"
        self.ticket("SA-9-merge-platform.md", body=rec, age_min=5)
        out = self.run_wa()
        self.assertEqual(self.status("SA-9", out)[1:], ("merge", "lead"))
        self.assertIn("task PR #21 沒有 OPEN PR", out)
        self.assertIn("pr-closed", {k for k, v in W.NEXT.items() if "lead 裁決" in v})
        (self.pump / "prq-scan").write_text(f"21\tSA-9-swe-9\t{'a' * 40}\tPR MERGED（未收尾）\t\n")
        out = self.run_wa()
        self.assertEqual(self.status("SA-9", out)[1:], ("merge", "推進器（無法收尾時 platform）"))
        self.assertIn("task PR #21 已在 GitHub 合併、本機未收尾", out)
        (self.pump / "task-landed-21").write_text("x\n")
        self.assertEqual(self.status("SA-9-merge-platform.md")[0], "EXPIRED")

    def test_empty_login_skips_pr_audit(self):
        """AUDIT-empty-login：PR 清單有資料但 gh 帳號查不到 → 本輪不稽核 PR（不誤報「沒有 OPEN PR」）、不寫空帳號快取；帳號正常照舊。"""
        self.branch("SA-9-swe-9")
        rec = "**Task ID:** SA-9\n**PR:** #21 u\n**分支：** SA-9-swe-9\n<!-- task_pr.py：以下為 PR 說明 -->\nbody"
        self.ticket("SA-9-merge-platform.md", body=rec, age_min=5)
        self.set_prs([pr(21, "SA-9-swe-9", now=self.now)])
        out = self.run_wa(FAKE_GH_LOGIN_FAIL="1")
        self.assertNotIn("沒有 OPEN PR", out)
        self.assertIn("gh 帳號（gh api user）查不到：本輪不稽核 PR", out)
        self.run_wa("pump", FAKE_GH_LOGIN_FAIL="1")
        self.assertFalse((self.pump / "workaudit-gh.json").exists(), "空帳號不寫快取")
        (self.pump / "workaudit-gh.json").write_text(json.dumps({"login": "", "prs": [pr(21, "SA-9-swe-9", now=self.now)]}))
        out = self.run_wa("jsonl")
        self.assertNotIn("沒有 OPEN PR", out, "快取 login 為空 → 視同無資料")
        out = self.run_wa()
        self.assertNotIn("沒有 OPEN PR", out)
        self.assertEqual(self.status("SA-9", out), ("QUEUED", "merge", "推進器（開 review tab）（task PR #21）"))

    def assert_record_not_judged(self, out, ctx):
        self.assertNotIn("migrate_merge_tickets.py", out, ctx)
        self.assertNotIn("沒有 OPEN PR", out, ctx)
        for ln in out.splitlines():
            if "SA-9" in ln:
                self.assertNotIn("ORPHAN", ln, ctx)
                self.assertNotIn("STALE", ln, ctx)

    def test_no_pr_data_record_skips_hold_branch(self):
        """PR-706 review：沒有 gh PR 資料（帳號查不到／gh pr list 失敗且無快取）時，task PR 紀錄不得落入 hold-batch 分支判 ORPHAN（migrate_merge_tickets.py）。"""
        self.branch("SA-9-swe-9")
        rec = "**Task ID:** SA-9\n**PR:** #21 u\n**分支：** SA-9-swe-9\n<!-- task_pr.py：以下為 PR 說明 -->\nbody"
        self.ticket("SA-9-merge-platform.md", body=rec, age_min=300)
        self.age_branch_tip("SA-9-swe-9", 300)
        self.set_prs([pr(21, "SA-9-swe-9", now=self.now)])
        (self.pump / "hold-batch").write_text("")
        for env in ({"FAKE_GH_LOGIN_FAIL": "1"}, {"FAKE_GH_PRS_FAIL": "1"}):
            for p in self.pump.iterdir():   # 每組情境從乾淨狀態開始（pump 推送有去重），保留 hold-batch
                if p.name != "hold-batch" and p.is_file():
                    p.unlink()
            for cmd in ("report", "pump", "jsonl"):
                with self.subTest(env=env, cmd=cmd):
                    out = self.run_wa(cmd, **env)
                    self.assert_record_not_judged(out, f"{env} {cmd}")
                    if cmd == "report":
                        self.assertEqual(self.status("SA-9", out)[:2], ("QUEUED", "merge"))
                        self.assertIn("本輪不稽核 PR", out)
            self.assertFalse((self.pump / "workaudit-gh.json").exists(), "沒有可用資料不寫快取")

    def test_worktree_field(self):
        self.branch("SA-7-swe-7")
        wt = pathlib.Path(self.tmp.name) / "wt" / "SA-7-swe-7"
        self.git("worktree", "add", "-q", str(wt), "SA-7-swe-7")
        self.ticket("SA-7-merge-platform.md", body=f"**Worktree path:** {wt}/oh-my-moda", age_min=5)
        self.ticket("SA-8-swe-ommd-merge-platform.md", body="**Branch:** SA-8-swe-ommd", age_min=5)
        out = self.run_wa()
        self.assertEqual(self.status("SA-7", out)[0], "OK")
        self.assertEqual(self.status("SA-8-swe-ommd-merge-platform.md", out)[0], "EXPIRED")


def pr(n, ref, login="me", upd_min=10, now=None, cross=False):
    t = time.gmtime((now or time.time()) - upd_min * 60)
    return {"number": n, "title": f"t{n}", "headRefName": ref, "headRefOid": "a" * 40, "author": {"login": login},
            "isCrossRepository": cross, "baseRefName": "main", "updatedAt": time.strftime("%Y-%m-%dT%H:%M:%SZ", t)}


class Pr(Base):
    def test_states(self):
        self.set_prs([pr(1, "pr/a", now=self.now), pr(2, "pr/b", upd_min=90, now=self.now), pr(3, "feature-x", now=self.now),
                      pr(4, "pr/c", login="other", now=self.now), pr(5, "pr/d", upd_min=90, now=self.now)])
        (self.pump / "prq-scan").write_text(f"5\tpr/d\t{'a' * 40}\tPR WAIT #5 {'a' * 40} user-merge（scripts/pump.sh）\t\n")
        out = self.run_wa()
        self.assertEqual(self.status("PR #1", out)[0], "OK")
        self.assertEqual(self.status("PR #2", out)[0], "STALE")
        self.assertEqual(self.status("PR #3", out)[0], "ORPHAN")
        self.assertEqual(self.status("PR #4", out)[0], "ORPHAN")
        self.assertEqual(self.status("PR #5", out), ("OK", "pr", "使用者"), "user-merge 門檻 1440 分")
        self.assertIsNone(self.status("PR #6", out), "已結（不在 OPEN 清單）不列")

    def test_task_pr_conflict(self):
        self.set_prs([pr(8, "SA-9-swe-9", now=self.now)])
        (self.pump / "prq-scan").write_text(f"8\tSA-9-swe-9\t{'a' * 40}\tPR WAIT #8 u {'a' * 40} conflict（與 main 衝突）\t\n")
        self.assertEqual(self.status("PR #8"), ("OK", "pr", "swe（無 tab 時 lead）解衝突"))
        self.set_prs([pr(8, "SA-9-swe-9", upd_min=90, now=self.now)])
        self.assertEqual(self.status("PR #8")[0], "STALE")
        self.assertEqual(self.pump_acts()["workaudit-lead"][2], "wD:pT", "逾時推 lead，不直接報 coordinator")

    def test_task_pr_hold_queued_not_stale(self):
        """2026-12-23 PR-HOLD：`PR WAIT … 暫緩合併（` → QUEUED（不催），逾時也不判 STALE。"""
        self.set_prs([pr(9, "SA-9-swe-9", upd_min=600, now=self.now)])
        (self.pump / "prq-scan").write_text(f"9\tSA-9-swe-9\t{'a' * 40}\tPR WAIT #9 u {'a' * 40} 暫緩合併（等 backport；…）\t\n")
        st, kind, who = self.status("PR #9")
        self.assertEqual((st, kind), ("QUEUED", "pr"))
        self.assertIn("暫緩合併", who)

    def test_rejected_goes_to_coordinator(self):
        self.set_prs([pr(7, "pr/e", upd_min=90, now=self.now)])
        (self.pump / "prq-scan").write_text(f"7\tpr/e\t{'a' * 40}\tPR REJECTED #7 {self.h}/PR-7-review-fail-coordinator.md\t\n")
        self.assertEqual(self.status("PR #7"), ("STALE", "pr", "coordinator"))

    def pump_acts(self):
        out = self.run_wa("pump", WORKAUDIT_POLL="0")
        return {x[0]: x for x in (ln.split("\t") for ln in out.splitlines() if ln)}

    def test_superseded_goes_to_lead(self):
        """同一 Task ID 有較新的 OPEN task PR → 舊 PR 交 lead 以 pr_close.py 關閉（使用者 2026-12-13）；新 PR、他人 PR 不受影響。"""
        self.set_prs([pr(65, "SA-208-swe-20261249", upd_min=90, now=self.now), pr(81, "SA-208-swe-20261265", now=self.now),
                      pr(66, "SA-209-swe-1", now=self.now), pr(90, "SA-209-swe-2", login="other", now=self.now)])
        out = self.run_wa()
        self.assertEqual(self.status("PR #65", out), ("STALE", "pr", "lead"))
        self.assertNotEqual(self.status("PR #81", out)[2], "lead")
        self.assertNotEqual(self.status("PR #66", out)[2], "lead", "他人帳號的 PR 不算取代")
        self.assertEqual(self.status("PR #90", out)[0], "ORPHAN")
        a = self.pump_acts()["workaudit-lead"]
        self.assertEqual(a[2], "wD:pT")
        self.assertIn("pr_close.py 65 --superseded-by 81", a[3])

    def test_round_limit_goes_to_lead(self):
        self.set_prs([pr(9, "SA-7-swe-3", upd_min=90, now=self.now)])
        (self.pump / "prq-scan").write_text(
            f"9\tSA-7-swe-3\t{'a' * 40}\tPR REJECTED #9 review FAIL（輪數上限：交 lead） {self.h}/SA-7-round-limit-lead.md\t\n")
        self.assertEqual(self.status("PR #9"), ("STALE", "pr", "lead"))
        a = self.pump_acts()["workaudit-lead"]
        self.assertEqual(a[2], "wD:pT")
        self.assertIn("round-limit-lead.md", a[3])
        self.assertIn("pr_close.py 9 --reason", a[3])

    def test_round_limit_decided_and_conflict_queue_when_full(self):
        (self.pump / "swe-cap").write_text("1\n")   # 上限 1：一個 swe tab 即滿（swe_cap.py 設定檔）
        self.set_prs([pr(9, "SA-7-swe-3", upd_min=90, now=self.now), pr(8, "SA-9-swe-9", upd_min=90, now=self.now)])
        (self.pump / "prq-scan").write_text(
            f"9\tSA-7-swe-3\t{'a' * 40}\tPR REJECTED #9 review FAIL（輪數上限：交 lead） {self.h}/SA-7-round-limit-lead.md\t\n"
            f"8\tSA-9-swe-9\t{'a' * 40}\tPR WAIT #8 u {'a' * 40} conflict（與 main 衝突）\t\n")
        sec = "## 退回第 7 次（head " + "a" * 40 + "）\n**來源：** 推進器：分支 `SA-7-swe-3` 的 PR #9 第 7 次退回：x\n**已達輪數上限 6：** y\n"
        self.ticket("SA-7-round-limit-lead.md", body="x\n\n## Reply\n**裁決完成：** 修到好，等名額\n" + sec, age_min=90)
        self.set_tabs({**RESIDENT, "swe-1": "wD:a"})
        self.assertEqual(self.status("PR #9", self.run_wa())[0], "STALE", "舊式（不帶 head）裁決不算已裁決 → 不排隊")
        self.ticket("SA-7-round-limit-lead.md", body="x\n\n## Reply\n" + sec + "**裁決：** " + "a" * 40 + " 續做\n", age_min=90)
        self.set_tabs({**RESIDENT, "swe-1": "wD:a"})
        out = self.run_wa()
        self.assertEqual(self.status("PR #9", out), ("QUEUED", "pr", "lead"), "已裁決＋名額滿 → 排隊")
        self.assertEqual(self.status("PR #8", out)[0], "QUEUED", "待解衝突＋名額滿 → 排隊")
        self.set_tabs(dict(RESIDENT))
        out = self.run_wa()
        self.assertEqual(self.status("PR #9", out)[0], "STALE", "名額空出 → 照常推 lead")
        self.ticket("SA-7-round-limit-lead.md", body="x\n\n## Reply\n", age_min=90)
        self.set_tabs({**RESIDENT, "swe-1": "wD:a"})
        self.assertEqual(self.status("PR #9", self.run_wa())[0], "STALE", "未裁決 → 不排隊")

    def test_rejected_queue_when_full(self):
        """推進器待開 swe 修退回（PR REJECTED、非 -coordinator／-pm／輪數上限）＋名額滿 → 排隊（2026-12-13 #93）。"""
        (self.pump / "swe-cap").write_text("1\n")   # 上限 1：一個 swe tab 即滿（swe_cap.py 設定檔）
        self.set_prs([pr(9, "SA-7-swe-3", upd_min=90, now=self.now), pr(8, "SA-9-swe-9", upd_min=90, now=self.now)])
        (self.pump / "prq-scan").write_text(
            f"9\tSA-7-swe-3\t{'a' * 40}\tPR REJECTED #9 CI FAIL（run 1）（退回：SA-7） {self.h}/SA-7-verify-fail.md\t\n"
            f"8\tSA-9-swe-9\t{'a' * 40}\tPR REJECTED #8 review FAIL {self.h}/SA-9-coordinator.md\t\n")
        self.set_tabs({**RESIDENT, "swe-1": "wD:a"})
        out = self.run_wa()
        self.assertEqual(self.status("PR #9", out)[0], "QUEUED", "推進器修退回＋名額滿 → 排隊")
        self.assertEqual(self.status("PR #8", out)[0], "STALE", "交 coordinator 的退回不排隊")
        self.set_tabs(dict(RESIDENT))
        self.assertEqual(self.status("PR #9", self.run_wa())[0], "STALE", "名額空出 → 照常逾時")


    def test_rejected_with_active_swe_delegates(self):
        """退回 PR 已有 swe 在修（handoff/<TaskID>-swe-N.md＋tab 在）→ QUEUED 交 swe 派工單項，即使名額未滿（2026-12-13 #93）。"""
        self.set_prs([pr(9, "SA-7-swe-3", upd_min=200, now=self.now)])
        (self.pump / "prq-scan").write_text(
            f"9\tSA-7-swe-3\t{'a' * 40}\tPR REJECTED #9 CI FAIL（run 1）（退回：SA-7） {self.h}/SA-7-verify-fail.md\t\n")
        self.set_tabs({**RESIDENT, "swe-4": "wD:a"})
        self.assertEqual(self.status("PR #9", self.run_wa())[0], "STALE", "swe tab 不是修這個 Task ID → 照常逾時")
        self.ticket("SA-7-swe-4.md", body="**Task ID:** SA-7\n", age_min=10)
        out = self.run_wa()
        self.assertEqual(self.status("PR #9", out)[0], "QUEUED")
        self.assertIn("由 swe-4 修正中", out)

    def test_pr_waiting_review_queue(self):
        """審查分頁已滿（REVIEW_CAP=1，正在審別的 PR）→ 等 review 的 PR 判 QUEUED（2026-12-14 #112）；有空位（上限 3）→ 不排隊、照常逾時（應已開）；tab 不在 → 照常。"""
        self.set_prs([pr(12, "pr/x", upd_min=90, now=self.now)])
        self.set_tabs({**RESIDENT, "review": "wD:rv"})
        self.assertEqual(self.status("PR #12", self.run_wa())[0], "STALE", "沒有開工紀錄 → 照常逾時")
        (self.root / "docs" / "coordination" / ".review-started").write_text(f"9 {'b' * 40} wD:rv 0 pr/y\n")
        out = self.run_wa(REVIEW_CAP="1")
        self.assertEqual(self.status("PR #12", out)[0], "QUEUED")
        self.assertIn("正在審 PR #9", out)
        self.set_tabs(dict(RESIDENT))
        self.assertEqual(self.status("PR #12", self.run_wa(REVIEW_CAP="1"))[0], "STALE", "review tab 不在 → 照常逾時")
        self.set_tabs({**RESIDENT, "review": "wD:rv"})
        self.assertEqual(self.status("PR #12", self.run_wa())[0], "STALE", "上限 3 仍有空位 → 不排隊（應已開）")

    def review_queue_setup(self, rollup=True):
        done = [{"__typename": "CheckRun", "name": "lint", "status": "COMPLETED", "conclusion": "SUCCESS"},
                {"__typename": "StatusContext", "context": "x", "state": "SUCCESS"}]
        prs = [pr(26, "D-8-swe-6", upd_min=90, now=self.now), pr(27, "D-9-swe-7", upd_min=90, now=self.now)]
        for p_ in prs:
            p_["headRefOid"] = f"{p_['number']}".ljust(40, "c")
            if rollup:
                p_["statusCheckRollup"] = done if rollup is True else rollup
        self.set_prs(prs)
        (self.pump / "prq-scan").write_text("".join(f"{p_['number']}\t{p_['headRefName']}\t{p_['headRefOid']}\tPR WAIT #{p_['number']} u {p_['headRefOid']}\t\n"
                                                    for p_ in prs))
        for n, m in ((26, 50), (27, 80)):   # #27 等得較久 → 排第 1
            w = self.pump / f"review-wait-{n}-{str(n).ljust(12, 'c')}"
            w.touch()
            self.age(w, m)

    def patrol(self, line, age_min):
        t = time.strftime("%Y-%m-%d %H:%M:%S", time.gmtime(self.now - age_min * 60))
        (self.root / "docs" / "coordination" / "patrol.log").write_text(f"2000-01-01 00:00:00 [pump] x\n{t} {line}\n")

    def test_review_queue_moving_is_queued(self):
        """CI 跑完、純 PR WAIT、review 佇列 45 分內有動靜 → QUEUED 附佇列位置；佇列不動 → STALE（2026-12-20 #426～#428）。"""
        self.review_queue_setup()
        self.patrol("[review] start wD:p1 PR #25（X-swe-5，head abc1234）", 10)
        out = self.run_wa(TZ="UTC")
        self.assertEqual(self.status("PR #26", out)[0], "QUEUED")
        self.assertEqual(self.status("PR #27", out)[0], "QUEUED")
        self.assertIn("第 2／2 位", out)
        self.assertIn("第 1／2 位", out)
        self.assertIn("PR #25 review 開工", out)
        self.patrol("[pump] review PR #25 已判定或審查對象已結束 → tab close", 20)
        out = self.run_wa(TZ="UTC")
        self.assertEqual(self.status("PR #26", out)[0], "QUEUED")
        self.assertIn("PR #25 review tab 關閉", out)
        self.patrol("[review] start wD:p1 PR #25（X-swe-5，head abc1234）", 50)
        self.assertEqual(self.status("PR #26", self.run_wa(TZ="UTC"))[0], "STALE", "佇列 45 分沒動 → 照常逾時")
        v = self.pump / f"review-verdict-25-{'d' * 12}"
        v.write_text("PASS " + "d" * 40)
        self.age(v, 5)
        self.assertEqual(self.status("PR #26", self.run_wa(TZ="UTC"))[0], "QUEUED", "判定成立也算佇列在動")

    def test_review_queue_requires_ci_done(self):
        self.patrol("[review] start wD:p1 PR #25（X-swe-5，head abc1234）", 10)
        self.review_queue_setup(rollup=[{"__typename": "CheckRun", "name": "lint", "status": "IN_PROGRESS", "conclusion": ""}])
        self.assertEqual(self.status("PR #26", self.run_wa(TZ="UTC"))[0], "STALE", "CI 未跑完")
        self.review_queue_setup(rollup=None)
        self.assertEqual(self.status("PR #26", self.run_wa(TZ="UTC"))[0], "STALE", "舊快取沒有 statusCheckRollup → 不判排隊")
        self.review_queue_setup(rollup=[{"__typename": "StatusContext", "context": "x", "state": "PENDING"}])
        self.assertEqual(self.status("PR #26", self.run_wa(TZ="UTC"))[0], "STALE", "StatusContext PENDING")

    def test_review_in_progress_counts_start(self):
        """正在審的 PR：開工時間算進展（PR 本身 90 分沒更新也不判 STALE）。"""
        self.review_queue_setup()
        self.set_tabs({**RESIDENT, "review": "wD:rv"})
        (self.root / "docs" / "coordination" / ".review-started").write_text(f"26 {'26'.ljust(40, 'c')} wD:rv {self.now - 300} D-8-swe-6\n")
        out = self.run_wa(TZ="UTC")
        self.assertEqual(self.status("PR #26", out), ("OK", "pr", "review"))
        self.assertEqual(self.status("PR #27", out)[0], "QUEUED")

    def test_swe_cap_file_overrides_default(self):
        """swe_cap.py 設定檔決定上限（使用者 2026-12-13 動態調整）：預設 2 時一個 swe 不算滿；設 1 → 滿。"""
        self.set_prs([pr(9, "SA-7-swe-3", upd_min=90, now=self.now)])
        (self.pump / "prq-scan").write_text(
            f"9\tSA-7-swe-3\t{'a' * 40}\tPR REJECTED #9 CI FAIL（run 1）（退回：SA-7） {self.h}/SA-7-verify-fail.md\t\n")
        self.set_tabs({**RESIDENT, "swe-1": "wD:a"})
        self.assertEqual(self.status("PR #9", self.run_wa())[0], "STALE", "預設 2：swe 1/2 未滿")
        (self.pump / "swe-cap").write_text("1\n")
        self.assertEqual(self.status("PR #9", self.run_wa())[0], "QUEUED", "設 1：swe 1/1 滿")
        (self.pump / "swe-cap").write_text("x\n")
        self.assertEqual(self.status("PR #9", self.run_wa())[0], "STALE", "內容不合法 → 預設 2")

    def test_swe_tid_branch_name_in_task_id_field(self):
        import work_audit as W
        self.assertEqual(W.swe_tid("**Task ID:** SA-208-swe-20261249\n", "SA-208-swe-20261249.md"), "SA-208")
        self.assertEqual(W.swe_tid("**Task ID:** DEVELOP-REGRESS-37237a7-mainfix\n", "x-swe-1.md"), "DEVELOP-REGRESS-37237a7-mainfix")
        self.assertEqual(W.swe_tid("", "SA-9-rel-swe-3.md"), "SA-9")

    def test_record_matched_by_branch(self):
        # 2026-12-19：PR 已合入、swe tab 已關，派工單 Reply 無 Done → 誤判 ORPHAN。以 PR 紀錄的分支欄對上派工單分支即視為已結
        self.ticket("PARITY-swe-20261809.md", body="# Task ID: PARITY（swe 實例 swe-20261809，分支 PARITY-swe-20261809）", age_min=10)
        self.ticket("RELEASE-v0.7.0-swe-20261811-swe-20261816.md",
                    body="**Task ID:** RELEASE-v0.7.0-swe-20261811（PR 檢查沒過，修正）\n**To:** swe-20261816", age_min=10)
        self.ticket("OTHER-swe-20261820.md", body="**Task ID:** OTHER（修正）", age_min=10)
        out = self.run_wa()
        for n in ("PARITY-swe-20261809", "RELEASE-v0.7.0-swe-20261811-swe-20261816", "OTHER-swe-20261820"):
            self.assertEqual(self.status(n, out)[0], "ORPHAN", n)
        self.ticket("PARITY-swe-merge-platform.md", body="**Task ID:** PARITY-swe\n**PR:** #376\n**分支：** PARITY-swe-20261809", age_min=5)
        (self.h / "archive").mkdir(exist_ok=True)
        (self.h / "archive" / "RELEASE-v0.7.0-swe-20261811-merge-platform.md").write_text(
            "**Task ID:** RELEASE-v0.7.0-swe-20261811\n**PR:** #379\n**分支：** RELEASE-v0.7.0-swe-20261811\n")
        out = self.run_wa()
        self.assertIsNone(self.status("PARITY-swe-20261809", out), "紀錄 ID PARITY-swe ≠ Task ID PARITY，分支相同")
        self.assertIsNone(self.status("RELEASE-v0.7.0-swe-20261811-swe-20261816", out), "Task ID 欄原文＝已歸檔紀錄的分支")
        self.assertEqual(self.status("OTHER-swe-20261820", out)[0], "ORPHAN", "分支對不上的仍判 ORPHAN")

    def test_closed_swe_ticket_worked_by_other_swe(self):
        # 2026-12-21 D-060-backport：派工單的 swe tab 已關，但另一個活著的 swe 依自己的派工單（分支／worktree 欄＝本單分支）在做 → 不判 ORPHAN（blocker_worked）
        br = "D-77-backport-v0.8.0"
        self.ticket(f"{br}-swe-5.md", body=f"**Task ID:** {br}\n**Worktree:** /x/{br}", age_min=90)
        self.ticket("D-77-swe-9.md", body=f"**Task ID:** D-77（PR 檢查沒過，修正）\n**分支／worktree（沿用，不另開）：** {br} ／ /x/{br}", age_min=30)
        self.set_tabs({**RESIDENT, "swe-9": "wD:a9"})
        st = self.status(f"{br}-swe-5")
        self.assertEqual(st[0], "OK", st)
        self.assertIn("swe-9", st[2])
        self.assertIn("接手 swe-5 單", st[2])
        self.set_tabs(RESIDENT)
        self.assertEqual(self.status(f"{br}-swe-5")[0], "ORPHAN", "沒有 swe 在做：仍 ORPHAN")
        self.set_tabs({**RESIDENT, "swe-8": "wD:a8"})
        self.ticket("Z-1-swe-8.md", body="**Task ID:** Z-1\n**分支：** Z-1-swe-8", age_min=20)
        self.assertEqual(self.status(f"{br}-swe-5")[0], "ORPHAN", "活著的 swe 做別的分支：仍 ORPHAN")

    def test_swe_ommd_live_task_is_not_orphan(self):
        self.ticket("D-61-swe-7.md", body="**Task ID:** D-61", age_min=20)
        sess = self.root / "docs/coordination/.swe-ommd-session"
        sess.parent.mkdir(parents=True, exist_ok=True)
        sess.write_text("session=x\ntask=D-61-swe-7\n", encoding="utf-8")
        self.set_tabs({**RESIDENT, "swe-ommd": "wD:o"})
        self.assertEqual(self.status("D-61-swe-7")[0], "OK")
        self.set_tabs({k: v for k, v in RESIDENT.items() if k != "swe-ommd"})
        self.assertEqual(self.status("D-61-swe-7")[0], "ORPHAN", "swe-ommd tab 不在")
        self.set_tabs({**RESIDENT, "swe-ommd": "wD:o"})
        sess.write_text("session=x\ntask=D-62-swe-8\n", encoding="utf-8")
        self.assertEqual(self.status("D-61-swe-7")[0], "ORPHAN", "ommd 在做別的任務")

    def test_closed_swe_label_not_matched_by_rel_ticket(self):
        # swe-7 tab 的最新派工單只取 *-swe-7.md，不含 *-rel-swe-7.md（label 撞號時誤把 rel-swe 單當成 swe-7 在做）
        self.ticket("R-1-backport-v0.8.0-rel-swe-7.md", body="**Task ID:** R-1-backport-v0.8.0", age_min=20)
        self.set_tabs({**RESIDENT, "swe-7": "wD:a7"})
        self.assertEqual(self.status("R-1-backport-v0.8.0-rel-swe-7")[0], "ORPHAN")

class Backlog(Base):
    def test_four_states(self):
        self.backlog([("SA-1", "Pending"), ("SA-2", "Done"), ("SA-3", "Pending")])
        self.ticket("ZZ-9-swe-9.md", body="**Task ID:** ZZ-9", age_min=10)   # 最近一次派工 10 分前
        out = self.run_wa()
        self.assertEqual(self.status("SA-1", out), ("OK", "backlog", "lead"))
        self.assertIsNone(self.status("SA-2", out))
        self.age(self.h / "ZZ-9-swe-9.md", 90)
        out = self.run_wa()
        self.assertEqual(self.status("SA-1", out)[0], "STALE")
        self.set_tabs({**RESIDENT, "swe-1": "wD:a", "swe-2": "wD:b", "swe-3": "wD:c"})
        out = self.run_wa()
        self.assertIsNone(self.status("SA-1", out), "名額滿：排隊，只列在 QUEUED 彙總行")
        self.assertIn("QUEUED\tbacklog\t2 項排隊", out)
        self.set_tabs({k: v for k, v in RESIDENT.items() if k != "lead"})
        self.assertEqual(self.status("SA-1")[0], "ORPHAN")

    def test_dispatched_and_clarify(self):
        self.backlog([("SA-1", "Pending"), ("SA-2", "Redo")])
        self.set_tabs({**RESIDENT, "swe-4": "wD:x"})
        self.ticket("SA-1-swe-4.md", body="**Task ID:** SA-1", age_min=90)
        acc = self.root / "oh-my-moda" / "docs" / "acceptance"
        acc.mkdir(parents=True)
        (acc / "SA-2.md").write_text("驗收\n**分類：** 需求待釐清\n")
        self.age(acc / "SA-2.md", 90)
        out = self.run_wa()
        self.assertIsNone(self.status("SA-1", out), "swe tab 的派工單在做")
        self.assertEqual(self.status("SA-2", out), ("STALE", "backlog", "pm"))

    def test_redo_marker_stale_after_archive(self):
        """Redo 已派（.redo 開工紀錄）→ 已處理；之後 PR 紀錄歸檔（lead 作廢 task PR，2026-12-17 SA-180）→ 回到待處理。"""
        self.backlog([("SA-2", "Redo")])
        (self.root / "docs" / "coordination" / ".redo-SA-2").write_text(f"{self.now - 3600}\n")
        self.assertIsNone(self.status("SA-2"), "已派、無新結果")
        (self.h / "archive").mkdir()
        self.ticket("archive/SA-2-merge-platform-pr9.md", age_min=5)
        self.assertIsNotNone(self.status("SA-2"), "開工後 PR 紀錄已歸檔 → 未處理")


    def test_redo_hold_token(self):
        """backlog 列含 [no-redo-dispatch]（redo_hold.py，2026-12-20 REDO-hold-SA-058）→ 維持 Redo 但不列待派工；移除標記 → 列出。"""
        b = self.root / "oh-my-moda" / "docs" / "requirements" / "backlog.md"
        self.backlog([("SA-2", "Redo"), ("SA-3", "Pending")])
        plain = b.read_text()
        b.write_text(plain.replace("| SA-2 | sa | item SA-2 | Redo | High | lead | n |", "| SA-2 | sa | item SA-2 | Redo | High | lead | n [no-redo-dispatch] |"))
        out = self.run_wa()
        self.assertIsNone(self.status("SA-2", out), "有標記 → 不催")
        self.assertEqual(self.status("SA-3", out)[1:], ("backlog", "lead"), "Pending 照常列出")
        b.write_text(plain)
        self.assertEqual(self.status("SA-2")[1:], ("backlog", "lead"), "沒有標記 → 待派 Redo")

class RoleMap(unittest.TestCase):
    """角色對照與 reference/roles.md、lib-roles.sh、pr_lib.py 一致。"""
    ROLES_MD = REPO / ".claude" / "skills" / "oh-my-moda-workflow" / "reference" / "roles.md"

    def test_roles_md_pane_table(self):
        tab = {}
        for ln in self.ROLES_MD.read_text(encoding="utf-8").splitlines():
            m = re.match(r"^\|\s*([a-z]+)[^|]*\|\s*`(wD:p[0-9A-Za-z]+)`\s*\|", ln)
            if m:
                tab[m.group(1)] = m.group(2)
        for role, pane in W.ROLE_PANES.items():
            self.assertEqual(tab.get(role), pane, role)

    def test_roles_md_has_section_for_every_suffix_role(self):
        text = self.ROLES_MD.read_text(encoding="utf-8")
        alts = re.search(r"-\(([^)]*)\)", W.SUFFIX_RE.pattern).group(1).split("|")
        for a in alts:
            role = "swe-N" if a.startswith("swe-") else "rel-swe-N" if a.startswith("rel-swe-") else a
            self.assertRegex(text, rf"(?m)^## {re.escape(role)}（", role)
            if role in W.ROLE_PANES:
                self.assertRegex(text, rf"(?m)^## {role}（{re.escape(W.ROLE_PANES[role])}", role)
        for e in W.EPHEMERAL_ROLES:
            self.assertRegex(text, rf"(?m)^## {re.escape(e)}（", e)

    def test_lib_roles_sh(self):
        lib = (REPO / "scripts" / "lib-roles.sh").read_text(encoding="utf-8")
        res = dict(re.findall(r"\[([a-z]+)\]=(wD:p[0-9A-Za-z]+)", re.search(r"declare -A RESIDENT=\(([^)]*)\)", lib).group(1)))
        res["coordinator"] = re.search(r"^COORD_PANE=(\S+)", lib, re.M).group(1)
        res["platform"] = re.search(r"^PLAT_PANE=(\S+)", lib, re.M).group(1)
        self.assertEqual(res, W.ROLE_PANES)
        self.assertEqual(int(re.search(r"(?m)^CAP=.*swe-cap.*\|\| CAP=([0-9]+)", lib).group(1)), W.CAP, "預設同 lib-roles.sh")
        self.assertEqual(W.SC.DEFAULT, W.CAP)
        self.assertEqual(int(re.search(r"^REL_CAP=([0-9]+)", lib, re.M).group(1)), W.REL_CAP, "rel-swe 上限同 lib-roles.sh")
        self.assertNotIn("rel", " ".join(res), "出版專用角色用完即關，不列常駐 RESIDENT")

    def test_role_of(self):
        cases = {"PR-PER-TASK-design-lead.md": "lead", "X-pm.md": "pm", "REQ-1-sa.md": "sa", "RELEASE-fail-v1.0.0-rc.1-triage.md": "triage",
                 "BATCH-20261209-1000-platform.md": "platform", "PR-24-review-fail-coordinator.md": "coordinator", "ACC-qa.md": "qa",
                 "SA-1-swe-12.md": "swe-12", "SA-1-merge-platform.md": None, "SA-1-swe-ommd.md": None, "PR-3-review.md": None,
                 "ACCEPT-procedure-pm.md": None, "RELEASE-PLAN-next-template.md": None, "X-update.md": None, "SA-1-verify-fail.md": None,
                 "X-rel-pm.md": "rel-pm", "X-rel-triage.md": "rel-triage", "RELEASE-v0.2.0-x-rel-swe-3.md": "rel-swe-3"}   # 尾碼取最左：-rel-pm 不是 -pm、-rel-swe-3 不是 swe-3
        for n, r in cases.items():
            self.assertEqual(W.role_of(n), r, n)

    def test_thresholds(self):
        self.assertEqual(W.STALE_MIN["handoff"], 60)
        self.assertEqual(W.STALE_MIN["blocker"], 30)
        self.assertTrue(all(v >= 30 for v in W.STALE_MIN.values()))


class Pump(Base):
    def acts(self, **kw):
        out = self.run_wa("pump", WORKAUDIT_POLL="0", **kw)
        return [ln.split("\t") for ln in out.splitlines() if ln]

    def test_stale_pushes_owner(self):
        self.ticket("PR-PER-TASK-design-lead.md", age_min=119)
        self.ticket("PROMOTE-STALE-VERDICT-lead.md", age_min=72)
        a = self.acts()
        self.assertEqual([x[:3] for x in a], [["workaudit-lead", "3600", "wD:pT"]])
        self.assertIn("PR-PER-TASK-design-lead", a[0][3])
        self.assertIn("PROMOTE-STALE-VERDICT-lead", a[0][3])
        self.assertIn("分前", a[0][3])
        self.assertIn("Reply", a[0][3])
        self.assertLess(a[0][3].index("PROMOTE"), a[0][3].index("PR-PER-TASK"), "新開的在前")
        self.assertNotIn("\n", a[0][3])
        self.assertIn("工作歸屬稽核：WORKAUDIT STALE 2", (self.root / "docs" / "coordination" / "patrol.log").read_text())

    def test_escalation_after_push(self):
        self.ticket("A-lead.md", age_min=150)          # 2.5 倍門檻
        a = self.acts()
        self.assertEqual([x[0] for x in a], ["workaudit-lead"], "還沒推過 → 不升級")
        mk = self.pump / "workaudit-lead"
        mk.write_text("")
        self.age(mk, 60)                                # 在「最後進展＋門檻」（90 分前）之後推過
        a = self.acts()
        self.assertEqual([x[0] for x in a], ["workaudit-lead", "workaudit-coordinator"])
        self.assertTrue(a[1][3].startswith("【回覆 coordinator】"))
        self.assertIn("[升級] handoff A-lead", a[1][3])
        self.assertEqual(a[1][2], "wD:p12")
        self.age(mk, 100)                               # 推送早於逾時（不是因逾時而推）→ 不升級
        self.assertEqual([x[0] for x in self.acts()], ["workaudit-lead"])

    def test_force_escalation_and_orphan(self):
        self.ticket("A-lead.md", age_min=250)          # ≥ 4 倍門檻一律交 coordinator
        self.ticket("B-pm.md", age_min=5)
        self.set_tabs({k: v for k, v in RESIDENT.items() if k != "pm"})
        a = self.acts()
        c = [x for x in a if x[0] == "workaudit-coordinator"][0]
        self.assertIn("[ORPHAN] handoff B-pm", c[3])
        self.assertIn("[升級] handoff A-lead", c[3])
        self.assertLess(c[3].index("[ORPHAN]"), c[3].index("[升級]"))

    def test_hold_batch_orphan_to_coordinator(self):
        self.branch("SA-1-swe-1")
        self.ticket("SA-1-merge-platform.md", body="**Branch:** SA-1-swe-1", age_min=5)
        (self.pump / "hold-batch").write_text("")
        a = self.acts()
        self.assertEqual(len(a), 1)
        self.assertEqual(a[0][:3], ["workaudit-coordinator", "3600", "wD:p12"])
        self.assertIn("hold-batch", a[0][3])

    def test_blocker_cooldown_and_quiet(self):
        self.ticket("RELEASE-fail-v0.1.0-rc.1-triage.md", age_min=45)
        a = self.acts()
        self.assertEqual(a[0][:3], ["workaudit-rel-triage", "1800", "rel-triage"], "推送對象是 label（pump push 以 rel_start.py 找／開 tab）")
        self.age(self.h / "RELEASE-fail-v0.1.0-rc.1-triage.md", 5)
        self.assertEqual(self.acts(), [], "沒有逾時就不推")

    def test_poll_throttle(self):
        self.ticket("A-lead.md", age_min=90)
        self.assertTrue(self.run_wa("pump"))
        self.assertEqual(self.run_wa("pump"), "", "POLL_S 內第二次不動作")

    def test_no_herdr_send(self):
        self.ticket("A-lead.md", age_min=90)
        self.acts()
        log = self.log.read_text() if self.log.exists() else ""
        self.assertNotRegex(log, r"herdr (agent|pane run|pane send|tab close)")


class Output(Base):
    def test_last_line(self):
        self.ticket("A-lead.md", age_min=5)
        self.assertEqual(self.run_wa().splitlines()[-1], "WORKAUDIT OK 1")
        self.ticket("B-lead.md", age_min=90)
        self.assertEqual(self.run_wa().splitlines()[-1], "WORKAUDIT STALE 1 ORPHAN 0 OPEN 2 EXPIRED 0")

    def test_jsonl_readonly(self):
        self.ticket("A-lead.md", age_min=90)
        before = sorted(p.name for p in self.pump.iterdir())
        out = self.run_wa("jsonl")
        rows = [json.loads(x) for x in out.splitlines()]
        self.assertEqual(rows[0]["status"], "STALE")
        self.assertEqual(before, sorted(p.name for p in self.pump.iterdir()), "jsonl 不寫檔")
        self.assertNotIn("gh pr list", self.log.read_text() if self.log.exists() else "", "jsonl 只讀 gh 快取，不連網")

    def test_usage(self):
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "work_audit.py"), "--root", "/x", "bogus"], capture_output=True, text=True)
        self.assertEqual(r.returncode, 2)


if __name__ == "__main__":
    unittest.main()
