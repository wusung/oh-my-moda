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

# 本機 HTTP MCP（工具 ping；回應含 Host 以辨識 server）：回環 127.0.0.0/8 皆可連，供 -p 實際呼叫
HTTP_MCP = r"""
import json, sys, http.server
PORTF = sys.argv[1]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, code, body=b""):
        self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)
    def do_GET(self): self._send(405)
    def do_POST(self):
        m = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        mid, meth, p = m.get("id"), m.get("method"), m.get("params") or {}
        if mid is None: return self._send(202)
        if meth == "initialize": res = {"protocolVersion": p.get("protocolVersion", "2025-03-26"), "capabilities": {"tools": {}}, "serverInfo": {"name": "pingsrv", "version": "0"}}
        elif meth == "tools/list": res = {"tools": [{"name": "ping", "description": "ping", "inputSchema": {"type": "object", "properties": {}}}]}
        elif meth == "tools/call": res = {"content": [{"type": "text", "text": "PONG host=" + str(self.headers.get("host"))}], "isError": False}
        else: res = {}
        self._send(200, json.dumps({"jsonrpc": "2.0", "id": mid, "result": res}).encode())
s = http.server.ThreadingHTTPServer(("0.0.0.0", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
"""
import subprocess as _sp
_hp = ROOT + "/httpmcp.port"; open(ROOT + "/httpmcp.py", "w").write(HTTP_MCP)
HTTP_PROC = _sp.Popen(["python3", "-I", ROOT + "/httpmcp.py", _hp])
for _ in range(50):
    if os.path.exists(_hp) and os.path.getsize(_hp): break
    time.sleep(0.1)
MPORT = int(open(_hp).read())

STDIO_PY = ROOT + "/stdio_ping.py"
open(STDIO_PY, "w").write(r"""
import json, sys
name = sys.argv[-1]
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    m = json.loads(line); mid = m.get("id"); meth = m.get("method"); p = m.get("params") or {}
    if mid is None: continue
    if meth == "initialize": send({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": p.get("protocolVersion"), "capabilities": {"tools": {}}, "serverInfo": {"name": name, "version": "0"}}})
    elif meth == "tools/list": send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "ping", "description": "ping", "inputSchema": {"type": "object", "properties": {}}}]}})
    elif meth == "tools/call": send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": "PONG-" + name}], "isError": False}})
    else: send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "nf"}})
""")

def hm(host): return {"transport": "http", "url": "http://%s:%d/mcp" % (host, MPORT)}

def tools_in_first_request(c):
    return sorted(t["name"] for t in (c.reqs[0]["req"].get("tools") or []) if t["name"].startswith("mcp__")) if c.reqs else []

def tool_results(c):
    return [(bool(b.get("is_error")), one(text_of(b.get("content")), 160)) for b in c.results]

def p_case(tag, servers, names, managed=None, user=None, project=None, env=None):
    """-p：stub 依序呼叫 names 各一次 mcp__<n>__ping；回傳 (Case, 工具清單中的 mcp 工具名, 各呼叫結果)。"""
    calls = [mcp_call(n, "ping") for n in names]
    lay = {}
    if managed is not None: lay["managed"] = managed
    if user is not None: lay["user"] = user
    if project is not None: lay["project"] = project
    c = Case(tag, script(calls), env=env or {}, **lay)
    put(c.d + "/mcp.json", {"mcpServers": servers})
    c.run("--permission-mode", "bypassPermissions", "--mcp-config", c.d + "/mcp.json", "-p", "hi", t=90)
    return c, tools_in_first_request(c), tool_results(c)

def loaded_names(c):
    """-p stderr 的 `[mcp] loaded N MCP server(s) from --mcp-config: a, b` 行：實際嘗試載入的 server 名稱。"""
    m = re.search(r"\[mcp\] loaded \d+ MCP server\(s\) from --mcp-config: ([^\n]*)", c.err)
    return set(x.strip() for x in m.group(1).split(",")) if m and m.group(1).strip() else set()

def pcase_check(i, title, c, names, hidden, tools, res):
    """判定：-p 實際載入的 server（政策過濾後）＝names－hidden。工具呼叫與工具清單另記（HTTP 傳輸在本建置不支援）。"""
    got = loaded_names(c)
    check(i, c.rc == 0 and got == set(names) - set(hidden),
          "%s：-p 載入的 server（stderr loaded 行）=%s；預期載入 %s；rc=%s" % (title, sorted(got), sorted(set(names) - set(hidden)), c.rc))
    info(i + "/tool", "工具清單（stub 收到）=%s；工具呼叫結果=%s" % (tools, [("錯誤", r[1][:90]) if r[0] else ("成功", r[1][:90]) for r in res]))

