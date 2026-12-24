#!/usr/bin/env bash
# 驗收腳本 D-094（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-115-denied-mcp-servers.md，AC-115-06～09）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# mcp list 只讀設定、不連線；-p 情境的模型是 127.0.0.1 stub，被拒絕的 server 是沙盒內的 stdio 腳本（被啟動就留標記檔）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-094-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-094 <<'PY'
import sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *

def http(u): return {"transport": "http", "url": u}
def cmd(*a, **env): return dict({"command": a[0], "args": list(a[1:])}, **({"env": env} if env else {}))

def listed(tag, rules, servers, env=None, project=None):
    """回傳 (mcp list 列出的 server 集合, Case)。servers 可為 callable（需要假 HOME 路徑時）。"""
    c = Case(tag, env=env, managed={"deniedMcpServers": rules} if rules is not None else {}, **({"project": project} if project else {}))
    s = servers(c) if callable(servers) else servers
    put(c.proj + "/.mcp.json", {"mcpServers": s})
    c.run("mcp", "list", t=30)
    return {n for n in s if re.search(r"^%s\s" % re.escape(n), c.out, re.M)}, c

def expect(i, title, tag, rules, servers, hidden, **kw):
    base, _ = listed(tag + "-base", None, servers, **kw)
    got, c = listed(tag, rules, servers, **kw)
    names = set(servers(c) if callable(servers) else servers)
    check(i, base == names and c.rc == 0 and got == names - set(hidden),
          "%s：隱藏 %s、仍列出 %s（預期隱藏 %s；無規則時列出 %d/%d）rc=%s%s" % (title, sorted(names - got), sorted(got), sorted(hidden), len(base), len(names), c.rc, "" if c.rc == 0 else " " + c.err))

# AC-115-06 形狀錯誤：mcp list 與 -p 都要報錯，訊息含設定檔路徑與索引
def shape(n, rules):
    a, c = listed("06-%s-list" % n, rules, {"x": http("https://h.example.invalid/mcp")})
    p = Case("06-%s-p" % n, managed={"deniedMcpServers": rules}).run("-p", "hi")
    r = []
    for w, k in (("mcp list", c), ("-p", p)):
        o = k.out + k.err
        r.append((w, k.rc != 0, k.d + "/managed.json" in o, "deniedMcpServers[0]" in o, one(o.replace(ROOT, "<ROOT>"), 200)))
    keys = all(x in (c.out + c.err) for x in ("serverName", "serverUrl", "serverCommand")) if n in ("a", "b", "e") else True   # 列舉可用鍵的訊息須含三者
    check("AC-115-06" + n, all(x[1] and x[2] and x[3] for x in r) and not p.reqs and keys,
          "%s → %s；-p 送出模型請求 %d" % (json.dumps(rules), "；".join("%s 報錯=%s 含路徑=%s 含索引=%s「%s」" % x for x in r), len(p.reqs)))

def shape_ok():
    a, c = listed("06f-list", [{"serverCommand": ["node", "server.js"]}], {"x": http("https://h.example.invalid/mcp"), "n": cmd("node", "server.js")})
    p = Case("06f-p", managed={"deniedMcpServers": [{"serverCommand": ["node", "server.js"]}]}).run("-p", "hi")
    check("AC-115-06f", c.rc == 0 and a == {"x"} and p.rc == 0 and "STUB-DONE" in p.out, "[{serverCommand:[node,server.js]}] 正常載入：mcp list rc=%s 列出 %s；-p rc=%s「%s」" % (c.rc, sorted(a), p.rc, one(p.out)))

U = {"a": http("https://a.untrusted.example.com/mcp"), "a8443": http("https://a.untrusted.example.com:8443/mcp"), "evil": http("https://untrusted.example.com.evil.com/mcp")}
S = {"st": http("https://staging.example.com/api"), "st8443": http("https://staging.example.com:8443/api")}
FS = ("npx", "-y", "@modelcontextprotocol/server-filesystem", ".")
C = {"same": cmd(*FS), "no-y": cmd(FS[0], *FS[2:]), "extra": cmd(*FS, "--flag"), "diffenv": cmd(*FS, FOO="1")}
AB = {"ha": http("https://a.example.com/api"), "hb": http("https://b.example.com/api")}
url = lambda u: [{"serverUrl": u}]

