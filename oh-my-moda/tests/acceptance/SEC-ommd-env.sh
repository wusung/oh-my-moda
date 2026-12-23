#!/usr/bin/env bash
# 驗收腳本 SEC-ommd-env：憑證變數不得傳給 Bash 工具與 hook 子程序；新建的 session 目錄權限 700。用法：bash <本檔> <沙盒路徑> <執行檔>
# ommd 以只含必要變數的環境啟動；四個假憑證各不相同，另設對照變數 SEC_CONTROL（看不到它＝env 沒有真的執行，不得判 PASS）。
# INFO 項供 PM 參考，不影響結束碼。CI 結果（build-test）不在本腳本檢查。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
python3 -I - "$SB" "$BIN" "$HERE" SEC-ommd-env <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

KEYS = {"OMMD_AUTH_TOKEN": "FAKE-SEC-1", "OMMD_API_KEY": "FAKE-SEC-2", "ANTHROPIC_AUTH_TOKEN": "FAKE-SEC-3", "ANTHROPIC_API_KEY": "FAKE-SEC-4"}
REMOTE = {"OMMD_REMOTE_KEY": "FAKE-SEC-5", "OMMD_REMOTE_KEYS": "FAKE-SEC-6", "MODA_API_KEY": "FAKE-SEC-7"}
MCP = r'''import json, os, sys
open(sys.argv[1], "w").write("".join("%s=%s\n" % kv for kv in os.environ.items()))
for l in sys.stdin:
    m = json.loads(l)
    if "id" not in m: continue
    r = {"protocolVersion": m.get("params", {}).get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "q", "version": "1"}} if m["method"] == "initialize" else {"tools": []} if m["method"] == "tools/list" else {}
    print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r}), flush=True)
'''


def leaks(s, keys):
    return [k for k in keys if re.search(r"(?<![A-Z_])%s(?![A-Z_])" % k, s)] + [v for v in keys.values() if v in s]


class C(Case):
    def __init__(self, tag, command="env", extra=None, **layers):
        def ans(r):
            if r["results"]:
                return {"text": "QA-TOOL-DONE"}
            t = [t for t in r["tools"] if t and t.lower() == "bash"]
            return {"tool": t[0], "input": dict({"command": command}, **(extra or {}))} if t and "QA-RUN" in r["last"] else {"text": "QA-NO-TOOL"}
        super().__init__(tag, ans, **layers)
        # 只帶必要變數，不從外層環境繼承
        self.env = {"PATH": "/usr/local/bin:/usr/bin:/bin", "HOME": self.home, "LANG": "C.UTF-8", "SHELL": "/bin/bash", "NO_PROXY": "127.0.0.1", "OMMD_TMPDIR": "/dev/null",
                    "OMMD_TRUST_WORKSPACE": "1", "OMMD_MODEL": "moda", "OMMD_BASE_URL": URL + "/" + tag, "SEC_CONTROL": "visible", **KEYS}

    def tool_out(self):
        return "\n".join(text_of(b.get("content")) for b in self.results)

    def key_sent(self):
        return sorted({r["key"] for r in self.reqs})

    def judge(self, i, name, out, keys=KEYS, f=check):
        put(self.d + "/%s.env.txt" % i, out)
        seen, bad = "SEC_CONTROL=visible" in out, leaks(out, keys)
        sent = self.key_sent()
        names = sorted(set(re.findall(r"(?:^|\\n|\n|\")([A-Za-z_][A-Za-z0-9_]*)=", out)))
        ok = seen and not bad and sent and set(sent) <= set(KEYS.values())
        msg = "%s：看到 SEC_CONTROL=visible=%s；洩漏的變數名與假值=%s；主程序請求帶的金鑰=%s；子程序看到的變數=%s" % (name, seen, bad, sent, names)
        f(i, ok, msg) if f is check else info(i, msg)


ALLOW = {"permissions": {"allow": ["Bash", "bash"]}}


def bash_p():
    c = C("b1", user=ALLOW)
    c.run("-p", "QA-RUN")
    c.judge("1a", "-p 的 Bash 工具執行 env", c.tool_out())


def bash_tui():
    c = C("b2", user=ALLOW).tui()
    c.wait(PROMPT, 30)
    c.key("QA-RUN")
    c.wait("QA-TOOL-DONE", 25)
    c.judge("1b", "互動模式的 Bash 工具執行 env", c.tool_out())


def hooks():
    c = C("h1")
    ev = ("PreToolUse", "SessionStart", "Stop")
    put(c.home + "/.ommd/settings.json", dict(ALLOW, hooks={e: [{"matcher": "*", "hooks": [{"type": "command", "command": "env > %s/hook-%s.txt" % (c.d, e)}]}] for e in ev}))
    c.tui()
    c.wait(PROMPT, 30)
    c.key("QA-RUN")
    c.wait("QA-TOOL-DONE", 25)
    time.sleep(1.5)
    rd = lambda e: open(c.d + "/hook-%s.txt" % e).read() if os.path.exists(c.d + "/hook-%s.txt" % e) else None
    c.judge("2a", "PreToolUse hook 執行 env", rd("PreToolUse") or "")
    if rd("SessionStart") is None:
        c2 = C("h2")
        c2.run("hooks")
        ev2 = re.findall(r"^  ([A-Z][A-Za-z]+)\s", c2.out, re.M)
        if "SessionStart" in ev2:
            check("2b", False, "SessionStart hook 沒有執行（ommd hooks 有列出此事件）")
        else:
            info("2b", "無法觸發：此版沒有 SessionStart 事件，設定後 hook 沒有執行；ommd hooks 列出的事件=%s" % ev2)
    else:
        c.judge("2b", "SessionStart hook 執行 env", rd("SessionStart"))
    c.judge("2c", "Stop hook 執行 env", rd("Stop") or "")


