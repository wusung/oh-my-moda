"""scripts/py/rel_start.py 的 unittest（出版專用臨時 tab rel-triage／rel-pm：依 label 找 tab、沒有就開、忙碌不送、工作結了且閒置才關）。
herdr 一律用假的（暫存目錄的 PATH 前置假指令，記錄每個呼叫）；不送真 herdr 訊息。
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
  "tab create") echo '{"result":{"root_pane":{"pane_id":"wD:pNEW"}}}' ;;
  "agent get") echo "{\\"result\\":{\\"agent\\":{\\"agent_status\\":\\"$(cat "$FAKE_STATUS")\\"}}}" ;;
  "pane run"|"agent prompt"|"tab close") exit 0 ;;
  *) exit 1 ;;
esac
"""


class RelStart(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        t = pathlib.Path(self.tmp.name)
        self.root = t / "repo"
        self.h = self.root / "handoff"
        self.h.mkdir(parents=True)
        (self.root / "docs" / "coordination").mkdir(parents=True)
        self.bin = t / "bin"
        self.bin.mkdir()
        (self.bin / "herdr").write_text(FAKE_HERDR)
        (self.bin / "herdr").chmod(0o755)
        self.log = t / "log"
        self.files = {k: t / f"{k}.json" for k in ("tabs", "panes")}
        self.status = t / "status"
        self.status.write_text("idle")
        self.set_tabs({})
        (self.root / "docs" / "coordination" / ".pump").mkdir()
        (self.root / "docs" / "coordination" / ".pump" / "rel-tabs-on").write_text("")   # 舊行為的測試；停用見 test_disabled_routes_to_resident

    def tearDown(self):
        self.tmp.cleanup()

    def set_tabs(self, tabs):
        self.files["tabs"].write_text(json.dumps({"result": {"tabs": [{"tab_id": f"t{i}", "label": k} for i, k in enumerate(tabs)]}}))
        self.files["panes"].write_text(json.dumps({"result": {"panes": [{"pane_id": p, "tab_id": f"t{i}"} for i, p in enumerate(tabs.values())]}}))

    def run_rs(self, *args, **env):
        e = {"PATH": f"{self.bin}:/usr/bin:/bin", "HOME": self.tmp.name, "FAKE_LOG": str(self.log), "FAKE_TABS": str(self.files["tabs"]),
             "FAKE_PANES": str(self.files["panes"]), "FAKE_STATUS": str(self.status), "REL_START_WAIT_N": "1", **env}
        r = subprocess.run([sys.executable, "-I", str(SCRIPTS / "py" / "rel_start.py"), "--root", str(self.root), *args],
                           capture_output=True, text=True, env=e, timeout=60)
        return r.returncode, r.stdout.strip().splitlines()[-1] if r.stdout.strip() else "", self.log.read_text() if self.log.exists() else ""

    def jobs(self, label):
        return self.root / "docs" / "coordination" / ".rel" / f"{label}.jobs"

    def test_start_when_missing_then_push_existing(self):
        f = self.h / "RELEASE-fail-v0.2.0-rc.1-triage.md"
        f.write_text("x\n\n## Reply\n")
        rc, last, log = self.run_rs("push", "rel-triage", "--msg", f"請執行 {f}（卡出版）")
        self.assertEqual((rc, last), (0, "REL STARTED rel-triage wD:pNEW"))
        self.assertIn("herdr tab create --workspace wD --label rel-triage", log)
        self.assertIn("herdr pane run wD:pNEW moda", log)
        self.assertIn("你是 rel-triage", log)
        self.assertIn(str(f), self.jobs("rel-triage").read_text())
        self.set_tabs({"rel-triage": "wD:pR1"})
        self.log.unlink()
        rc, last, log = self.run_rs("push", "rel-triage", "--msg", "再一則")
        self.assertEqual((rc, last), (0, "REL PUSHED rel-triage wD:pR1"))
        self.assertNotIn("tab create", log)
        self.status.write_text("working")
        rc, last, log = self.run_rs("push", "rel-triage", "--msg", "忙碌時")
        self.assertEqual((rc, last), (1, "REL BUSY rel-triage wD:pR1"), "忙碌不送、不重開第二個 tab")

    def test_disabled_routes_to_resident(self):
        """停用（使用者 2026-12-14）：不開 tab，改推常駐 triage／pm；忙碌不送。"""
        (self.root / "docs" / "coordination" / ".pump" / "rel-tabs-on").unlink()
        self.set_tabs({"triage": "wD:pF8", "pm": "wD:pW"})
        rc, last, log = self.run_rs("push", "rel-triage", "--msg", "請執行 x")
        self.assertEqual((rc, last), (0, "REL PUSHED triage wD:pF8"))
        self.assertNotIn("tab create", log)
        self.assertIn("原 rel-triage", log)
        rc, last, _ = self.run_rs("push", "rel-pm", "--msg", "y")
        self.assertEqual((rc, last), (0, "REL PUSHED pm wD:pW"))
        self.status.write_text("working")
        rc, last, log = self.run_rs("push", "rel-pm", "--msg", "z")
        self.assertEqual((rc, last), (1, "REL BUSY pm wD:pW"))
        self.set_tabs({})
        rc, last, log = self.run_rs("push", "rel-pm", "--msg", "z")
        self.assertEqual(rc, 1)
        self.assertNotIn("tab create", log)

    def test_unsupported_label(self):
        rc, last, _ = self.run_rs("push", "rel-swe-3", "--msg", "x")
        self.assertEqual(rc, 1)
        self.assertTrue(last.startswith("REL SKIP 不支援的 label"))

    def test_close_only_when_done_idle_and_grace(self):
        f = self.h / "REGRESS-abc1234-triage.md"
        f.write_text("x\n\n## Reply\n")
        self.run_rs("push", "rel-triage", "--msg", f"請執行 {f}")
        self.set_tabs({"rel-triage": "wD:pR1"})
        old = time.time() - 3600
        os.utime(self.jobs("rel-triage"), (old, old))
        self.assertEqual(self.run_rs("close")[1], "", "Reply 未裁決 → 不關")
        f.write_text(f"x\n\n## Reply\n派出 {self.h}/REGRESS-abc1234-fix-rel-swe-9.md\n")
        self.assertEqual(self.run_rs("close")[1], "REL CLOSED rel-triage wD:pR1")
        self.assertFalse(self.jobs("rel-triage").exists())
        self.assertIn("herdr tab close t0", self.log.read_text())

    def test_close_grace_and_busy(self):
        self.set_tabs({"rel-pm": "wD:pP1"})
        self.run_rs("push", "rel-pm", "--msg", "請執行 /x/handoff/RELEASE-NOTES-procedure-pm.md")
        self.assertEqual(self.run_rs("close")[1], "", "剛推送（寬限 600 秒內）不關")
        self.assertEqual(self.run_rs("close", REL_CLOSE_GRACE="0")[1], "REL CLOSED rel-pm wD:pP1", "程序單不算工作單")
        self.status.write_text("working")
        self.run_rs("push", "rel-pm", "--msg", "x")   # 忙碌不送，不寫紀錄
        self.assertEqual(self.run_rs("close", REL_CLOSE_GRACE="0")[1], "", "忙碌不關")

    def test_archived_ticket_counts_done(self):
        f = self.h / "RELEASE-PLAN-v0.3.0-pm.md"
        f.write_text("x\n\n## Reply\n")
        self.set_tabs({"rel-pm": "wD:pP1"})
        self.run_rs("push", "rel-pm", "--msg", f"請執行 {f}（規劃下一版）")
        self.assertEqual(self.run_rs("close", REL_CLOSE_GRACE="0")[1], "")
        f.write_text("x\n\n## Reply\n**規劃完成：** v0.3.0\n")
        self.assertEqual(self.run_rs("close", REL_CLOSE_GRACE="0")[1], "REL CLOSED rel-pm wD:pP1")


if __name__ == "__main__":
    unittest.main()