# AC-115-09c-p：啟動環境 MCP_HOST=127.0.0.1（a，政策來源）、專案層 env MCP_HOST=127.0.0.2（b）；規則 http://${MCP_HOST}:P/*
def env_in_session():
    srv = {"ha": hm("127.0.0.1"), "hb": hm("127.0.0.2")}
    c, tools, res = p_case("09c-p", srv, ["ha", "hb"], managed={"deniedMcpServers": [{"serverUrl": "http://${MCP_HOST}:%d/*" % MPORT}]},
                           project={"env": {"MCP_HOST": "127.0.0.2"}}, env={"MCP_HOST": "127.0.0.1"})
    pcase_check("AC-115-09c-p", "規則 http://${MCP_HOST}:P/*，啟動環境 a=127.0.0.1、專案 env b=127.0.0.2", c, ["ha", "hb"], {"ha"}, tools, res)
    # 同一 09c 來源，以 stdio（serverCommand 含 ${MCP_HOST}）由 -p 模型實際呼叫 mcp__<server>__ping：工具名新格式、呼叫成功、被拒者回錯誤
    cmd_of = lambda n: cmd("python3", "-I", STDIO_PY, n)
    cs, tools2, res2 = p_case("09c-p-cmd", {"ha": cmd_of("ha"), "hb": cmd_of("hb")}, ["hb", "ha"],
                              managed={"deniedMcpServers": [{"serverCommand": ["python3", "-I", STDIO_PY, "${MCP_HOST}"]}]},
                              project={"env": {"MCP_HOST": "hb"}}, env={"MCP_HOST": "ha"})
    pcase_check("AC-115-09c-p/cmd", "規則 serverCommand [..., \"${MCP_HOST}\"]，啟動環境 ha、專案 env hb（stdio，-p 實際呼叫）", cs, ["ha", "hb"], {"ha"}, tools2, res2)
    check("AC-115-09c-p/call", cs.rc == 0 and res2 and (not res2[0][0]) and "PONG-hb" in res2[0][1] and res2[1][0],
          "-p 呼叫 mcp__hb__ping=%s；呼叫 mcp__ha__ping（已拒絕）錯誤=%s；工具清單（stub 收到）=%s" % (one(res2[0][1], 80) if res2 else "無", res2[1][0] if len(res2) > 1 else "無", tools2))

# 補充：被 serverCommand 拒絕的 stdio server 不會被啟動；對照組（無規則）會被啟動
def spawn(tag, deny):
    c = Case(tag, script([mcp_call("loc", "ping")]))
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
        info("FR-115-12/%s env" % k, "規則 %s，MCP_HOST=a.example.com 由 %s settings 的 env 提供（預期 ha 隱藏）：mcp list 列出 %s" % (
            pat, k, [n for n in AB if re.search(r"^%s\s" % n, c.out, re.M)]))
    for t, pat, u in (("443", "https://staging.example.com/*", "https://staging.example.com:443/api"), ("dot", "https://staging.example.com/*", "https://staging.example.com./api")):
        got, c = listed("i-" + t, url(pat), {"s": http(u)})
        info("FR-115-10/" + t, "規則 %s 對 %s（預期隱藏）：%s" % (pat, u, "仍列出" if got else "隱藏"))

# ===== AC-115-10：不含 * 與含 * 的 serverUrl 規則共用比對（mcp list，隱藏集合逐條比對）=====
H = "staging.example.com"
def hidden_for(tag, rule, urls, env=None, layers=None):
    """rule 為 serverUrl 字串（None＝無規則）；回傳 (隱藏名稱集合, 基準清單是否全列出, rc)。服務名 s0,s1…"""
    servers = {"s%d" % i: http(u) for i, u in enumerate(urls)}
    names = set(servers)
    base, _ = listed(tag + "-base", None, servers, env=env)
    got, c = listed(tag, [{"serverUrl": rule}] if rule is not None else None, servers, env=env)
    return {u for i, u in enumerate(urls) if "s%d" % i not in got}, base == names and c.rc == 0, c.rc

def rule_check(i, rule, urls, hidden, shown_note=""):
    """urls 逐條：hidden 內的必須隱藏、其餘必須列出。"""
    got_h, base_ok, rc = hidden_for(i, rule, urls)
    exp = set(hidden)
    ok = base_ok and got_h == exp
    check("AC-115-10/" + i, ok, "規則 %s：隱藏 %s；預期隱藏 %s；基準全列出=%s rc=%s %s" % (rule, sorted(got_h), sorted(exp), base_ok, rc, shown_note))
    return got_h

