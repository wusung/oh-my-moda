#!/usr/bin/env -S python3 -I
"""worktree 佔用檢查（共用函式，供 swe-fix-start.sh、herdr-prompt-guard.sh 呼叫）。

輸出：rc 0＝被佔用（stdout 印原因），rc 1＝可用。

條件（任一成立即 rc 0）：
  1. docs/coordination/.swe-ommd-session 的 cwd=wt 或在 wt 之下，或 task=taskid，
     且 swe-ommd 分頁還在。
  2. 任何 herdr pane 的 cwd／foreground_cwd 在 wt 之下，且該 pane 有 agent 在執行
    （agent 欄位存在且非 none）。這一項也能擋下一般 swe 重複佔用同一 worktree。

狀態檔讀不到或格式不對時，改用 pane cwd 檢查（即條件 2）；兩者都查不到才放行。

設計：幾秒內完成（hook 有逾時），對 pane 僅對 cwd 在 wt 之下者才呼叫 herdr agent get。
"""
import argparse
import json
import os
import subprocess
import sys

WS = "wD"


def run(cmd, timeout=30):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout, p.stderr


def tab_list():
    rc, out, _ = run(["herdr", "tab", "list", "--workspace", WS], timeout=30)
    if rc != 0:
        return []
    try:
        return json.loads(out).get("result", {}).get("tabs", [])
    except Exception:
        return []


def pane_list():
    rc, out, _ = run(["herdr", "pane", "list", "--workspace", WS], timeout=30)
    if rc != 0:
        return []
    try:
        return json.loads(out).get("result", {}).get("panes", [])
    except Exception:
        return []


def under(path, base):
    # base 為空字串時（MAIN-CI-fail-* 尚未建立 worktree、wt 傳入 ""），不得對任何絕對路徑回 True，
    # 否則會誤判為佔用而擋下派工；條件 1 的 stask == taskid 比對仍獨立生效。
    if not base:
        return False
    return bool(path) and (path == base or path.startswith(base + "/"))


def read_session(coord, wt, taskid):
    """回傳 (session_ok, scwd, stask)。session_ok 為 True 表示檔案可讀且有內容。"""
    session = os.path.join(coord, ".swe-ommd-session")
    scwd = stask = ""
    ok = False
    if os.path.isfile(session):
        try:
            with open(session) as f:
                for line in f:
                    line = line.strip()
                    if line.startswith("cwd="):
                        scwd = line[4:]
                        ok = True
                    elif line.startswith("task="):
                        stask = line[5:]
                        ok = True
        except (OSError, UnicodeDecodeError):
            ok = False
            scwd = stask = ""
    return ok, scwd, stask


def swe_ommd_alive():
    for t in tab_list():
        if str(t.get("label") or "") == "swe-ommd":
            return True
    return False


def pane_has_agent(pane):
    pid = pane.get("pane_id")
    if not pid:
        return False
    rc, out, _ = run(["herdr", "agent", "get", pid], timeout=8)
    if rc != 0:
        return False
    try:
        agent = json.loads(out).get("result", {}).get("agent") or {}
    except Exception:
        return False
    name = agent.get("agent") or ""
    return bool(name) and name != "none"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("wt")
    ap.add_argument("taskid")
    a = ap.parse_args()
    root = a.root
    wt = a.wt
    taskid = a.taskid or ""
    coord = os.path.join(root, "docs", "coordination")

    # 條件 1：swe-ommd session
    session_ok, scwd, stask = read_session(coord, wt, taskid)
    if session_ok and swe_ommd_alive():
        if (scwd and under(scwd, wt)) or (stask and stask == taskid):
            print(f"swe-ommd session cwd={scwd or '-'} task={stask or '-'} 已在用 {wt}（任務 {taskid}）")
            return 0

    # 條件 2：任一 pane cwd/foreground_cwd 在 wt 之下，且有 agent 在執行
    for p in pane_list():
        for cand in (p.get("cwd"), p.get("foreground_cwd")):
            if under(cand, wt):
                if pane_has_agent(p):
                    print(f"pane {p.get('pane_id')} cwd={p.get('cwd')} agent 已在用 {wt}")
                    return 0
                break
    return 1


if __name__ == "__main__":
    sys.exit(main())
