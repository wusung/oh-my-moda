#!/usr/bin/env bash
# 驗收腳本 D-285（backlog D-285；REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-enter-exit-worktree-tools.md 的 AC-189-11、FR-189-11）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動模式（tmux），本機 stub 模型與隔離 HOME。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-285-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" D-285 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *


def case(tag, calls):
    """子代理依序呼叫 calls 後回 SUB-DONE；主會話呼叫 Agent 後回 MAIN-DONE。"""
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"})
    put(c.proj + "/a.txt", "a\n")
    for a in (["init", "-q", "-b", "main"], ["add", "-A"], ["-c", "user.name=qa", "-c", "user.email=qa@example.invalid", "commit", "-qm", "i"]):
        subprocess.run(["git", "-C", c.proj, *a], env=c.env, stdout=subprocess.DEVNULL, check=True)
    c.child = []

    def ans(r):
        first = text_of(r["req"]["messages"][0].get("content"))
        if "CHILD-TASK" in first and "PARENT" not in first:
            c.child.append(r)
            n = sum(1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
            return {"tool": calls[n][0], "input": calls[n][1]} if n < len(calls) else {"text": "SUB-DONE"}
        if r["results"]:
            return {"text": "MAIN-DONE"}
        return {"tool": "Agent", "input": {"description": "qa", "prompt": "CHILD-TASK", "subagent_type": "general-purpose"}}
    ANSWER[tag] = ans
    c.tui()
    c.wait(PROMPT, 30)
    time.sleep(1)
    c.key("PARENT go")
    c.done = c.wait("MAIN-DONE", 30)
    time.sleep(1.5)
    c.s = c.screen()
    c.res = []
    for r in c.child:
        for b in r["results"]:
            x = (bool(b.get("is_error")), one(text_of(b.get("content")), 200))
            if x not in c.res:
                c.res.append(x)
    info(tag, "畫面=%s" % c.s[c.s.find("PARENT go"):][:1400])
    info(tag, "子代理收到=%r" % c.res)
    return c


def block(s, title):
    """title 標頭之後到下一個 ● 之前的內容。"""
    m = re.search(r"● %s[^\n]*\n((?:(?!\s*●).*\n)*)" % title, s)
    return m[0] if m else ""


def main():
    a = case("enter", [("EnterWorktreeTool", {"name": "sub1"})])
    b = block(a.s, r"EnterWorktreeTool\(sub1\)")
    check("1-標題", b, "子代理 EnterWorktreeTool 標題 ● EnterWorktreeTool(sub1)")
    check("1-結果", "⎿" in b and "worktree-sub1" in b, "⎿ 結果含建立的 worktree／分支：%s" % one(b))
    check("1-繼續", a.done and len(a.child) == 2 and a.res and not a.res[0][0] and "SUB-DONE" in a.s, "子代理收到結果後繼續、主會話完成=%s 子代理請求=%d" % (a.done, len(a.child)))
    c = case("exit", [("EnterWorktreeTool", {"name": "sub2"}), ("ExitWorktreeTool", {"action": "remove"})])
    b = block(c.s, "ExitWorktreeTool")
    check("2-Exit", "⎿" in b and c.done and len(c.res) == 2 and not c.res[1][0], "子代理 ExitWorktreeTool 標題與 ⎿ 結果：%s" % one(b))
    d = case("err", [("EnterWorktreeTool", {"path": "/nonexistent-qa-path"})])
    b = block(d.s, "EnterWorktreeTool")
    check("3-錯誤", "⎿" in b and d.res and d.res[0][0] and d.done, "子代理 EnterWorktreeTool 失敗結果也顯示：%s" % one(b))
    n = case("none", [])
    check("4-對照", n.done and "● Agent" in n.s and "EnterWorktreeTool" not in n.s and "SUB-DONE" in n.s, "子代理不呼叫工具時，畫面沒有 EnterWorktreeTool")


main()
finish()
PY
