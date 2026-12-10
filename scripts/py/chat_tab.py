#!/usr/bin/env -S python3 -I
"""chat 入口分頁（使用者 2026-12-10：「開一個新的 tab chat 入口。單純是發問/唯讀/或是派工給你的」）。

用法：chat_tab.py [--workspace wD] [--root <repo>] [--dry-run]
  wD 沒有 label 為 chat 的 tab → `herdr tab create --label chat --cwd <repo> --no-focus`；
  該 tab 的 pane 沒有 agent → `herdr agent start chat --kind claude --pane <pane> -- <參數>`：
    --permission-mode dontAsk --settings scripts/chat/settings.json --append-system-prompt-file scripts/chat/prompt.md --name chat
  （dontAsk：settings 未列入 allow 的工具一律拒絕，不跳詢問；Edit／Write 與憑證路徑另列 deny）。
  已有 agent → 不動。不切換使用者焦點。
輸出最後一行：`CHAT OK <pane> <created|started|running>` | `CHAT DRY <要執行的動作>` | `CHAT FAIL <原因>`（exit 1）。
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def herdr(*args):
    r = subprocess.run(["herdr", *args], capture_output=True, text=True)
    if r.returncode != 0:
        raise RuntimeError(f"herdr {' '.join(args[:2])}：{(r.stderr or r.stdout).strip()[:300]}")
    return json.loads(r.stdout) if r.stdout.strip().startswith("{") else {}


def agent_args(root):
    return ["--permission-mode", "dontAsk",
            "--settings", str(root / "scripts" / "chat" / "settings.json"),
            "--append-system-prompt-file", str(root / "scripts" / "chat" / "prompt.md"),
            "--name", "chat"]


def find_tab(ws, call=herdr):
    tabs = call("tab", "list", "--workspace", ws)["result"]["tabs"]
    return next((t for t in tabs if t.get("label") == "chat"), None)


def pane_of(ws, tab_id, call=herdr):
    panes = call("pane", "list", "--workspace", ws)["result"]["panes"]
    ps = [p for p in panes if p.get("tab_id") == tab_id]
    return ps[0] if ps else None


def main(argv=None, call=herdr):
    ap = argparse.ArgumentParser()
    ap.add_argument("--workspace", default="wD")
    ap.add_argument("--root", default=str(ROOT))
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args(argv)
    root = Path(a.root)
    for f in ("settings.json", "prompt.md"):
        if not (root / "scripts" / "chat" / f).is_file():
            print(f"CHAT FAIL 缺少 {root}/scripts/chat/{f}")
            return 1
    try:
        tab = find_tab(a.workspace, call)
        state = "running"
        if tab is None:
            if a.dry_run:
                print(f"CHAT DRY 建立 tab chat（{a.workspace}）並啟動 claude {' '.join(agent_args(root))}")
                return 0
            r = call("tab", "create", "--workspace", a.workspace, "--label", "chat", "--cwd", str(root), "--no-focus")
            pane_id = r["result"]["root_pane"]["pane_id"]
            pane = {"pane_id": pane_id, "agent": None}
            state = "created"
        else:
            pane = pane_of(a.workspace, tab["tab_id"], call)
            if pane is None:
                print(f"CHAT FAIL tab {tab['tab_id']} 沒有 pane")
                return 1
            pane_id = pane["pane_id"]
        if not pane.get("agent"):
            if a.dry_run:
                print(f"CHAT DRY 在 {pane_id} 啟動 claude {' '.join(agent_args(root))}")
                return 0
            call("agent", "start", "chat", "--kind", "claude", "--pane", pane_id, "--timeout", "60000", "--", *agent_args(root))
            state = "started" if state == "running" else state
    except (RuntimeError, KeyError, ValueError) as e:
        print(f"CHAT FAIL {e}")
        return 1
    print(f"CHAT OK {pane_id} {state}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
