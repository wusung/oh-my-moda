"""scripts/py/dispatch_check.py：派工單 Task ID 須在 backlog、引用 REQ 須屬該列（2026-12-20 SA-121／SA-122 事件）。"""
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.append(str(REPO / "scripts" / "py"))
import dispatch_check as dc  # noqa: E402

BACKLOG = """# Backlog

| ID | Source | Item | Status | Priority | Work Stream | Notes |
|----|--------|------|--------|----------|-------------|-------|
| SA-121 | sa | /tasks 擴充 | Pending | Medium | lead | SA patrol：REQ-112-session-tasks.md。2026-12-20 PM 更正：派工單把 REQ-121（屬 SA-130）誤當本項 |
| SA-130 | sa | plugin install --json | In Progress | Medium | lead | REQ-121-plugin-install-json-status.md；依賴 REQ-063-plugin-command |
| SA-013 | sa | Tool allowlist | Redo | Medium | lead | study per REQ-013-tool-allowlist.md |
| SA-071 | sa | Model selection | Done | Medium | lead | study per REQ-013-model-selection.md |
| SA-210 | sa | layout（REQ-207）：佈局
REQ：docs/requirements/sa/REQ-207-interactive-layout.md | Redo | High | lead | 續行列 |
| D-004 | defect | herdr 測試 | Redo | Medium | lead | 無 REQ |
| SA-121 | sa | 殘列 REQ-999 | Pending | Medium | lead | 殘列不覆蓋第一列 |
"""


def ticket(tid, to, body):
    return f"**Task ID:** {tid}\n**To:** {to}\n**Background:** {body}\n\n## Reply\n\n提到 REQ-555 不算\n"


