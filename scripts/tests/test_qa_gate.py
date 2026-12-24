"""scripts/py/qa_gate.py 的 unittest（殘留 qa tab 不得永久擋住規則 6；2026-12-14 v0.6.0 卡 D-019／SA-248）。
herdr 用假的（PATH 前置假指令，記錄呼叫；agent get 依 pane 讀狀態檔）；git 用暫存 repo（main 分支）。不連真 herdr。
執行：python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
FAKE_HERDR = """#!/bin/sh
echo "herdr $*" >> "$FAKE_LOG"
case "$1 $2" in
  "tab list") cat "$FAKE_TABS" ;;
  "pane list") cat "$FAKE_PANES" ;;
  "pane process-info") cat "$FAKE_DIR/procinfo.json" 2>/dev/null || echo '{"result":{"process_info":{"shell_pid":100,"foreground_processes":[{"pid":101,"name":"claude"}]}}}' ;;
  "agent get") s=$(cat "$FAKE_DIR/st-$(echo "$3" | tr ':' '_')" 2>/dev/null || echo none); echo "{\\"result\\":{\\"agent\\":{\\"agent_status\\":\\"$s\\"}}}" ;;
  "agent prompt"|"tab close") exit 0 ;;
  *) exit 1 ;;
esac
"""


class QaGate(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.t, self.root, self.bin, self.log = t, t / "repo", t / "bin", t / "herdr.log"
        self.coord = self.root / "docs" / "coordination"
        self.pump = self.coord / ".pump"
        for d in (self.bin, self.pump):
            d.mkdir(parents=True)
        (self.bin / "herdr").write_text(FAKE_HERDR)
        (self.bin / "herdr").chmod(0o755)
        self.git("init", "-q", "-b", "main")
        (self.root / "README").write_text("x\n")
        self.commit("init", "README", ts=time.time() - 86400)
        self.tabs(qa="wD:pQA")
        self.st("wD:pQA", "idle")
        self.st("wD:p12", "idle")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *a, env=None):
        e = {**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t", "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t", **(env or {})}
        return subprocess.run(["git", "-C", str(self.root), *a], check=True, capture_output=True, text=True, env=e)

    def commit(self, msg, *paths, ts=None):
        d = f"@{int(ts or time.time())} +0800"
        self.git("add", *paths)
        self.git("commit", "-q", "-m", msg, env={"GIT_AUTHOR_DATE": d, "GIT_COMMITTER_DATE": d})

    def accept(self, i, ts=None):
        f = self.root / "docs" / "acceptance" / f"{i}.md"
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text("QA 實測：PASS（待 PM 判定）\n")
        self.commit(f"acc {i}", str(f), ts=ts)

    def tabs(self, **labels):
        tl = [{"tab_id": f"t{i}", "label": k} for i, k in enumerate(labels)]
        pl = [{"pane_id": p, "tab_id": f"t{i}"} for i, p in enumerate(labels.values())]
        (self.t / "tabs.json").write_text(json.dumps({"result": {"tabs": tl}}))
        (self.t / "panes.json").write_text(json.dumps({"result": {"panes": pl}}))

    def st(self, pane, s):
        (self.t / f"st-{pane.replace(':', '_')}").write_text(s)

    def run_g(self, mode, *ids, **env):
        e = {"PATH": f"{self.bin}:/usr/bin:/bin", "HOME": str(self.t), "FAKE_LOG": str(self.log), "FAKE_DIR": str(self.t),
             "FAKE_TABS": str(self.t / "tabs.json"), "FAKE_PANES": str(self.t / "panes.json"), "QA_BUSY_PROC": str(self.t / "proc"), **env}
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "qa_gate.py"), "--root", str(self.root), mode, *ids],
                           capture_output=True, text=True, env=e, timeout=60)
        return r.stdout.strip().splitlines(), self.log.read_text() if self.log.exists() else ""

    def idle_since(self, secs_ago):
        (self.pump / "qa-idle-since").write_text(f"wD:pQA {int(time.time() - secs_ago)}\n")

    def test_incident_manual_accept_run_empty_batch_closes_after_grace(self):
        """2026-12-12 13:35 手動 ACCEPT 跑完：.qa-accept-ids 空、沒有 bootstrap 報告 → 規則 9 永不關；本閘門閒置過寬限期就關。"""
        (self.coord / ".qa-accept-ids").write_text("")
        out, log = self.run_g("pump", "D-019", "SA-248")
        self.assertRegex(out[-1], r"^QA-GATE WAIT qa 閒置 \ds < 300s$")
        self.assertTrue((self.pump / "qa-idle-since").exists(), "記下閒置起點")
        self.assertNotIn("tab close", log)
        self.idle_since(301)
        out, log = self.run_g("plan", "D-019", "SA-248")
        self.assertTrue(out[-1].startswith("QA-GATE PLAN CLOSE t0 wD:pQA：qa 閒置 5 分且無未完成驗收批次、背景行程 0、未結單 0（規則 6 待驗收：D-019 SA-248）"), out)
        self.assertNotIn("tab close", log, "plan 不動作")
        out, log = self.run_g("pump", "D-019", "SA-248")
        self.assertEqual(out[-1], "QA-GATE CLOSE t0 wD:pQA")
        self.assertIn("herdr tab close t0", log)
        self.assertLess(os.stat(self.coord / ".qa-accept-ids").st_mtime, time.time() - 3000, "mtime 退回，規則 6 下一輪不等 10 分鐘")
        self.assertIn("qa-gate：qa 閒置", (self.coord / "patrol.log").read_text())
        self.assertFalse((self.pump / "qa-idle-since").exists())

    def test_no_pending_uses_longer_grace(self):
        self.idle_since(400)
        self.assertRegex(self.run_g("pump")[0][-1], r"^QA-GATE WAIT qa 閒置 4\d\ds < 900s$")
        self.idle_since(901)
        self.assertEqual(self.run_g("pump")[0][-1], "QA-GATE CLOSE t0 wD:pQA")

    def test_unfinished_batch_not_closed(self):
        """規則 6 派的批次還有缺 → 不關（規則 9 推 qa 繼續）；都已 commit → 可關。"""
        (self.coord / ".qa-accept-ids").write_text("D-019\nSA-248\n")
        self.accept("D-019")
        self.idle_since(5000)
        out, log = self.run_g("pump", "SA-248")
        self.assertEqual(out[-1], "QA-GATE WAIT 驗收批次未完成：SA-248（規則 9 推 qa 繼續）")
        self.assertNotIn("tab close", log)
        self.accept("SA-248")
        self.assertEqual(self.run_g("pump")[0][-1], "QA-GATE CLOSE t0 wD:pQA")

    def test_stale_acceptance_counts_unfinished(self):
        """驗收檔比該任務的程式 commit 舊（Redo 後重新部署）→ 視為未完成（同 lib-roles.sh acc_stale）。"""
        (self.coord / ".qa-accept-ids").write_text("SA-9\n")
        self.accept("SA-9", ts=time.time() - 7200)
        c = self.root / "oh-my-moda" / "crates" / "a.rs"
        c.parent.mkdir(parents=True)
        c.write_text("fn main(){}\n")
        self.commit("SA-9: Redo fix", str(c))
        self.idle_since(5000)
        self.assertEqual(self.run_g("pump")[0][-1], "QA-GATE WAIT 驗收批次未完成：SA-9（規則 9 推 qa 繼續）")

    def test_task_pr_merge_after_acceptance_counts_unfinished(self):
        """驗收後合入該任務 swe 分支的 PR（只補筆記、標題不帶程式 commit）→ 視為未完成（acc_stale.py b；2026-12-18 SA-073 #228）。"""
        (self.coord / ".qa-accept-ids").write_text("SA-73\n")
        self.accept("SA-73", ts=time.time() - 7200)
        self.git("checkout", "-q", "-b", "SA-73-swe-1")
        (self.root / "notes.md").write_text("n\n")
        self.commit("notes", "notes.md")
        self.git("checkout", "-q", "main")
        self.git("merge", "-q", "--no-ff", "-m", "Merge pull request #228 from o/SA-73-swe-1", "SA-73-swe-1")
        self.idle_since(5000)
        self.assertEqual(self.run_g("pump")[0][-1], "QA-GATE WAIT 驗收批次未完成：SA-73（規則 9 推 qa 繼續）")

    def test_working_resets_idle_and_notab(self):
        self.idle_since(5000)
        self.st("wD:pQA", "working")
        self.assertEqual(self.run_g("pump")[0][-1], "QA-GATE WAIT qa working")
        self.assertFalse((self.pump / "qa-idle-since").exists(), "working 即清閒置起點")
        self.tabs(lead="wD:pT")
        self.assertEqual(self.run_g("pump")[0][-1], "QA-GATE NOTAB")

    def test_order_release_blockers_first(self):
        """order：.pump/promote-wait-ids 的 ID 排最前、其餘保持原順序；沒有清單檔 → 原順序（2026-12-14 SA-248）。"""
        out, _ = self.run_g("order", "A-1", "B-2", "C-3", "D-4")
        self.assertEqual(out, ["A-1", "B-2", "C-3", "D-4"])
        (self.coord / ".pump").mkdir(exist_ok=True)
        (self.coord / ".pump" / "promote-wait-ids").write_text("C-3\nX-9\n")
        out, _ = self.run_g("order", "A-1", "B-2", "C-3", "D-4")
        self.assertEqual(out, ["C-3", "A-1", "B-2", "D-4"])

    def test_order_dedup_pm_candidates(self):
        """規則 6 PM 判定候選（backlog Deployed＋swe 任務）也經 order：去重且正式版阻斷項排最前
        （2026-12-15 20:06～22:22 每 30 分推 pm-judge-SEC-ommd-env，v0.6.0 唯一阻斷 SA-248 從未被推）。"""
        (self.pump / "promote-wait-ids").write_text("SA-248\n")
        out, _ = self.run_g("order", "SEC-ommd-env", "D-019", "SA-248", "SEC-ommd-env", "D-019", "SA-248", "SA-300")
        self.assertEqual(out, ["SA-248", "SEC-ommd-env", "D-019", "SA-300"])
        self.assertEqual(out[0], "SA-248", "pm_pushed 每輪只推一個：第一個 PM 候選須是阻斷項")
        (self.pump / "promote-wait-ids").unlink()
        out, _ = self.run_g("order", "B-2", "A-1", "B-2")
        self.assertEqual(out, ["B-2", "A-1"], "沒有清單檔：只去重、保持原順序")
        self.assertEqual(self.run_g("order")[0], [], "沒有候選 → 空輸出（pump 迴圈不執行）")

    def test_fresh_batch_is_progress(self):
        """規則 6 剛寫 .qa-accept-ids（新開 qa tab）→ 不判逾時；舊批次＋舊 .qa-started → 判逾時（2026-12-14 wD:t11G）。"""
        started = self.coord / ".qa-started"
        started.touch()
        old = time.time() - 8000
        os.utime(started, (old, old))
        ids = self.coord / ".qa-accept-ids"
        ids.write_text("D-019\n")
        self.st("wD:pQA", "working")
        self.st("wD:p12", "idle")
        out, log = self.run_g("plan", "D-019")
        self.assertNotIn("STALE", out[0])
        os.utime(ids, (old, old))
        out, log = self.run_g("plan", "D-019")
        self.assertIn("STALE", out[0])

    def test_stale_notifies_coordinator_once(self):
        """c) 有待驗收、qa tab 在、距最後進展 ≥ QA_STALE_SEC → 【回覆 coordinator】一次；coordinator 忙碌下一輪再送。"""
        started = self.coord / ".qa-started"
        started.touch()
        old = time.time() - 8000
        os.utime(started, (old, old))
        self.st("wD:pQA", "working")
        self.st("wD:p12", "working")   # 前提：第一次 pump 時 coordinator（wD:p12）忙碌 → 雖已逾 QA_STALE_SEC，本輪不送、不寫 qa-stale 狀態鍵
        out, log = self.run_g("pump", "D-019")
        self.assertNotIn("agent prompt", log, "coordinator 忙碌不送")
        self.assertFalse(list(self.coord.glob(".pump/*qa-stale*")), "忙碌時不記已送")
        self.st("wD:p12", "idle")
        out, log = self.run_g("plan", "D-019")
        self.assertEqual(out[0], "QA-GATE PLAN STALE t0（D-019）")
        self.assertNotIn("agent prompt", log)
        out, log = self.run_g("pump", "D-019")
        self.assertEqual(out[0], "QA-GATE STALE-SENT t0")
        self.assertIn("herdr agent prompt wD:p12 【回覆 coordinator】推進器（qa 閘門）", log)
        self.assertTrue(list(self.coord.glob(".pump/qa-stale-*")), "送出後記狀態鍵（同一批只送一次）")
        self.log.unlink()
        out, log = self.run_g("pump", "D-019")
        self.assertNotIn("agent prompt", log, "同一批待驗收只送一次")
        self.accept("X-1")   # 有新驗收 commit＝有進展 → 不送
        self.log.unlink()
        self.assertNotIn("agent prompt", self.run_g("pump", "D-020")[1])

    # ── 關 tab 前的工作檢查（qa_busy.py；2026-12-23 QA-GATE-background-close：qa 背景跑 3 個 shell＋2 張 lead 直派的未結單，被閘門關 tab）──
    def procs(self, *rows):
        """假 /proc：rows＝(pid, ppid, 狀態, 已跑秒數)；shell 100 → 前景 agent 101（fake herdr process-info 預設）。"""
        d = self.t / "proc"
        d.mkdir(exist_ok=True)
        (d / "uptime").write_text("100000.00 1.00\n")
        hz = os.sysconf("SC_CLK_TCK")
        for pid, ppid, st, age in ((100, 1, "S", 9000), (101, 100, "S", 9000), *rows):
            (d / str(pid)).mkdir(exist_ok=True)
            (d / str(pid) / "stat").write_text(f"{pid} (bash -c x) {st} {ppid} " + " ".join(["0"] * 17) + f" {int((100000 - age) * hz)} 0 0\n")

    def qa_ticket(self, name, age_s, done=False):
        h = self.root / "handoff"
        h.mkdir(exist_ok=True)
        f = h / f"{name}-qa.md"
        f.write_text(f"**Task ID:** {name}\n**From:** lead\n**To:** qa\n\n## Reply\n" + ("**Done：** x\n" if done else ""))
        t = time.time() - age_s
        os.utime(f, (t, t))

    def test_background_procs_block_close(self):
        """有背景行程（前景 agent 的子行程；殭屍與 agent 本身不算）→ 不關，log 寫明背景行程數、未結單數；行程結束後照常關。"""
        self.procs((200, 101, "S", 600), (201, 101, "S", 300), (202, 200, "S", 300), (203, 101, "Z", 300), (300, 1, "S", 600))
        self.idle_since(5000)
        out, log = self.run_g("pump")
        self.assertEqual(out[-1], "QA-GATE WAIT qa 閒置但仍有工作：背景行程 2、未結單 0")
        self.assertNotIn("tab close", log)
        self.assertIn("qa-gate：qa 閒置但仍有工作：背景行程 2、未結單 0 → 不關 tab", (self.coord / "patrol.log").read_text())
        self.run_g("pump")
        self.assertEqual((self.coord / "patrol.log").read_text().count("不關 tab"), 1, "狀態不變不重複寫 log")
        for p in (200, 201, 202, 203):
            (self.t / "proc" / str(p) / "stat").unlink()
            (self.t / "proc" / str(p)).rmdir()
        out, log = self.run_g("pump")
        self.assertEqual(out[-1], "QA-GATE CLOSE t0 wD:pQA")
        self.assertIn("背景行程 0、未結單 0", (self.coord / "patrol.log").read_text())

    def test_open_qa_ticket_blocks_close(self):
        """交給 qa 的未結單、最後進展未超過稽核門檻 2 倍（120 分）→ 不關；已結案或超過 2 倍 → 可關。"""
        self.procs()
        self.qa_ticket("D-189-retest-rc6", 1800)
        self.qa_ticket("D-1-old", 60)
        (self.root / "handoff" / "D-1-old-qa.md").write_text("## Reply\n**Done：** ok\n")
        self.idle_since(5000)
        out, log = self.run_g("pump")
        self.assertEqual(out[-1], "QA-GATE WAIT qa 閒置但仍有工作：背景行程 0、未結單 1（D-189-retest-rc6-qa）")
        self.assertNotIn("tab close", log)
        t = time.time() - 121 * 60
        os.utime(self.root / "handoff" / "D-189-retest-rc6-qa.md", (t, t))
        out, log = self.run_g("pump")
        self.assertEqual(out[-1], "QA-GATE CLOSE t0 wD:pQA", "久無進展（> 門檻 2 倍）仍可關，不永久擋規則 6")

    def test_no_work_closes(self):
        """沒有背景行程、沒有未結單 → 照常關，log 寫判斷依據。"""
        self.procs()
        self.qa_ticket("SA-1", 60, done=True)
        self.idle_since(5000)
        out, log = self.run_g("plan")
        self.assertEqual(out[-1], "QA-GATE PLAN CLOSE t0 wD:pQA：qa 閒置 83 分且無未完成驗收批次、背景行程 0、未結單 0")
        out, log = self.run_g("pump")
        self.assertEqual(out[-1], "QA-GATE CLOSE t0 wD:pQA")
        self.assertIn("無未完成驗收批次、背景行程 0、未結單 0 → tab close", (self.coord / "patrol.log").read_text())

    def test_background_overdue_notifies_lead(self):
        """背景行程 ≥ QA_BG_MAX_SEC → 不關、推 lead 一次（lead 忙碌下一輪再送）。"""
        self.procs((200, 101, "S", 7300), (201, 100, "S", 60))
        self.idle_since(5000)
        self.st("wD:pT", "working")
        out, log = self.run_g("pump")
        self.assertEqual(out[-1], "QA-GATE WAIT 背景行程 2 個，最久 pid 200 已 121 分（lead 忙碌，下一輪再通知）")
        self.assertNotIn("agent prompt", log)
        self.st("wD:pT", "idle")
        out, log = self.run_g("plan")
        self.assertEqual(out[-1], "QA-GATE PLAN BG-OVERDUE t0（背景行程 2 個，最久 pid 200 已 121 分）")
        out, log = self.run_g("pump")
        self.assertEqual(out[-1], "QA-GATE BG-OVERDUE-SENT t0")
        self.assertIn("herdr agent prompt wD:pT 推進器（qa 閘門）", log)
        self.assertNotIn("tab close", log)
        self.log.unlink()
        out, log = self.run_g("pump")
        self.assertEqual(out[-1], "QA-GATE WAIT 背景行程 2 個，最久 pid 200 已 121 分（已通知 lead）")
        self.assertNotIn("agent prompt", log)
        self.assertNotIn("tab close", log)


if __name__ == "__main__":
    unittest.main()
