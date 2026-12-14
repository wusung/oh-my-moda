"""chat_tab.py 單元測試（假 herdr）＋ chat 權限設定的必要條目。"""
import io
import json
import sys
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parents[1] / "py"))
import chat_tab as C  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]


class Fake:
    def __init__(self, tabs, panes):
        self.tabs, self.panes, self.calls = tabs, panes, []

    def __call__(self, *args):
        self.calls.append(args)
        if args[:2] == ("tab", "list"):
            return {"result": {"tabs": self.tabs}}
        if args[:2] == ("pane", "list"):
            return {"result": {"panes": self.panes}}
        if args[:2] == ("tab", "create"):
            return {"result": {"tab": {"tab_id": "wD:tN"}, "root_pane": {"pane_id": "wD:pN"}}}
        return {}


def run(fake, *argv):
    buf = io.StringIO()
    with redirect_stdout(buf):
        rc = C.main(["--root", str(ROOT), *argv], call=fake)
    return rc, buf.getvalue().strip().splitlines()[-1]


class ChatTab(unittest.TestCase):
    def test_creates_tab_and_starts_agent(self):
        f = Fake([{"tab_id": "wD:t1", "label": "lead"}], [])
        rc, last = run(f)
        self.assertEqual((rc, last), (0, "CHAT OK wD:pN created"))
        start = next(c for c in f.calls if c[:2] == ("agent", "start"))
        self.assertIn("dontAsk", start)
        self.assertIn("--no-focus", next(c for c in f.calls if c[:2] == ("tab", "create")))

    def test_running_agent_untouched(self):
        f = Fake([{"tab_id": "wD:tC", "label": "chat"}], [{"pane_id": "wD:pC", "tab_id": "wD:tC", "agent": "claude"}])
        rc, last = run(f)
        self.assertEqual(last, "CHAT OK wD:pC running")
        self.assertFalse(any(c[:2] == ("agent", "start") for c in f.calls))

    def test_existing_tab_without_agent_started(self):
        f = Fake([{"tab_id": "wD:tC", "label": "chat"}], [{"pane_id": "wD:pC", "tab_id": "wD:tC", "agent": None}])
        self.assertEqual(run(f)[1], "CHAT OK wD:pC started")

    def test_dry_run_changes_nothing(self):
        f = Fake([], [])
        rc, last = run(f, "--dry-run")
        self.assertTrue(last.startswith("CHAT DRY"))
        self.assertFalse(any(c[0] in ("agent",) or c[:2] == ("tab", "create") for c in f.calls))


class Settings(unittest.TestCase):
    def test_read_only_and_dispatch_only_to_coordinator(self):
        s = json.loads((ROOT / "scripts" / "chat" / "settings.json").read_text())["permissions"]
        self.assertEqual(s["defaultMode"], "dontAsk")
        for d in ("Edit", "Write", "NotebookEdit", "Bash(git push:*)", "Bash(gh auth:*)"):
            self.assertIn(d, s["deny"])
        prompts = [a for a in s["allow"] if a.startswith("Bash(herdr agent prompt")]
        self.assertEqual(prompts, ["Bash(herdr agent prompt wD:p12 *)"])   # 2026-12-14：舊寫法 `wD:p12 :*` 被 dontAsk 擋
        merges = [a for a in s["allow"] if "pr_merge.py" in a]   # 只開放完全唯讀的 --status（合併／--check 會寫入）
        self.assertEqual(len(merges), 1)
        self.assertTrue(merges[0].endswith(" --status *)"), merges[0])
        self.assertFalse([a for a in s["allow"] if a.startswith(("Bash(herdr pane send", "Bash(herdr pane run", "Bash(rg", "Bash(cat"))])

    def test_referenced_scripts_exist(self):
        """settings 與 prompt 引用的 repo 腳本都必須存在（PR #50 review 疑慮：work_audit.py）。"""
        text = (ROOT / "scripts" / "chat" / "settings.json").read_text() + (ROOT / "scripts" / "chat" / "prompt.md").read_text()
        import re
        refs = sorted(set(re.findall(r"/home/ubuntu/Workspace/oh-my-moda/(scripts/py/[\w.-]+\.py)", text)))
        self.assertIn("scripts/py/work_audit.py", refs)
        for r in refs:
            self.assertTrue((ROOT / r).is_file(), r)


if __name__ == "__main__":
    unittest.main()
