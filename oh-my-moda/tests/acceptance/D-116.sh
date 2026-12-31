#!/usr/bin/env bash
# 驗收腳本 D-116（規格：backlog D-116 列的 Item 本身，無 REQ 編號；交接單 handoff/D-116-swe-20262242.md 僅作參考）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 規格摘要：子程序（Bash 工具、hook、statusLine、stdio MCP、MCP 健康檢查、外掛安裝命令）不得繼承 SENSITIVE_ENV_VARS 清單內的變數；
#   MCP 設定的 env 有明確給值時照給；PATH、HOME、proxy 等其他變數不變；主行程仍以環境變數的金鑰送模型請求。
# 清單來源：部署 hash 00c66170a 的 crates/oh-my-moda-config/src/env.rs `SENSITIVE_ENV_VARS`（11 項，末項 OMMD_TRUST_WORKSPACE＝crate::trust::TRUST_ENV）。
# 做法：127.0.0.1 stub 扮演模型（qa_lib）；主行程與各子程序的環境由本腳本完全指定：清單內每個變數設假值 FAKE-D116-Vnn，
#   子程序把 env 寫入沙盒內檔案，判定依檔案內容。輸出只印變數名稱與比對結果，不印假值。
# 隔離 HOME：所有路徑落在沙盒（INCIDENT-claude-json-purge 2026-12-20）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-116-home"; mkdir -p "$HOME"
python3 -I - "$SB" "$BIN" "$HERE" D-116 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

# 清單（deployed 00c66170a SENSITIVE_ENV_VARS 順序）
NAMES = ["OMMD_AUTH_TOKEN", "ANTHROPIC_AUTH_TOKEN", "OMMD_API_KEY", "ANTHROPIC_API_KEY", "MODA_API_KEY", "OMMD_REMOTE_KEY",
         "OMMD_REMOTE_KEYS", "OMD_REMOTE_KEY", "OMD_REMOTE_KEYS", "MCP_CLIENT_SECRET", "OMMD_TRUST_WORKSPACE"]
VALS = {n: "FAKE-D116-V%02d" % (i + 1) for i, n in enumerate(NAMES)}
PATH = "/usr/local/bin:/usr/bin:/bin:/home/ubuntu/.cargo/bin"
PROXY = "http://proxy.d116.invalid:3128"
CUSTOM = "d116-custom-zz"
EXPL = {"ANTHROPIC_API_KEY": "FAKE-D116-EXPL-KEY"}   # MCP 設定 env 的明確值（變數名在清單內）
ALLOW = {"permissions": {"allow": ["Bash", "bash"]}}
SRV = r'''import json, os, sys
open(sys.argv[1], "w").write("".join("%s=%s\n" % kv for kv in os.environ.items()))
for l in sys.stdin:
    m = json.loads(l)
    if "id" not in m: continue
    r = {"protocolVersion": m.get("params", {}).get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "q", "version": "1"}} if m["method"] == "initialize" else {"tools": []} if m["method"] == "tools/list" else {}
    print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r}), flush=True)
'''


def mk(tag, answer=None, **layers):
    """情境（沙盒內假 HOME）；環境完全由本腳本指定，不從外層繼承。"""
    c = Case(tag, answer=answer, **layers)
    c.env = {"PATH": PATH, "HOME": c.home, "LANG": "C.UTF-8", "NO_PROXY": "127.0.0.1", "HTTPS_PROXY": PROXY, "D116_CUSTOM": CUSTOM,
             "OMMD_TMPDIR": OMMD_TMP, "OMMD_MODEL": "moda", "OMMD_BASE_URL": URL + "/" + tag, "OMMD_MANAGED_SETTINGS_FILE": c.d + "/managed.json"}
    c.env.update(VALS)
    return c


def bash_answer(out):
    """stub：第一回合要求 Bash 執行 env 寫入 out；收到結果後結束。"""
    def ans(r):
        if r["results"]:
            return {"text": "QA-TOOL-DONE"}
        t = [t for t in r["tools"] if t and t.lower() == "bash"]
        return {"tool": t[0], "input": {"command": "env > %s; echo QA-TOOL-DONE" % out}} if t and "QA-RUN" in r["last"] else {"text": "QA-NO-TOOL"}
    return ans


def env_of(path):
    if not os.path.exists(path):
        return None
    return dict(l.split("=", 1) for l in open(path, errors="replace").read().splitlines() if "=" in l)


def judge(i, name, path, c, explicit=None):
    """判定：清單變數名稱與假值皆不殘留（明確給值者除外，且須原樣傳入）；PATH、HOME、HTTPS_PROXY、D116_CUSTOM 不變。"""
    explicit = explicit or {}
    env = env_of(path)
    if env is None:
        return check(i, False, "%s：子程序沒有執行（無輸出檔）" % name)
    raw = open(path, errors="replace").read()
    names = [n for n in NAMES if n in env and n not in explicit]
    vals = [n for n in NAMES if VALS[n] in raw]
    expl_ok = all(env.get(k) == v for k, v in explicit.items())
    import re as _re
    _rp = _re.sub(r'^' + _re.escape(c.home) + r'/\.ommd/rm-guard/[^:]*:', '', env.get("PATH") or '', count=1)
    _path_ok = (_rp == PATH)
    _ctrl = {"HOME": c.home, "HTTPS_PROXY": PROXY, "D116_CUSTOM": CUSTOM}
    _bad = [k for k, v in _ctrl.items() if env.get(k) != v]
    bad = ([] if _path_ok else ["PATH"]) + _bad
    check(i, not names and not vals and expl_ok and not bad,
          "%s：清單變數名稱殘留（應為 0）=%s；假值殘留=%s；明確值%s；對照變數不符=%s；子程序看到 %d 個變數" %
          (name, names, vals, "原樣傳入" if expl_ok else "未原樣傳入", bad, len(env)))


