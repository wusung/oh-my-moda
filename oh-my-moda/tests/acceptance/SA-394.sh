#!/usr/bin/env bash
# 驗收腳本 SA-394（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-332-agent-definition-files.md 的 H3、H4、FR-332-20、21、AC-332-20、22）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。只用本機 stub 模型與隔離 HOME。約 20 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/SA-394-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-394 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

REC = ROOT + "/rec.sh"
put(REC, """#!/bin/sh
# 用法：rec.sh <紀錄檔> <pass|once|always> [訊息]
in=$(cat); printf '%s\\n' "$in" >> "$1"
case "$2" in
  once) if [ "$(wc -l < "$1")" -le 1 ]; then echo "${3:-WHY-394}" >&2; exit 2; fi ;;
  always) echo "${3:-WHY-394}" >&2; exit 2 ;;
esac
exit 0
""")


def command(c, name, mode="pass", why="WHY-394"):
    return "sh %s %s/%s.jsonl %s %s" % (REC, c.d, name, mode, why)


def inputs(c, name):
    try:
        return [json.loads(l) for l in open("%s/%s.jsonl" % (c.d, name)).read().splitlines() if l.strip()]
    except OSError:
        return []


def agent_md(c, name, hook_lines, where="home"):
    y = ""
    if hook_lines:
        y = "hooks:\n" + "".join("  %s:\n    - %shooks:\n        - type: command\n          command: %s\n" % (ev, ('matcher: %s\n      ' % m) if m else "", json.dumps(cmd)) for ev, cmd, m in hook_lines)
    put("%s/%s/.claude/agents/%s.md" % (c.d, where, name), "---\nname: %s\ndescription: qa agent %s\ntools: Read\n%s---\nQA-PROMPT-%s\n" % (name, name, y, name.upper()))


def sysm(r):
    return text_of(r["req"].get("system"))


def who(r):
    m = re.search(r"QA-PROMPT-(Z[TU])", sysm(r))
    return m[1] if m else "main"


def answer(delegates=("zt",)):
    def f(r):
        if who(r) != "main":
            return {"text": "sub-text"}
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        if n < len(delegates):
            return {"tool": "Agent", "input": {"description": "qa", "prompt": "QA-TASK-%d" % n, "subagent_type": delegates[n], "run_in_background": False}}
        return {"text": "main-end"}
    return f


def subs(c, name="ZT"):
    return [r for r in c.reqs if who(r) == name]


def has(rs, word):
    return [word in json.dumps(r["req"], ensure_ascii=False) for r in rs]


def show(c):
    print("INFO %s rc=%s out=%r 子代理請求=%d 主請求=%d err=%s" % (c.tag, c.rc, c.out.strip()[-60:], len(subs(c)), len([r for r in c.reqs if who(r) == "main"]), one(c.err.replace(ROOT, "<R>"), 500)), flush=True)


def new(tag, delegates=("zt",), **kw):
    return Case(tag, answer=answer(delegates), **kw)


def go(c, *a):
    c.run(*a, "-p", "go")
    show(c)
    return c


def basic():
    c = new("basic")
    agent_md(c, "zt", [("Stop", command(c, "stop"), "Read")])
    go(c)
    i = inputs(c, "stop")
    print("INFO basic 輸入欄位=%s" % (sorted(i[0]) if i else None), flush=True)
    check("H3a", len(i) == 1 and i[0].get("hook_event_name") == "SubagentStop" and i[0].get("agent_type") == "zt" and bool(i[0].get("agent_id")) and i[0].get("stop_hook_active") is False,
          "子代理結束時執行 1 次，SubagentStop、agent_type=zt、agent_id 非空、stop_hook_active=false（matcher 寫 Read 仍執行）：%s" % [{k: x.get(k) for k in ("hook_event_name", "agent_type", "agent_id", "stop_hook_active")} for x in i])
    check("H3b", i and i[0].get("agent_transcript_path") and i[0].get("transcript_path") and i[0]["agent_transcript_path"] != i[0]["transcript_path"], "輸入另有 agent_transcript_path，transcript_path 是主會話檔案")
    check("H3c", not re.search("Stop.*(尚未支援|不會執行)|目前不會執行", c.err) and "main-end" in c.out, "不再警告 Stop 不支援；工作正常完成")


def blocking():
    c = new("once")
    agent_md(c, "zt", [("Stop", command(c, "stop", "once"), None)])
    go(c)
    i, s = inputs(c, "stop"), subs(c)
    main = [r for r in c.reqs if who(r) == "main"]
    check("H3d", len(i) == 2 and [x.get("stop_hook_active") for x in i] == [False, True] and len(s) == 2 and has(s, "WHY-394")[-1] and not has(s, "WHY-394")[0],
          "exit 2 → 子代理繼續：輸入 %d 份、stop_hook_active=%s、子代理請求 %d 個、WHY 出現在 %s" % (len(i), [x.get("stop_hook_active") for x in i], len(s), has(s, "WHY-394")))
    check("H3e", not any(has(main, "WHY-394")) and "main-end" in c.out, "主會話請求不含阻擋原因；最終回答 main-end")


