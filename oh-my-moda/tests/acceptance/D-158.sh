#!/usr/bin/env bash
# 驗收腳本 D-158（REQ：無；條件見 handoff/D-158-swe-20262763.md 需求段、handoff/D-158-recheck-qa.md）。
# 條件 1：舊檔 ~/.claude/mcp.json 同名條目不擋 `ommd mcp add -s user <名>`，只寫新檔、不動舊檔，之後以新檔為準。
# 條件 2：無 `type` 且有 `command` 的 user／local 條目視為 stdio，健康檢查「可達」。
# 條件 3：WSL 判斷不分大小寫（無 WSL 實機，⏭；pm 已接受原始碼證據）。
# 2027-01-01：改用 qa_lib.py（隔離 HOME、127.0.0.1 stub），不再經 moda_env.py。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-158 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import hashlib

# 假 MCP stdio 伺服器：argv[1]=標記檔（啟動即寫入引數），argv[2]=工具名
SRV = ROOT + "/mcp-server.py"
put(SRV, r'''import json, sys
with open(sys.argv[1], "a") as f:
    f.write(" ".join(sys.argv[2:]) + "\n")
for line in sys.stdin:
    try:
        m = json.loads(line)
    except Exception:
        continue
    mid, method = m.get("id"), m.get("method")
    if mid is None:
        continue
    if method == "initialize":
        r = {"protocolVersion": "2024-11-05", "capabilities": {"tools": {}}, "serverInfo": {"name": "qa", "version": "1"}}
    elif method == "tools/list":
        r = {"tools": [{"name": sys.argv[2], "description": "qa", "inputSchema": {"type": "object"}}]}
    else:
        r = {}
    print(json.dumps({"jsonrpc": "2.0", "id": mid, "result": r}), flush=True)
''')


def server(c, which):
    """回傳 (command, args)：舊檔用 sh 包裝、新檔直接用 python3，command 與 args 都不同。"""
    mark = "%s/%s.mark" % (c.d, which)
    if which == "old":
        return "/bin/sh", ["-c", "exec python3 %s %s tool_old --old-arg" % (shlex.quote(SRV), shlex.quote(mark))]
    return "python3", [SRV, mark, "tool_new", "--new-arg"]


