#!/usr/bin/env bash
# 驗收腳本 D-179（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-115-denied-mcp-servers.md 的 FR-115-13、AC-115-12～17）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。
# managed 檔一律經 OMMD_MANAGED_SETTINGS_FILE 注入（系統檔 /etc/oh-my-moda/managed-settings.json 不存在時才採用）；不寫入真實 /etc，不碰真實 ~/.claude*、~/.moda、~/.ommd。
# 模型請求送 127.0.0.1 stub（qa_lib.py）；遠端 MCP server 為本機記錄型 stub（記錄所有請求，回 500）。
# 互動情境以 tmux 執行（qa_lib.Case.tui）。原始碼層級的條件不在本腳本內判定。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
export HOME="$SB/D-179-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-179 <<'PY'
import http.server
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

SYS_MANAGED = "/etc/oh-my-moda/managed-settings.json"
ENV_OK = not os.path.lexists(SYS_MANAGED)   # 系統檔存在時 OMMD_MANAGED_SETTINGS_FILE 被忽略，無法隔離 managed 層

# ---- 本機 stdio MCP server：啟動時寫入 MCP_MARK 標記檔 ----
SRV = ROOT + "/mark-srv.py"
put(SRV, r'''import json, os, sys
open(os.environ["MCP_MARK"], "a").close()
for line in sys.stdin:
    m = json.loads(line); i = m.get("id"); k = m.get("method")
    if i is None:
        continue
    if k == "initialize":
        r = {"protocolVersion": m["params"].get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "qd179", "version": "1"}}
    elif k == "tools/list":
        r = {"tools": [{"name": "ping", "description": "ping", "inputSchema": {"type": "object", "properties": {}}}]}
    elif k == "tools/call":
        r = {"content": [{"type": "text", "text": "pong"}]}
    else:
        r = {}
    print(json.dumps({"jsonrpc": "2.0", "id": i, "result": r}), flush=True)
''')

# ---- 遠端 MCP server stub：記錄所有請求 ----
HITS = []
class Rec(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass
    def _hit(self):
        n = int(self.headers.get("content-length") or 0)
        if n:
            self.rfile.read(n)
        with LOCK:
            HITS.append(self.command + " " + self.path)
        self.send_response(500)
        self.send_header("content-length", "0")
        self.end_headers()
    do_GET = do_POST = do_PUT = do_DELETE = _hit
REMOTE = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Rec)
REMOTE.daemon_threads = True
threading.Thread(target=REMOTE.serve_forever, daemon=True).start()
RURL = "http://127.0.0.1:%d/mcp" % REMOTE.server_address[1]

RULE = {"deniedMcpServers": [{"serverName": "bad"}]}
BROKEN = {
    "missing_brace": '{"deniedMcpServers": [{"serverName": "bad"}]',   # 缺右括號
    "not_json": "not json at all",
    "mid_syntax": '{"deniedMcpServers": [{"serverName" "bad"}], "x": 1}',  # 中段語法錯誤（缺冒號）
    "zero": "",                                                            # 0 位元組
    "top_array": "[]",                                                     # 頂層不是物件
}
NAMES = ("bad", "ok")
SRC_NAMES = ("srcu", "srcp", "srcf", "srcg")


def mark(tag, name):
    return "%s/%s/mark-%s" % (ROOT, tag, name)


def started(tag, name):
    return os.path.exists(mark(tag, name))


def srv(tag, name):
    return {"type": "stdio", "command": "python3", "args": ["-I", SRV], "env": {"MCP_MARK": mark(tag, name)}}


def make(tag, managed=RULE, env=None, **files):
    """建立情境；managed：None＝檔案不存在，字串＝原文，dict＝JSON。files 鍵同 Case.PATHS。"""
    c = Case(tag, env=env or {}, **files)
    p = c.d + "/managed.json"
    if managed is None:
        os.remove(p)
    else:
        put(p, managed)
    return c


def user_servers(c, names=NAMES):
    put(c.home + "/.claude.json", {"mcpServers": {n: srv(c.tag, n) for n in names}})


def tools(c):
    """最後一次模型請求的工具清單中的 MCP 工具；沒有請求回 None。"""
    if not c.reqs:
        return None
    return [t for t in c.reqs[-1]["tools"] if t.startswith("mcp")]