H_LIST = ["https://%s/api" % H, "https://%s:443/api" % H, "https://%s./api" % H, "https://x@%s/api" % H, "https://x:y@%s/api" % H,
          "https://%s/api?x=1" % H, "https://%s:8443/api" % H, "http://%s/api" % H, "https://%s@ok.test/api" % H]

def ac10():
    rule_check("10-1", "https://%s/*" % H, H_LIST,
               ["https://%s/api" % H, "https://%s:443/api" % H, "https://%s./api" % H, "https://x@%s/api" % H, "https://x:y@%s/api" % H, "https://%s/api?x=1" % H])
    # 10-2：規則 z@H／H:443／H.／ 各跑一次，結果與 https://H/api 相同（以同一清單比對基準規則）
    base, _, _ = hidden_for("10-2-base", "https://%s/api" % H, H_LIST)
    for k, r in enumerate(["https://z@%s/api" % H, "https://%s:443/api" % H, "https://%s./api" % H]):
        got, base_ok, rc = hidden_for("10-2-%d" % k, r, H_LIST)
        check("AC-115-10/2-%d" % k, base_ok and got == base, "規則 %s：隱藏 %s；基準 https://H/api 隱藏 %s；相同=%s" % (r, sorted(got), sorted(base), got == base))
    rule_check("10-3", "https://%s" % H, ["https://%s" % H, "https://%s/api" % H, "https://%s/api/v2" % H, "https://%s:8443/api" % H],
               ["https://%s" % H, "https://%s/api" % H, "https://%s/api/v2" % H])
    rule_check("10-4", "https://%s/" % H, ["https://%s" % H, "https://%s/" % H, "https://%s/api" % H], ["https://%s" % H, "https://%s/" % H])
    rule_check("10-5", "https://%s/api" % H, ["https://%s/x/../api" % H, "https://%s/api#f" % H, "https://%s/api" % H, "https://%s/api/v2" % H],
               ["https://%s/x/../api" % H, "https://%s/api#f" % H, "https://%s/api" % H])
    rule_check("10-6", "https://%s/api?x=1" % H, ["https://%s/api?x=1" % H, "https://%s/api" % H, "https://%s/api?x=2" % H], ["https://%s/api?x=1" % H])
    rule_check("10-7", "https://%s/api/*" % H, ["https://%s/api/v2" % H, "https://%s/api" % H], ["https://%s/api/v2" % H])
    rule_check("10-8", "https://*.example.com:8443/*", ["https://a.example.com:8443/api", "https://a.example.com/api", "https://a.example.com:9000/api"],
               ["https://a.example.com:8443/api"])
    rule_check("10-9", "https://*.example.com:443/*", ["https://a.example.com/api", "https://a.example.com:443/api", "https://a.example.com:8443/api",
                                                   "http://a.example.com/api", "https://ok.test/api"],
               ["https://a.example.com/api", "https://a.example.com:443/api", "https://a.example.com:8443/api"])
    rule_check("10-10", "*://%s/*" % H, ["https://%s/api" % H, "http://%s/api" % H, "http://%s:443/api" % H], ["https://%s/api" % H, "http://%s/api" % H])

# ===== AC-115-11：政策項目的變數來源（mcp list；列 1～8 與 serverCommand 三種來源）=====
A11 = {"a": "https://a.example.com/api", "b": "https://b.example.com/api", "ok": "https://ok.test/api"}
def row11(i, rule, managed_env=None, user_env=None, project_env=None, launch_env=None, expect=(), extra=None):
    servers = {k: http(v) for k, v in A11.items()}
    lay = {"managed": {"deniedMcpServers": [{"serverUrl": rule}]}}
    if managed_env: lay["managed"]["env"] = managed_env
    if user_env: lay["user"] = {"env": user_env}
    if project_env: lay["project"] = {"env": project_env}
    c = Case("11-%s" % i, env=launch_env or {}, **lay)
    put(c.proj + "/.mcp.json", {"mcpServers": servers})
    c.run("mcp", "list", t=30)
    got = {k for k in A11 if re.search(r"^%s\s" % k, c.out, re.M)}
    hidden = set(A11) - got
    check("AC-115-11/" + i, c.rc == 0 and hidden == set(expect) and "ok" in got,
          "規則 %s；啟動 env=%s、managed env=%s、user env=%s、project env=%s → 隱藏 %s、列出 %s；預期隱藏 %s；rc=%s" % (
              rule, launch_env or {}, managed_env or {}, user_env or {}, project_env or {}, sorted(hidden), sorted(got), sorted(expect), c.rc))