def omm(c, *a, cwd=None):
    p = subprocess.run(["timeout", "60", BIN, *a], cwd=cwd or c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    return p.returncode, p.stdout.decode("utf-8", "replace")


def marks(c):
    return {w: os.path.exists("%s/%s.mark" % (c.d, w)) for w in ("old", "new")}


def reset(c):
    for w in ("old", "new"):
        if os.path.exists("%s/%s.mark" % (c.d, w)):
            os.remove("%s/%s.mark" % (c.d, w))


def sha(p):
    return hashlib.sha256(open(p, "rb").read()).hexdigest()


def row(out, name):
    return " | ".join(l.strip() for l in out.split("\n") if name in l)


def session(c):
    """-p 啟動一次，回傳 (rc, 第一個請求的工具名中含 mcp 的項目)。"""
    n = len(c.reqs)
    reset(c)
    c.run("-p", "go")
    tools = [t for t in (c.reqs[n]["tools"] if len(c.reqs) > n else []) if "mcp" in t]
    return c.rc, tools


def cond1(add):
    tag = "c1new" if add else "c1old"
    c = Case(tag)
    oc, oa = server(c, "old")
    old = c.home + "/.claude/mcp.json"
    put(old, {"mcpServers": {"dup": {"command": oc, "args": oa}}})
    before = sha(old)
    if add:
        nc, na = server(c, "new")
        rc, out = omm(c, "mcp", "add", "-s", "user", "dup", "--", nc, *na)
        newf = c.home + "/.claude.json"
        ent = json.load(open(newf))["mcpServers"]["dup"] if os.path.exists(newf) else {}
        check("1-add", rc == 0 and "只寫入新位置，舊檔不動" in out and "已新增（scope=user" in out and sha(old) == before and ent.get("command") == nc and ent.get("args") == na,
              "舊檔同名下第一次 add：rc=%s 舊檔不變=%s 新檔 command=%s args 末項=%s；輸出=%s" % (rc, sha(old) == before, ent.get("command"), ent.get("args", [None])[-1], one(out, 400)))
    reset(c)
    rc_g, got = omm(c, "mcp", "get", "dup")
    info("get-%s" % tag, "rc=%s %s" % (rc_g, one(got, 600)))
    m_get = marks(c)
    reset(c)
    rc_l, lst = omm(c, "mcp", "list")
    info("list-%s" % tag, "rc=%s %s" % (rc_l, one(lst, 600)))
    m_list = marks(c)
    rc_s, tools = session(c)
    m_s = marks(c)
    if add:
        check("1-get", rc_g == 0 and "--new-arg" in got and "--old-arg" not in got and "python3" in got, "get 顯示新檔內容：含 --new-arg=%s、含 --old-arg=%s；健康檢查啟動=%s" % ("--new-arg" in got, "--old-arg" in got, m_get))
        # list 只有命令欄、沒有引數：新檔命令 python3、舊檔命令 /bin/sh；並看健康檢查實際啟動哪一個
        ln = row(lst, "dup")
        check("1-list", rc_l == 0 and "python3" in ln and "/bin/sh" not in ln and "來源：舊檔" not in ln and m_list == {"old": False, "new": True}, "list 列：%s；健康檢查啟動=%s" % (ln, m_list))
        check("1-session", rc_s == 0 and m_s == {"old": False, "new": True} and any("tool_new" in t for t in tools) and not any("tool_old" in t for t in tools),
              "-p 啟動：標記 舊=%s 新=%s；模型工具=%s rc=%s" % (m_s["old"], m_s["new"], tools, rc_s))
    else:
        info("1-對照", "不執行 add、只有舊檔：get 含 --old-arg=%s；list 列=%s；get 啟動=%s list 啟動=%s；-p 啟動 舊=%s、模型工具=%s rc=%s；舊檔不變=%s、新檔存在=%s"
             % ("--old-arg" in got, row(lst, "dup"), m_get, m_list, m_s["old"], tools, rc_s, sha(old) == before, os.path.exists(c.home + "/.claude.json")))
        check("1-對照-舊檔仍讀取", "--old-arg" in got and m_s["old"] and not m_s["new"], "對照組只有舊檔時，get 顯示舊內容且 -p 啟動舊伺服器（證明 1-session 的「舊沒啟動」有判別力）")


def local_entry(c, cwd, command, args):
    """直接寫入 local 範圍條目（不經 add，不含 type）。位置由 `mcp add -s local` 實測：~/.ommd.json 的 projects.<目錄>.mcpServers。"""
    f = c.home + "/.ommd.json"
    put(f, {"projects": {os.path.realpath(cwd): {"mcpServers": {"notype": {"command": command, "args": args}}}}})
    return f


def cond2(scope, reachable, repo):
    tag = "c2-%s-%s-%s" % (scope, "ok" if reachable else "bad", "git" if repo else "dir")
    c = Case(tag)
    if repo:
        subprocess.run(["git", "init", "-q", c.proj], env=c.env, check=True)
    nc, na = server(c, "new")
    if not reachable:
        nc, na = c.d + "/no-such-program", ["--x"]
    if scope == "local":
        f = local_entry(c, c.proj, nc, na)
    else:
        f = c.home + "/.claude.json"
        put(f, {"mcpServers": {"notype": {"command": nc, "args": na}}})
    rc_l, lst = omm(c, "mcp", "list")
    rc_g, got = omm(c, "mcp", "get", "notype")
    notype = '"type"' not in open(f).read()
    ln = row(lst, "notype")
    base = rc_l == 0 and rc_g == 0 and notype and scope in ln and "stdio" in ln and "傳輸：stdio" in got
    label = "%s 範圍%s，%s" % (scope, "（git repo 內）" if repo else "", "假伺服器" if reachable else "command 指向不存在的程式")
    if reachable:
        rc_s, tools = session(c)
        check("2-" + tag[3:], base and "健康檢查：可達" in got and marks(c)["new"] and any("tool_new" in t for t in tools),
              "%s：list=%s；get 傳輸 stdio=%s、可達=%s；檔內無 type=%s；-p 啟動=%s 工具=%s" % (label, ln, "傳輸：stdio" in got, "健康檢查：可達" in got, notype, marks(c)["new"], tools))
    else:
        check("2-" + tag[3:], base and "健康檢查：可達" not in got and "可達" in got,
              "%s：list=%s；get=%s；檔內無 type=%s" % (label, ln, one([l for l in got.split("\n") if "健康檢查" in l or "傳輸" in l], 250), notype))


par([lambda: cond1(True), lambda: cond1(False), lambda: cond2("local", True, False), lambda: cond2("local", False, False),
     lambda: cond2("local", True, True), lambda: cond2("local", False, True), lambda: cond2("user", True, False), lambda: cond2("user", False, False)], 4)
print("SKIP 3 WSL 判斷不分大小寫：無 WSL 實機；原始碼證據（pm 已接受）")
finish()
PY