# 政策值不受專案層 env 影響：同一行程（-p）內由模型呼叫 mcp list_servers 再確認一次
def env_in_session():
    c = Case("09c-p", script([("mcp", {"operation": "list_servers"})]), env={"MCP_HOST": "a.example.com"}, managed={"deniedMcpServers": url("https://${MCP_HOST}/*")}, project={"env": {"MCP_HOST": "b.example.com"}})
    put(c.d + "/mcp.json", {"mcpServers": AB})
    c.run("--permission-mode", "bypassPermissions", "--mcp-config", c.d + "/mcp.json", "-p", "hi")
    o = text_of(c.results)
    info("AC-115-09c-p", "未判定（測試工具限制）：v0.11.0 起 mcp 工具已改為 mcp__<server>__<tool>，stub 無法呼叫 list_servers；-p 路徑不計入 PASS／FAIL，以 mcp list 的 AC-115-09c 為準。模型回覆：「%s」" % one(o))

# 補充：被 serverCommand 拒絕的 stdio server 不會被啟動；對照組（無規則）會被啟動
def spawn(tag, deny):
    c = Case(tag, script([("mcp", {"operation": "list_servers"}), ("mcp", {"operation": "call_tool", "server_name": "loc", "tool_name": "t", "arguments": {}})]))
    put(c.d + "/srv.sh", "#!/bin/sh\necho started >> %s/started\nexec sleep 3\n" % c.d)
    os.chmod(c.d + "/srv.sh", 0o755)
    put(c.d + "/mcp.json", {"mcpServers": {"loc": {"command": c.d + "/srv.sh", "args": ["x"]}}})
    if deny: put(c.d + "/managed.json", {"deniedMcpServers": [{"serverCommand": [c.d + "/srv.sh", "x"]}]})
    c.run("--permission-mode", "bypassPermissions", "--mcp-config", c.d + "/mcp.json", "-p", "hi", t=50)
    return os.path.exists(c.d + "/started"), one(text_of(c.results), 250)

def spawn_check():
    (d, do), (n, no) = par([lambda: spawn("x1-deny", True), lambda: spawn("x1-ctl", False)])
    check("補1", not d and n, "被 serverCommand 拒絕的 server 是否被啟動=%s；無規則對照=%s；拒絕時模型收到「%s」" % (d, n, do))

# 只記錄：其他設定層的錯誤訊息；政策變數由 managed／user 設定的 env 提供（FR-115-12，不在 AC 內）
def other_layers():
    # AC-115-06：使用者層兩個候選檔（claude_user、user）與專案層各測一次；訊息含該檔完整路徑、索引、三鍵；拿掉項目後正常載入
    for k, lab in (("user", "使用者層 ~/.ommd/settings.json"), ("claude_user", "使用者層 ~/.claude/settings.json"), ("project", "專案層 .claude/settings.json")):
        f = Case.PATHS[k]
        c = Case("06-" + k, **{k: {"deniedMcpServers": ["name:example"]}}).run("mcp", "list")
        o = c.out + c.err
        p = Case("06-%s-ctl" % k, **{k: {"deniedMcpServers": []}})
        put(p.proj + "/.mcp.json", {"mcpServers": {"x": http("https://h.example.invalid/mcp")}})
        p.run("mcp", "list", t=30)
        path_ok, idx_ok = c.d + "/" + f in o, "deniedMcpServers[0]" in o
        keys_ok = all(x in o for x in ("serverName", "serverUrl", "serverCommand"))
        ctl_ok = p.rc == 0 and bool(re.search(r"^x\s", p.out, re.M))
        check("AC-115-06/" + k, c.rc != 0 and path_ok and idx_ok and keys_ok and ctl_ok,
              "%s：報錯 rc=%s 含完整路徑=%s 含索引=%s 列出三鍵=%s；拿掉項目後正常載入 rc=%s 列出 x=%s「%s」" % (
                  lab, c.rc, path_ok, idx_ok, keys_ok, p.rc, ctl_ok, one(o.replace(ROOT, "<ROOT>"), 200)))
    env = {"env": {"MCP_HOST": "a.example.com"}}
    for k, pat in (("managed", "https://${MCP_HOST:-zz.example.com}/*"), ("user", "https://${MCP_HOST}/*")):
        deny = {"deniedMcpServers": url(pat)}
        lay = {"managed": dict(deny, **env)} if k == "managed" else {"managed": deny, "user": env}
        c = Case("i-env-" + k, **lay)
        put(c.proj + "/.mcp.json", {"mcpServers": AB})
        c.run("mcp", "list")
        p = Case("i-envp-" + k, script([("mcp", {"operation": "list_servers"})]), **lay)
        put(p.d + "/mcp.json", {"mcpServers": AB})
        p.run("--permission-mode", "bypassPermissions", "--mcp-config", p.d + "/mcp.json", "-p", "hi")
        info("FR-115-12/%s env" % k, "規則 %s，MCP_HOST=a.example.com 由 %s settings 的 env 提供（預期 ha 隱藏）：mcp list 列出 %s；-p list_servers 列出 %s" % (
            pat, k, [n for n in AB if re.search(r"^%s\s" % n, c.out, re.M)], re.findall(r'"name":"(\w+)"', text_of(p.results))))
    for t, pat, u in (("443", "https://staging.example.com/*", "https://staging.example.com:443/api"), ("dot", "https://staging.example.com/*", "https://staging.example.com./api")):
        got, c = listed("i-" + t, url(pat), {"s": http(u)})
        info("FR-115-10/" + t, "規則 %s 對 %s（預期隱藏）：%s" % (pat, u, "仍列出" if got else "隱藏"))