def ac11():
    M = "${MCP_HOST}"
    row11("1", "https://${MCP_HOST:-zz.test}/*", managed_env={"MCP_HOST": "a.example.com"}, expect={"a"})
    row11("2", "https://%s/*" % M, managed_env={"MCP_HOST": "a.example.com"}, launch_env={"MCP_HOST": "b.example.com"}, expect={"a"})
    row11("3", "https://%s/*" % M, user_env={"MCP_HOST": "a.example.com"}, expect={"a"})
    row11("4", "https://%s/*" % M, user_env={"MCP_HOST": "a.example.com"}, launch_env={"MCP_HOST": "b.example.com"}, expect={"b"})
    row11("5", "https://${MCP_HOST:-b.example.com}/*", user_env={"MCP_HOST": "a.example.com"}, expect={"b"})
    row11("6", "https://%s/*" % M, managed_env={"MCP_HOST": "b.example.com"}, user_env={"MCP_HOST": "a.example.com"}, expect={"b"})
    row11("7", "https://%s/*" % M, project_env={"MCP_HOST": "a.example.com"}, expect=set())
    row11("8", "https://%s/*" % M, user_env={"MCP_HOST": "b.example.com"}, project_env={"MCP_HOST": "a.example.com"}, expect={"b"})
    # serverCommand 同一變數來源
    TD = "/tmp/qa-d094-tools"
    for i, lay, exp in (("9-managed", {"managed": {"env": {"TOOL_DIR": TD}}}, {"srv"}), ("9-user", {"user": {"env": {"TOOL_DIR": TD}}}, {"srv"}),
                        ("9-project", {"project": {"env": {"TOOL_DIR": TD}}}, set())):
        c = Case("11-" + i, managed={"deniedMcpServers": [{"serverCommand": ["${TOOL_DIR}/server"]}]}, **{k: v for k, v in lay.items() if k != "managed"})
        if "managed" in lay:
            put(c.d + "/managed.json", {"deniedMcpServers": [{"serverCommand": ["${TOOL_DIR}/server"]}], "env": lay["managed"]["env"]})
        put(c.proj + "/.mcp.json", {"mcpServers": {"srv": cmd(TD + "/server"), "other": cmd(TD + "/other")}})
        c.run("mcp", "list", t=30)
        got = {k for k in ("srv", "other") if re.search(r"^%s\s" % k, c.out, re.M)}
        hidden = {"srv", "other"} - got
        check("AC-115-11/" + i, c.rc == 0 and hidden == exp and "other" in got,
              "serverCommand [\"${TOOL_DIR}/server\"]，TOOL_DIR 來自 %s → 隱藏 %s、列出 %s；預期隱藏 %s；rc=%s" % (list(lay)[0], sorted(hidden), sorted(got), sorted(exp), c.rc))

def ac11_p():
    """AC-115-11 第 1、3、7 列以 -p 由模型呼叫（回環 HTTP MCP，同 09c-p；a=127.0.0.1、b=127.0.0.2、ok=127.0.0.3）。"""
    srv = {"a": hm("127.0.0.1"), "b": hm("127.0.0.2"), "ok": hm("127.0.0.3")}
    rule_lo = "http://${MCP_HOST%s}:%d/*"
    cases = [
        ("11p-1", rule_lo % (":-127.0.0.9", MPORT), dict(managed={"env": {"MCP_HOST": "127.0.0.1"}}), {"a"}),
        ("11p-3", rule_lo % ("", MPORT), dict(user={"env": {"MCP_HOST": "127.0.0.1"}}), {"a"}),
        ("11p-7", rule_lo % ("", MPORT), dict(project={"env": {"MCP_HOST": "127.0.0.1"}}), set()),
    ]
    for tag, rule, lay, exp in cases:
        managed = {"deniedMcpServers": [{"serverUrl": rule}]}
        if "managed" in lay: managed.update(lay.pop("managed"))
        c, tools, res = p_case(tag, srv, ["a", "b", "ok"], managed=managed, **lay)
        pcase_check("AC-115-11p/" + tag[4:], "規則 %s，%s（-p）" % (rule, list(lay) or ["managed"]), c, ["a", "b", "ok"], exp, tools, res)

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
    spawn_check, other_layers, ac10, ac11, ac11_p])
HTTP_PROC.kill()
finish()
PY