class Base(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        d = Path(self.root, "oh-my-moda", "docs", "requirements", "sa")
        d.mkdir(parents=True)
        Path(d.parent, "backlog.md").write_text(BACKLOG, encoding="utf-8")
        for f in ("REQ-112-session-tasks.md", "REQ-121-plugin-install-json-status.md", "REQ-013-model-selection.md",
                  "REQ-013-tool-allowlist.md", "REQ-207-interactive-layout.md"):
            Path(d, f).write_text("x", encoding="utf-8")
        Path(self.root, "handoff").mkdir()
        self.backlog = dc.parse_backlog(dc.backlog_path(self.root))

    def tearDown(self):
        self.tmp.cleanup()

    def put(self, name, text):
        p = Path(self.root, "handoff", name)
        p.write_text(text, encoding="utf-8")
        return str(p)

    def run_cli(self, *argv, stdin=None):
        buf = io.StringIO()
        old = sys.stdin
        if stdin is not None:
            sys.stdin = io.StringIO(stdin)
        try:
            with redirect_stdout(buf):
                rc = dc.main(["--root", self.root, *argv])
        finally:
            sys.stdin = old
        return rc, buf.getvalue()


class Backlog(Base):
    def test_row_req_sources(self):
        self.assertEqual(self.backlog["SA-121"], {(112, "session-tasks")})   # Notes 的裸 REQ-121（更正說明）不算
        self.assertEqual(self.backlog["SA-130"], {(121, "plugin-install-json-status")})   # 依賴的裸 REQ-063 不算
        self.assertEqual(self.backlog["SA-210"], {(207, None), (207, "interactive-layout")})   # 續行
        self.assertEqual(self.backlog["D-004"], set())

    def test_req_file_prefers_row_filename(self):
        sa = os.path.join(self.root, "oh-my-moda", "docs", "requirements", "sa")
        self.assertEqual(dc.req_file(self.root, "SA-013"), os.path.join(sa, "REQ-013-tool-allowlist.md"))
        self.assertEqual(dc.req_file(self.root, "SA-210"), os.path.join(sa, "REQ-207-interactive-layout.md"))
        self.assertEqual(dc.req_file(self.root, "D-004"), "")
        self.assertEqual(dc.req_file(self.root, "NOPE-1"), "")


class Check(Base):
    def test_req_number_as_task_id_blocked_with_hint(self):
        p = self.put("SA-121-swe-20261825.md", ticket("SA-121", "swe-20261825", "實作 REQ-121-plugin-install-json-status.md"))
        lvl, tid, msg = dc.check(p, self.backlog)
        self.assertEqual((lvl, tid), ("BLOCK", "SA-121"))
        self.assertIn("SA-130", msg)
        self.assertIn("REQ-112", msg)

    def test_matching_req_ok(self):
        p = self.put("SA-130-swe-1.md", ticket("SA-130（Redo）", "swe-1", "REQ-121 與相依 REQ-063"))
        self.assertEqual(dc.check(p, self.backlog)[0], "OK")

    def test_same_number_different_slug_blocked(self):
        p = self.put("SA-013-swe-2.md", ticket("SA-013", "swe-2", "REQ：/x/REQ-013-model-selection.md"))
        lvl, _, msg = dc.check(p, self.backlog)
        self.assertEqual(lvl, "BLOCK")
        self.assertIn("SA-071", msg)

    def test_unknown_id_blocked(self):
        p = self.put("ZZ-1-swe-3.md", ticket("ZZ-1", "swe-3", "沒有 REQ"))
        lvl, _, msg = dc.check(p, self.backlog)
        self.assertEqual(lvl, "BLOCK")
        self.assertIn("不在 backlog", msg)

    def test_exempt_ids(self):
        for tid in ("MAIN-CI-fail-abc123", "RELEASE-v0.9.0-rc.1-fix", "SA-130-backport-v0.8.0", "INTEGRATE-fix-1a2b3c"):
            p = self.put(f"{tid}-swe-4.md", ticket(tid, "swe-4", "REQ-777"))
            self.assertEqual(dc.check(p, self.backlog)[0], "WARN", tid)

    def test_sub_ticket_of_backlog_id_warns_not_blocks(self):
        p = self.put("SA-121-verify-fix-swe-5.md", ticket("SA-121-verify-fix", "swe-5", "REQ-121"))
        self.assertEqual(dc.check(p, self.backlog)[0], "WARN")

    def test_swe_suffix_id_checked_against_base(self):
        p = self.put("SA-121-swe-ommd.md", ticket("SA-121-swe-ommd", "swe-ommd", "REQ-121"))
        self.assertEqual(dc.check(p, self.backlog)[0], "BLOCK")

    def test_legacy_ticket_without_taskid_line_uses_filename(self):
        p = self.put("D-004-swe-6.md", "# 交接單\n- To: swe-6\n")
        self.assertEqual(dc.check(p, self.backlog)[:2], ("OK", "D-004"))
        p = self.put("D-004-swe-7.md", "## 基本資訊\n- Task ID：D-004-swe-7（Redo）\n")
        self.assertEqual(dc.check(p, self.backlog)[:2], ("OK", "D-004-swe-7"))

    def test_row_without_req_warns(self):
        p = self.put("D-004-swe-8.md", ticket("D-004", "swe-8", "REQ-121"))
        self.assertEqual(dc.check(p, self.backlog)[0], "WARN")

    def test_reply_section_ignored(self):
        p = self.put("SA-130-swe-9.md", ticket("SA-130", "swe-9", "無"))
        self.assertEqual(dc.check(p, self.backlog)[0], "OK")


class Cli(Base):
    def test_check_exit_and_last_line(self):
        p = self.put("SA-121-swe-1.md", ticket("SA-121", "swe-1", "REQ-121"))
        rc, out = self.run_cli("check", p)
        self.assertEqual(rc, 1)
        self.assertTrue(out.strip().splitlines()[-1].startswith("已攔截："))
        rc, out = self.run_cli("check", "--warn-only", p)
        self.assertEqual(rc, 0)
        self.assertIn("DISPATCH-CHECK WARN", out)

    def test_missing_backlog_warns(self):
        os.remove(dc.backlog_path(self.root))
        p = self.put("SA-121-swe-1.md", ticket("SA-121", "swe-1", "REQ-121"))
        self.assertEqual(self.run_cli("check", p)[0], 0)

    def test_hook_only_dispatch_tickets(self):
        bad = self.put("SA-121-swe-1.md", ticket("SA-121", "swe-1", "REQ-121"))
        lead = self.put("SA-121-lead.md", ticket("SA-121", "lead", "REQ-121"))
        self.assertEqual(self.run_cli("hook", stdin=f'herdr agent prompt wD:pT "請執行 {bad}"')[0], 1)
        self.assertEqual(self.run_cli("hook", stdin=f'herdr pane send-text wD:p9 "請執行 {bad}"')[0], 1)
        self.assertEqual(self.run_cli("hook", stdin=f'herdr agent prompt wD:pT "Read {lead}"'), (0, ""))
        self.assertEqual(self.run_cli("hook", stdin=f"cat {bad}"), (0, ""))
        self.assertEqual(self.run_cli("hook", stdin='herdr agent prompt wD:pT "請執行 /nope/handoff/X-1-swe-1.md"'), (0, ""))

    def test_scan(self):
        self.put("SA-121-swe-1.md", ticket("SA-121", "swe-1", "REQ-121"))
        self.put("SA-130-swe-2.md", ticket("SA-130", "swe-2", "REQ-121"))
        Path(self.root, "handoff", "archive").mkdir()
        Path(self.root, "handoff", "archive", "SA-121-swe-3.md").write_text(ticket("SA-121", "swe-3", "REQ-112"), encoding="utf-8")
        rc, out = self.run_cli("scan")
        self.assertEqual(rc, 0)
        lines = out.strip().splitlines()
        self.assertEqual(lines[-1], "DISPATCH-SCAN 3 mismatch=1 unknown=0")
        self.assertTrue(lines[0].startswith("MISMATCH ") and "SA-121-swe-1.md" in lines[0] and "→ SA-130" in lines[0])


if __name__ == "__main__":
    unittest.main()
