"""scripts/py/wt_in_use.py：worktree 佔用檢查（swe-fix-start 與 herdr-prompt-guard 共用）。

測試情況（需求第 4 點）：
  1. swe-ommd session cwd = wt 且 swe-ommd 分頁在 → SKIP（rc 0）
  2. 僅 session task= 與 Task ID 相符（swe-ommd 在）→ SKIP（rc 0）
  3. swe-ommd 在別的 worktree，無 pane 指向本 wt → 可用（rc 1）
  4. 狀態檔不存在，無 pane → 可用（rc 1）
  5. 一般 swe pane cwd 在 wt 之下且有 agent 執行 → SKIP（rc 0，擋一般 swe 重複）
  6. wt 為空字串，swe-ommd 分頁在但 session task 是別的 ID，有其他 pane 的 agent 在執行 → 可用（rc 1，修正前會誤判 rc 0）
  7. wt 為空字串，swe-ommd 分頁在且 session task 與 taskid 相同 → SKIP（rc 0，條件 1 的 task 比對仍生效）

執行：python3 -I -m unittest scripts.tests.test_wt_in_use（或從 scripts/ 以 python3 -I -m unittest discover）
"""
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

SCRIPTS = pathlib.Path(__file__).resolve().parents[1]
sys.path.append(str(SCRIPTS / "py"))
import wt_in_use as W  # noqa: E402


class FakeProc:
    def __init__(self, rc, out, err=""):
        self.returncode = rc
        self.stdout = out
        self.stderr = err


def make_runner(tab_json, pane_json, agent_json):
    """agent_json: {pane_id: {"result": {"agent": {"agent": "moda"}|None}}}"""

    def run(cmd, timeout=30, **kwargs):
        c = list(cmd)
        if c[:3] == ["herdr", "tab", "list"]:
            return FakeProc(0, json.dumps({"result": {"tabs": tab_json}}))
        if c[:3] == ["herdr", "pane", "list"]:
            return FakeProc(0, json.dumps({"result": {"panes": pane_json}}))
        if c[:3] == ["herdr", "agent", "get"]:
            pid = c[3] if len(c) > 3 else ""
            body = agent_json.get(pid, {"result": {"agent": None}})
            return FakeProc(0, json.dumps(body))
        raise AssertionError(f"unexpected herdr command: {cmd}")

    return run


class WtInUseTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = self.tmp.name
        self.coord = pathlib.Path(self.root) / "docs" / "coordination"
        self.coord.mkdir(parents=True)
        self.session = self.coord / ".swe-ommd-session"
        self.wt = pathlib.Path(self.root) / "oh-my-moda-wt" / "D-111-swe-20262544"
        self.taskid = "D-111-swe-20262544"

    def write_session(self, lines):
        self.session.write_text("\n".join(lines) + "\n")

    def _call(self, runner):
        with mock.patch("subprocess.run", side_effect=runner):
            return W.main() or None  # main() 呼叫 sys.exit，需捕捉

    def run_main(self, runner):
        argv = ["--root", self.root, str(self.wt), self.taskid]
        with mock.patch("subprocess.run", side_effect=runner), \
             mock.patch.object(sys, "argv", ["test_wt_in_use.py"] + argv):
            return W.main()

    def test_swe_ommd_cwd_in_wt_skip(self):
        # 情況 1：session cwd = wt，swe-ommd 分頁在
        self.write_session([f"session=abc", f"cwd={self.wt}", "perm=auto", "bin=xxx", f"task={self.taskid}"])
        tabs = [{"tab_id": "wD:tOM", "label": "swe-ommd"}]
        panes = [{"pane_id": "wD:pOM", "tab_id": "wD:tOM", "cwd": str(self.wt), "foreground_cwd": str(self.wt)}]
        agents = {"wD:pOM": {"result": {"agent": {"agent": "ommd"}}}}
        code = self.run_main(make_runner(tabs, panes, agents))
        self.assertEqual(code, 0)

    def test_task_match_only_skip(self):
        # 情況 2：只有 task= 相符，cwd 不是 wt（但在任務下），swe-ommd 在
        self.write_session([f"session=abc", f"cwd={self.wt}/oh-my-moda", "perm=auto", "bin=xxx", f"task={self.taskid}"])
        tabs = [{"tab_id": "wD:tOM", "label": "swe-ommd"}]
        panes = [{"pane_id": "wD:pOM", "tab_id": "wD:tOM", "cwd": str(self.wt / "oh-my-moda"), "foreground_cwd": str(self.wt / "oh-my-moda")}]
        agents = {"wD:pOM": {"result": {"agent": {"agent": "ommd"}}}}
        code = self.run_main(make_runner(tabs, panes, agents))
        self.assertEqual(code, 0)

    def test_swe_ommd_other_wt_proceed(self):
        # 情況 3：swe-ommd 在別的 worktree，本 wt 無 pane 指向
        other = pathlib.Path(self.root) / "oh-my-moda-wt" / "D-222-swe-20262550"
        self.write_session([f"session=abc", f"cwd={other}", "perm=auto", "bin=xxx", f"task=D-222-swe-20262550"])
        tabs = [{"tab_id": "wD:tOM", "label": "swe-ommd"}]
        panes = [{"pane_id": "wD:pOM", "tab_id": "wD:tOM", "cwd": str(other), "foreground_cwd": str(other)}]
        agents = {"wD:pOM": {"result": {"agent": {"agent": "ommd"}}}}
        code = self.run_main(make_runner(tabs, panes, agents))
        self.assertEqual(code, 1)

    def test_session_missing_proceed(self):
        # 情況 4：狀態檔不存在，無 pane
        if self.session.exists():
            self.session.unlink()
        tabs = []
        panes = []
        code = self.run_main(make_runner(tabs, panes, {}))
        self.assertEqual(code, 1)

    def test_general_swe_in_wt_skip(self):
        # 情況 5：一般 swe pane cwd 在 wt 之下且有 agent（無 session）
        if self.session.exists():
            self.session.unlink()
        tabs = [{"tab_id": "wD:t1", "label": "swe-50"}]
        panes = [{"pane_id": "wD:p1", "tab_id": "wD:t1", "cwd": str(self.wt), "foreground_cwd": str(self.wt)}]
        agents = {"wD:p1": {"result": {"agent": {"agent": "moda"}}}}
        code = self.run_main(make_runner(tabs, panes, agents))
        self.assertEqual(code, 0)

    def test_empty_wt_other_task_proceed(self):
        # 情況 6：wt 為空字串，swe-ommd 分頁在但 session task 是別的 ID，有其他 pane 的 agent 在執行 → rc 1
        self.wt = ""
        self.write_session([f"session=abc", f"cwd={self.root}/oh-my-moda-wt/other", "perm=auto", "bin=xxx", "task=D-999-swe-20269999"])
        tabs = [{"tab_id": "wD:tOM", "label": "swe-ommd"}]
        panes = [{"pane_id": "wD:p1", "tab_id": "wD:t1", "cwd": str(self.root), "foreground_cwd": str(self.root)}]
        agents = {"wD:p1": {"result": {"agent": {"agent": "moda"}}}}
        code = self.run_main(make_runner(tabs, panes, agents))
        self.assertEqual(code, 1)

    def test_empty_wt_task_match_skip(self):
        # 情況 7：wt 為空字串，swe-ommd 分頁在且 session task 與 taskid 相同 → rc 0（條件 1 的 task 比對仍生效）
        self.wt = ""
        self.write_session([f"session=abc", f"cwd={self.root}/oh-my-moda-wt/other", "perm=auto", "bin=xxx", f"task={self.taskid}"])
        tabs = [{"tab_id": "wD:tOM", "label": "swe-ommd"}]
        panes = []
        code = self.run_main(make_runner(tabs, panes, {}))
        self.assertEqual(code, 0)


if __name__ == "__main__":
    unittest.main()