par([lambda n=n, r=r: shape(n, r) for n, r in [("a", ["name:example"]), ("b", [{"foo": "x"}]), ("c", [{"serverCommand": []}]), ("d", [{"serverCommand": "npx"}]), ("e", [{"serverName": "a", "serverUrl": "https://h/mcp"}])]] + [
    shape_ok,
    lambda: expect("AC-115-07a", "https://*.untrusted.example.com/*", "07a", url("https://*.untrusted.example.com/*"), U, ["a", "a8443"]),
    lambda: expect("AC-115-07b", "https://staging.example.com/*", "07b", url("https://staging.example.com/*"), S, ["st"]),
    lambda: expect("AC-115-07c", "*://staging.example.com:*/*", "07c", url("*://staging.example.com:*/*"), S, ["st", "st8443"]),
    lambda: expect("AC-115-07d", "https://Staging.Example.com/*（host 大小寫）", "07d", url("https://Staging.Example.com/*"), S, ["st"]),
    lambda: expect("AC-115-08", "serverCommand 精確比對，env 不比對", "08", [{"serverCommand": list(FS)}], C, ["same", "diffenv"]),
    lambda: expect("AC-115-09a", "serverCommand [\"${HOME}/bin/server\"]", "09a", [{"serverCommand": ["${HOME}/bin/server"]}],
                   lambda c: {"A": cmd("${HOME}/bin/server"), "B": cmd(c.home + "/bin/server"), "other": cmd(c.home + "/bin/other")}, ["A", "B"]),
    lambda: expect("AC-115-09b", "https://${MCP_HOST:-blocked.example.com}/*，MCP_HOST 未設", "09b", url("https://${MCP_HOST:-blocked.example.com}/*"),
                   {"blk": http("https://blocked.example.com/api"), "ok": http("https://ok.example.com/api")}, ["blk"]),
    lambda: expect("AC-115-09c", "啟動環境 MCP_HOST=a、專案 env MCP_HOST=b", "09c", url("https://${MCP_HOST:-blocked.example.com}/*"), AB, ["ha"],
                   env={"MCP_HOST": "a.example.com"}, project={"env": {"MCP_HOST": "b.example.com"}}),
    env_in_session,
    lambda: expect("AC-115-09d", "serverName \"${X}\"（X=real）只比對字面值", "09d", [{"serverName": "${X}"}], {"${X}": http("https://l.example.com/m"), "real": http("https://r.example.com/m")}, ["${X}"], env={"X": "real"}),
    spawn_check, other_layers])
finish()
PY