def limit():
    c = new("always")
    agent_md(c, "zt", [("Stop", command(c, "stop", "always"), None)])
    go(c)
    i = inputs(c, "stop")
    check("22a", len(i) == 9 and len(subs(c)) == 9 and c.rc == 0 and "main-end" in c.out, "每次 exit 2：連續擋 8 次後結束（hook %d 次、子代理請求 %d、rc=%s）" % (len(i), len(subs(c)), c.rc))
    check("22b", "SubagentStop hook blocked the stop" in c.err, "達上限時 stderr 有提示：%s" % [l for l in c.err.splitlines() if "blocked" in l][:2])


def main_agent():
    c = Case("mainagent", answer=lambda r: {"text": "main-end"})
    agent_md(c, "zt", [("Stop", command(c, "stop", "once"), None)])
    go(c, "--agent", "zt")
    i = inputs(c, "stop")
    check("H4", len(i) == 2 and all(x.get("hook_event_name") == "Stop" and not x.get("agent_id") for x in i) and len(c.reqs) == 2 and has(c.reqs, "WHY-394") == [False, True],
          "--agent 作主會話：Stop、無 agent_id、exit 2 後主會話繼續：%s 請求=%d" % ([(x.get("hook_event_name"), x.get("agent_id")) for x in i], len(c.reqs)))


def two():
    c = new("two", delegates=("zu", "zt"))
    agent_md(c, "zt", [("Stop", command(c, "stop"), None)])
    agent_md(c, "zu", [])
    go(c)
    i = inputs(c, "stop")
    check("20a", subs(c, "ZU") and subs(c, "ZT") and len(i) == 1 and i[0].get("agent_type") == "zt", "zu、zt 先後執行，只有 zt 有 hook → 只觸發 1 次且 agent_type=zt：%s" % [x.get("agent_type") for x in i])


def with_settings():
    c = new("allow")
    agent_md(c, "zt", [("Stop", command(c, "agent", "once"), None)])
    put(c.home + "/.ommd/settings.json", {"hooks": {"SubagentStop": [{"hooks": [{"type": "command", "command": command(c, "setsub")}]}],
                                                    "Stop": [{"hooks": [{"type": "command", "command": command(c, "setstop")}]}]}})
    go(c)
    a, ss, st = inputs(c, "agent"), inputs(c, "setsub"), inputs(c, "setstop")
    check("20b", len(a) == 2 and len(ss) == 2 and len(subs(c)) == 2, "設定檔允許、代理擋下 → 擋下（代理 %d、設定 SubagentStop %d、子代理請求 %d）" % (len(a), len(ss), len(subs(c))))
    check("H3f", len(st) == 1 and st[0].get("hook_event_name") == "Stop" and not st[0].get("agent_id"), "設定檔 Stop 只在主會話結束執行，不對子代理結束生效：%s" % [(x.get("hook_event_name"), x.get("agent_id")) for x in st])


def direct():
    c = new("direct")
    agent_md(c, "zt", [("SubagentStop", command(c, "stop"), None)])
    go(c)
    i = inputs(c, "stop")
    check("H3g", len(i) == 1 and i[0].get("hook_event_name") == "SubagentStop", "代理直接寫 SubagentStop 照常執行 1 次")


def policies():
    def run(tag, user=None, managed=None, args=(), where="home", flag=False):
        c = new(tag)
        cmd = command(c, "stop")
        if flag:
            args = (*args, "--agents", json.dumps({"zt": {"description": "qa", "prompt": "QA-PROMPT-ZT", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": cmd}]}]}}}))
        else:
            agent_md(c, "zt", [("Stop", cmd, None)], where)
        if user:
            put(c.home + "/.ommd/settings.json", user)
        if managed:
            put(c.d + "/managed.json", managed)
        go(c, *args)
        return c, len(inputs(c, "stop")), len(subs(c))

    for tag, kw, want in (("pctl", {}, 1), ("disable", {"user": {"disableAllHooks": True}}, 0), ("mdisable", {"managed": {"disableAllHooks": True}}, 0),
                          ("monly", {"managed": {"allowManagedHooksOnly": True}}, 0), ("flag", {"flag": True}, 1), 
                          ("untrusted", {"where": "proj"}, 0), ("trusted", {"where": "proj", "args": ("--trust-workspace",)}, 1)):
        c, n, s = run(tag, **kw)
        check("22c-" + tag, n == want and s >= 1 and c.rc == 0, "%s：hook 次數 %d（應 %d），子代理有執行（%d 個請求）" % (tag, n, want, s))
    # --bare 沒有委派用的工具時改以 --agent 作主會話驗證停用（對照只差 --bare）
    for tag, extra, want in (("bare-ctl", (), 1), ("bare", ("--bare",), 0)):
        c = Case(tag, answer=lambda r: {"text": "main-end"})
        js = json.dumps({"zt": {"description": "qa", "prompt": "QA-PROMPT-ZT", "hooks": {"Stop": [{"hooks": [{"type": "command", "command": command(c, "stop")}]}]}}})
        go(c, *extra, "--agents", js, "--agent", "zt")
        n = len(inputs(c, "stop"))
        print("INFO %s 工具=%s 系統提示含代理內文=%s" % (tag, c.reqs[0]["tools"] if c.reqs else None, bool(subs(c))), flush=True)
        check("22c-" + tag, n == want and c.rc == 0 and (len(subs(c)) == 1 or extra), "%s（--agent 主會話）：hook 次數 %d（應 %d）" % (tag, n, want))


par([basic, blocking, limit, main_agent, two, with_settings, direct, policies], 4)
finish()
PY