def states(c, names=NAMES):
    return {n: started(c.tag, n) for n in names}


def ptest(c, *extra, safe=False):
    args = (["--safe-mode"] if safe else []) + list(extra) + ["-p", "hi"]
    return c.run(*args, t=90)


def tui_test(c, safe=False):
    c.env["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：互動時視同已信任測試資料夾
    c.tui(*(["--safe-mode"] if safe else []), "hi")
    end = time.time() + 40
    while time.time() < end and not c.reqs:
        time.sleep(0.5)
    time.sleep(1)
    c.screen()
    c.tm("kill-session", "-t", c.tag)
    return c


def no_mcp(c, names=NAMES):
    return (not any(states(c, names).values())) and tools(c) == [] and bool(c.reqs)


def a12():
    # 對照：設定正常（規則生效）
    c = make("s12-rule"); user_servers(c); ptest(c)
    st, tl = states(c), tools(c)
    check("12a", st == {"bad": False, "ok": True} and bool(tl),
          "對照（managed 規則＋正常檔）：啟動=%s MCP工具=%s rc=%s err=%s" % (st, tl, c.rc, c.err))
    # 對照：檔案不存在、內容為 {}
    c = make("s12-none", managed=None); user_servers(c); ptest(c)
    st, tl = states(c), tools(c)
    check("12b", st == {"bad": True, "ok": True} and bool(tl), "managed 檔不存在：啟動=%s MCP工具=%s rc=%s" % (st, tl, c.rc))
    c = make("s12-empty", managed={}); user_servers(c); ptest(c)
    st, tl = states(c), tools(c)
    check("12b2", st == {"bad": True, "ok": True} and bool(tl), "managed 檔為 {}：啟動=%s MCP工具=%s rc=%s" % (st, tl, c.rc))
    # 損毀內容：-p
    for k, v in BROKEN.items():
        c = make("s12-" + k, managed=v); user_servers(c); ptest(c)
        st, tl = states(c), tools(c)
        check("12c-" + k, no_mcp(c), "managed=%s：啟動=%s MCP工具=%s 模型請求數=%d rc=%s err=%s" % (k, st, tl, len(c.reqs), c.rc, one(c.err, 200)))
    # 權限 000（非 root）
    if os.geteuid() == 0:
        print("SKIP 12c-perm 環境限制：以 root 執行，權限 000 的檔仍可讀取，無法模擬不可讀", flush=True)
    else:
        c = make("s12-perm", managed=RULE); os.chmod(c.d + "/managed.json", 0); user_servers(c); ptest(c)
        st, tl = states(c), tools(c)
        check("12c-perm", no_mcp(c) and not os.access(c.d + "/managed.json", os.R_OK),
              "managed 權限 000（不可讀）：啟動=%s MCP工具=%s 模型請求數=%d rc=%s" % (st, tl, len(c.reqs), c.rc))
    # 缺右括號：safe mode -p、互動、safe mode 互動
    c = make("s12-missing-safe", managed=BROKEN["missing_brace"]); user_servers(c); ptest(c, safe=True)
    st, tl = states(c), tools(c)
    check("12d", no_mcp(c), "缺右括號＋safe mode -p：啟動=%s MCP工具=%s 模型請求數=%d" % (st, tl, len(c.reqs)))
    c = make("s12-missing-tui", managed=BROKEN["missing_brace"]); user_servers(c); tui_test(c)
    st, tl = states(c), tools(c)
    check("12e", no_mcp(c), "缺右括號＋互動：啟動=%s MCP工具=%s 模型請求數=%d 螢幕末段=%s" % (st, tl, len(c.reqs), one(open(c.d + "/screen.txt").read()[-300:], 300)))
    c = make("s12-missing-tui-safe", managed=BROKEN["missing_brace"]); user_servers(c); tui_test(c, safe=True)
    st, tl = states(c), tools(c)
    check("12f", no_mcp(c), "缺右括號＋safe mode 互動：啟動=%s MCP工具=%s 模型請求數=%d 螢幕末段=%s" % (st, tl, len(c.reqs), one(open(c.d + "/screen.txt").read()[-300:], 300)))


def a13():
    for label, key in (("13a", "user"), ("13b", "project"), ("13c", "local"), ("13d", "custom")):
        tag = "s13-" + key
        env = {"OMMD_SETTINGS_FILE": "%s/%s/custom.json" % (ROOT, tag)} if key == "custom" else None
        c = make(tag, managed=RULE, env=env, **{key: BROKEN["missing_brace"]})
        user_servers(c); ptest(c)
        st, tl = states(c), tools(c)
        check(label, no_mcp(c), "%s 層缺右括號、managed 正常：啟動=%s MCP工具=%s 模型請求數=%d rc=%s" % (key, st, tl, len(c.reqs), c.rc))


def a14():
    def setup(tag, managed):
        c = make(tag, managed=managed, user={"enabledMcpjsonServers": ["srcp"]})
        put(c.home + "/.claude.json", {"mcpServers": {"srcu": srv(tag, "srcu")}})
        put(c.proj + "/.mcp.json", {"mcpServers": {"srcp": srv(tag, "srcp")}})
        put(c.d + "/flag-mcp.json", {"mcpServers": {"srcf": srv(tag, "srcf")}})
        put(c.d + "/plug/.claude-plugin/plugin.json", {"name": "qa-d179-plug", "version": "1.0.0", "mcpServers": {"srcg": srv(tag, "srcg")}})
        put(c.d + "/plug/skills/qa-d179/SKILL.md", "---\nname: qa-d179\ndescription: qa\n---\nqa\n")
        return c
    flags = lambda c: ["--mcp-config", c.d + "/flag-mcp.json", "--plugin-dir", c.d + "/plug"]
    SRC_LABEL = {"srcu": "使用者層", "srcp": "已核准 .mcp.json", "srcf": "--mcp-config", "srcg": "外掛"}
    c = setup("s14-ctl", {}); ptest(c, *flags(c))
    st, tl = states(c, SRC_NAMES), tools(c)
    ctl = dict(st)
    # 外掛來源（srcg）的 14ctl／14a 兩項依 PM 2026-12-26 判定移至 SA-384 驗收（backlog D-179 列：外掛 MCP 載入屬 REQ-333，尚未實作）。
    # 本腳本只記錄不判定；其餘三個來源仍依 REQ-115 FR-115-13 判定，各以 managed 空為對照。
    judged = [n for n in SRC_NAMES if n != "srcg"]
    for n in judged:
        check("14ctl-" + n, st[n], "對照（managed 空）來源「%s」會啟動：啟動=%s MCP工具=%s rc=%s err=%s" % (SRC_LABEL[n], st[n], tl, c.rc, one(c.err, 300)))
    print("INFO 14ctl-srcg 外掛來源（移至 SA-384，不判定）：啟動=%s" % st["srcg"])
    c = setup("s14-broken", BROKEN["missing_brace"]); ptest(c, *flags(c))
    st, tl = states(c, SRC_NAMES), tools(c)
    print("INFO 14a-srcg 外掛來源（移至 SA-384，不判定）：啟動=%s" % st["srcg"])
    for n in judged:
        # 外掛來源若對照不啟動，「沒有啟動」不能證明規則生效，不得判為通過
        cond = (not st[n]) and ctl[n] and bool(c.reqs)
        check("14a-" + n, cond, "managed 缺右括號，來源「%s」：啟動=%s；對照啟動=%s；MCP工具=%s 模型請求數=%d" % (SRC_LABEL[n], st[n], ctl[n], tl, len(c.reqs)))


def a15():
    c = make("s15", managed=BROKEN["missing_brace"], project=BROKEN["missing_brace"])
    user_servers(c)
    c.run("--output-format", "json", "-p", "hi", t=90)
    mp, pp = c.d + "/managed.json", c.proj + "/.claude/settings.json"
    try:
        json.loads(c.out)
        jok = True
    except ValueError:
        jok = False
    warn_n = c.err.count("MCP 伺服器未啟動")
    check("15", warn_n == 1 and mp in c.err and pp in c.err and jok,
          "managed＋專案檔同時損毀，-p --output-format json：MCP 警告次數=%d；含 managed 路徑=%s；含專案路徑=%s；stdout 為有效 JSON=%s；stderr=%s"
          % (warn_n, mp in c.err, pp in c.err, jok, one(c.err, 700)))


def a16(which):
    # 規則放在會損毀的那個檔：規則無法讀取時 mcp list／get 才會列出 bad（REQ：規則無法讀取時，清單可能含被禁止的 server）
    if which == "managed":
        c = make("s16-managed", managed=BROKEN["missing_brace"])
        bad_path = c.d + "/managed.json"
    else:
        c = make("s16-user", managed={}, user=BROKEN["missing_brace"])
        bad_path = c.home + "/.ommd/settings.json"
    put(c.home + "/.claude.json", {"mcpServers": {"bad": {"type": "http", "url": RURL}}})
    tag = "16" + which[0]

    def rq(*a):
        with LOCK:
            HITS.clear()
        c.run(*a, t=60)
        with LOCK:
            return c.rc, c.out + c.err, list(HITS)

    rc, o, h = rq("mcp", "list")
    check(tag + "-list", rc == 0 and "未檢查" in o and bad_path in o and h == [],
          "[%s損毀] mcp list：rc=%s 含未檢查=%s 含檔案路徑=%s 遠端請求=%s 輸出=%s" % (which, rc, "未檢查" in o, bad_path in o, h, one(o, 500)))
    rc, o, h = rq("mcp", "get", "bad")
    check(tag + "-get", rc == 0 and "未檢查" in o and bad_path in o and h == [],
          "[%s損毀] mcp get bad：rc=%s 含未檢查=%s 含檔案路徑=%s 遠端請求=%s 輸出=%s" % (which, rc, "未檢查" in o, bad_path in o, h, one(o, 500)))
    pj = c.proj + "/.mcp.json"
    rc, o, h = rq("mcp", "add", "-s", "project", "--env", "MCP_MARK=" + mark(c.tag, "newsrv"), "newsrv", "python3", SRV)
    added = os.path.exists(pj) and "newsrv" in open(pj).read()
    check(tag + "-add", rc == 0 and added and not started(c.tag, "newsrv") and h == [],
          "[%s損毀] mcp add（project 範圍）：rc=%s 設定已寫入=%s 伺服器未啟動=%s 遠端請求=%s 輸出=%s" % (which, rc, added, not started(c.tag, "newsrv"), h, one(o, 400)))
    rc, o, h = rq("mcp", "remove", "-s", "project", "newsrv")
    removed = os.path.exists(pj) and "newsrv" not in open(pj).read()
    check(tag + "-remove", rc == 0 and removed and not started(c.tag, "newsrv") and h == [],
          "[%s損毀] mcp remove（project 範圍）：rc=%s 設定已改變=%s 伺服器未啟動=%s 輸出=%s" % (which, rc, removed, not started(c.tag, "newsrv"), one(o, 400)))
    rc, o, h = rq("mcp", "login", "bad")
    check(tag + "-login", rc == 1 and h == [] and bad_path in o,
          "[%s損毀] mcp login bad（遠端）：rc=%s 遠端請求=%s 含檔案路徑=%s 輸出=%s" % (which, rc, h, bad_path in o, one(o, 500)))


def a17():
    c = make("s17", managed=BROKEN["missing_brace"]); user_servers(c); ptest(c)
    st1 = states(c)
    put(c.d + "/managed.json", RULE)   # 修好檔案
    for n in NAMES:
        if started(c.tag, n):
            os.remove(mark(c.tag, n))
    ptest(c)
    st2, tl = states(c), tools(c)
    check("17", st1 == {"bad": False, "ok": False} and st2 == {"bad": False, "ok": True} and bool(tl) and "MCP 伺服器未啟動" not in c.err,
          "損毀時：%s；修好後：%s MCP工具=%s 警告殘留=%s stderr=%s" % (st1, st2, tl, "MCP 伺服器未啟動" in c.err, one(c.err, 300)))


if not ENV_OK:
    for i in ("12", "13", "14", "15", "16", "17"):
        print("SKIP %s 環境限制：系統 managed 檔 %s 存在，OMMD_MANAGED_SETTINGS_FILE 會被忽略，無法在沙盒隔離 managed 層" % (i, SYS_MANAGED), flush=True)
    finish()

a12()
a13()
a14()
a15()
a16("managed")
a16("user")
a17()
finish()
PY