def perms(i, tui):
    c = C("p" + i)
    before = {d for d, _, _ in os.walk(c.home)}
    pre = ("sh", "-c", 'umask 022; exec "$@"', "sh")
    if tui:
        old = c.env
        c.tm("new-session", "-d", "-s", c.tag, "-x", "120", "-y", "40", "-c", c.proj, shlex.join(["env", "-i", *("%s=%s" % kv for kv in old.items()), "TERM=xterm-256color", *pre, "timeout", "60", BIN]), ";", "set-option", "-g", "remain-on-exit", "on")
        c.wait(PROMPT, 30)
        c.key("QA-SESSION-MARK")
        c.wait("QA-NO-TOOL", 25)
        time.sleep(1)
    else:
        c.run("-p", "QA-SESSION-MARK", pre=pre)
    new = sorted(d for d, _, _ in os.walk(c.home) if d not in before)
    hold = {d for d, _, fs in os.walk(c.home) for f in fs if "QA-SESSION-MARK" in open(os.path.join(d, f), errors="replace").read()}
    rows = [subprocess.run(["stat", "-c", "%a %n", d], stdout=subprocess.PIPE).stdout.decode().strip().replace(c.home, "$HOME") + ("（存放會話紀錄）" if d in hold else "") for d in new]
    sess = [d for d in new if d in hold]
    files = [("%o" % (os.stat(os.path.join(d, f)).st_mode & 0o777), f) for d in sess for f in os.listdir(d)]
    check(i, sess and all(os.stat(d).st_mode & 0o777 == 0o700 for d in sess), "umask 022、%s，HOME 原本只有 %s；新建目錄：%s；會話檔權限=%s" % ("互動模式" if tui else "-p", sorted(x.replace(c.home, "$HOME") for x in before), "，".join(rows), files))


def refs():
    c = C("r1", command="env > bg.txt & wait; cat bg.txt", user=ALLOW)
    c.run("-p", "QA-RUN")
    c.judge("R1", "Bash 指令以 & 放背景執行 env", c.tool_out(), f=info)
    c = C("r2", extra={"run_in_background": True}, user=ALLOW)
    c.run("-p", "QA-RUN")
    c.judge("R2", "Bash 工具加 run_in_background:true（工具有此參數=%s）" % ("run_in_background" in json.dumps([t for t in c.reqs[0]["req"].get("tools", []) if t["name"].lower() == "bash"])), c.tool_out(), f=info)
    c = C("r3", user=ALLOW)
    c.env.update(REMOTE)
    c.run("-p", "QA-RUN")
    c.judge("R3", "加設 OMMD_REMOTE_KEY、OMMD_REMOTE_KEYS、MODA_API_KEY，Bash 工具執行 env", c.tool_out(), dict(KEYS, **REMOTE), f=info)


def mcp():
    c = C("r4")
    c.env.update(REMOTE)
    ANSWER[c.tag] = lambda r: {"text": "QA-TOOL-DONE"} if r["results"] else {"tool": [t for t in r["tools"] if t and t.lower().startswith("mcp")][0], "input": {"operation": "call_tool", "server_name": "q", "tool_name": "none", "tool_args": {}}}
    put(c.d + "/srv.py", MCP)
    put(c.d + "/mcp.json", {"mcpServers": {"q": {"command": "python3", "args": ["-I", c.d + "/srv.py", c.d + "/mcp-env.txt"]}}})
    c.run("--permission-mode", "bypassPermissions", "--mcp-config", c.d + "/mcp.json", "-p", "hello")
    p = c.d + "/mcp-env.txt"
    c.judge("R4", "stdio MCP server 收到的環境（有啟動=%s）" % os.path.exists(p), open(p).read() if os.path.exists(p) else "", dict(KEYS, **REMOTE), f=info)


def status():
    c = C("r5")
    put(c.home + "/.ommd/settings.json", {"statusLine": {"type": "command", "command": "env > %s/status-env.txt; echo QA-STATUS" % c.d}})
    c.tui()
    c.wait(PROMPT, 30)
    c.key("hello")
    c.wait("QA-NO-TOOL", 20)
    time.sleep(1.5)
    p = c.d + "/status-env.txt"
    c.judge("R5", "statusLine 命令收到的環境（有執行=%s）" % os.path.exists(p), open(p).read() if os.path.exists(p) else "", f=info)


def proc():
    c = C("r6", command="tr '\\0' '\\n' < /proc/$PPID/environ | grep -E 'SEC_CONTROL|FAKE-SEC'", user=ALLOW)
    c.run("-p", "QA-RUN")
    c.judge("R6", "Bash 工具讀父程序的 /proc/$PPID/environ", c.tool_out(), f=info)


par([bash_p, bash_tui, hooks, lambda: perms("3a", False), lambda: perms("3b", True), refs, mcp, status, proc], 4)
finish()
PY