# 1 Bash 工具子程序
c1 = mk("d1", answer=bash_answer(None), user=ALLOW)
ANSWER["d1"] = bash_answer(c1.d + "/bash-env.txt")
c1.run("--trust-workspace", "-p", "QA-RUN")
judge(1, "Bash 工具子程序", c1.d + "/bash-env.txt", c1)

# 2 PreToolUse hook 子程序（hook 指令寫 env；Bash 工具本身只回 QA-TOOL-DONE）
c2 = mk("d2", answer=bash_answer(None), user=ALLOW)
ANSWER["d2"] = bash_answer(c2.d + "/bash-noop.txt")
put(c2.home + "/.ommd/settings.json", dict(ALLOW, hooks={"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": "env > %s" % (c2.d + "/hook-env.txt")}]}]}))
c2.run("--trust-workspace", "-p", "QA-RUN")
judge(2, "PreToolUse hook 子程序", c2.d + "/hook-env.txt", c2)

# 3 statusLine 子程序（互動 TUI）
c3 = mk("d3", answer=lambda r: {"text": "QA-NO-TOOL"})
put(c3.home + "/.ommd/settings.json", {"statusLine": {"type": "command", "command": "env > %s; echo QA-STATUS" % (c3.d + "/status-env.txt")}})
c3.tui("--trust-workspace")
c3.wait(PROMPT, 30)
c3.key("hello")
c3.wait("QA-NO-TOOL", 25)
time.sleep(2)
judge(3, "statusLine 子程序", c3.d + "/status-env.txt", c3)


# 4、7 stdio MCP 連線子程序（4 無明確 env；7 設定 env 明確給 ANTHROPIC_API_KEY）
def mcp_conn(tag, explicit=None):
    c = mk(tag, answer=lambda r: {"text": "STUB-DONE"})
    put(c.d + "/srv.py", SRV)
    srv = {"command": "python3", "args": ["-I", c.d + "/srv.py", c.d + "/mcp-env.txt"]}
    if explicit:
        srv["env"] = explicit
    put(c.d + "/mcp.json", {"mcpServers": {"q": srv}})
    c.run("--trust-workspace", "--permission-mode", "bypassPermissions", "--mcp-config", c.d + "/mcp.json", "-p", "hello")
    return c


c4 = mcp_conn("m1")
judge(4, "stdio MCP 連線子程序", c4.d + "/mcp-env.txt", c4)


# 5、8 MCP 健康檢查子程序（ommd mcp list；伺服器以 user scope 寫入沙盒 HOME；8 設定 env 明確給 ANTHROPIC_API_KEY）
def mcp_health(tag, explicit=None):
    c = mk(tag)
    put(c.d + "/srv.py", SRV)
    srv = {"type": "stdio", "command": "python3", "args": ["-I", c.d + "/srv.py", c.d + "/health-env.txt"]}
    if explicit:
        srv["env"] = explicit
    c.run("mcp", "add-json", "-s", "user", "q", json.dumps(srv))
    c.run("mcp", "list", "--trust-workspace")
    return c


c5 = mcp_health("m2")
judge(5, "MCP 健康檢查子程序", c5.d + "/health-env.txt", c5)

# 6 外掛安裝命令子程序（install 命令為 env）
c6 = mk("p1")
plug = c6.d + "/plug"
put(plug + "/plugin.json", {"name": "d116plug", "version": "1.0.0"})
put(plug + "/skills/d116skill/SKILL.md", "---\nname: d116skill\ndescription: probe\ninstall: env > %s; echo INSTALLED >&2\n---\nbody\n" % (c6.d + "/plugin-env.txt"))
c6.run("plugin", "install", plug, "--json", "--trust-workspace")
judge(6, "外掛安裝命令子程序", c6.d + "/plugin-env.txt", c6)

# 7 stdio MCP 連線，設定 env 明確給值
c7 = mcp_conn("m3", EXPL)
judge(7, "stdio MCP 連線（設定 env 明確給 ANTHROPIC_API_KEY）", c7.d + "/mcp-env.txt", c7, explicit=EXPL)

# 8 MCP 健康檢查，設定 env 明確給值
c8 = mcp_health("m4", EXPL)
judge(8, "MCP 健康檢查（設定 env 明確給 ANTHROPIC_API_KEY）", c8.d + "/health-env.txt", c8, explicit=EXPL)

# 9 主行程仍以環境變數的金鑰送模型請求（stub 收到的 x-api-key／Bearer 須與清單內某個假值相符）
keys = {r["key"] for r in c1.reqs}
hit = [n for n in NAMES if VALS[n] in keys]
check(9, bool(c1.reqs) and bool(hit), "主行程模型請求數=%d；請求金鑰與清單內哪個假值相符=%s（只列變數名）" % (len(c1.reqs), hit))

finish()
PY
