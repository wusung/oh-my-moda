#!/usr/bin/env bash
# 驗收腳本 SA-086（REQ：docs/requirements/sa/REQ-066-mcp-subcommand.md，AC-066-01～06）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 15 秒。
# 2026-12-23 改寫：舊版 AC-066-04 用改寫前的條文（websocket 要成功），05 只比對輸出含「URL」等字樣，06 只看訊息，沒有驗核准狀態與下次啟動。
#   改為：設定檔與本機監聽埠判定；login 以 127.0.0.1 授權 stub 走完整流程；06 以 tmux 實際重新啟動。每個情境有自己的假 HOME。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-086 <<'PY'
import json, socket, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
def servers(c):
    """目前專案看得到的伺服器設定：./.mcp.json、~/.ommd.json 專案區（D-053 起的 local）、~/.claude/mcp.json。"""
    out = {}
    for p in (c.home + "/.claude/mcp.json", c.home + "/.ommd.json", c.proj + "/.mcp.json"):
        try: d = json.load(open(p))
        except OSError: continue
        out.update(d.get("mcpServers") or {})
        out.update(((d.get("projects") or {}).get(os.path.realpath(c.proj)) or {}).get("mcpServers") or {})
    return out
kind = lambda s: s.get("transport") or s.get("type")
row = lambda c, n: next((l for l in c.out.splitlines() if l.startswith(n + " ")), "")
msg = lambda c: one(c.out + " " + c.err, 220)

def ac1():
    c = Case("a1"); c.run("mcp", "add", "test-stdio", "--", "node", "-v"); r = c.rc; m = msg(c)
    c.run("mcp", "list"); s = servers(c).get("test-stdio", {})
    check("1", r == 0 and c.rc == 0 and row(c, "test-stdio") and s.get("command") == "node" and s.get("args") == ["-v"],
          "add rc=%s「%s」；list rc=%s 列「%s」；設定 command=%s args=%s" % (r, m, c.rc, one(row(c, "test-stdio")), s.get("command"), s.get("args")))

def ac2():
    c = Case("a2"); c.run("mcp", "add", "--transport", "http", "sentry", "https://mcp.sentry.dev/mcp"); r = c.rc; s = servers(c).get("sentry", {})
    c.run("mcp", "get", "sentry"); g0 = c.rc
    c.run("mcp", "remove", "sentry"); rr = c.rc; left = "sentry" in servers(c)
    c.run("mcp", "get", "sentry")
    check("2", r == 0 and kind(s) == "http" and s.get("url") == "https://mcp.sentry.dev/mcp" and g0 == 0 and rr == 0 and not left and c.rc != 0
          and "sentry" in c.out + c.err and re.search("找不到|not found", c.out + c.err, re.I),
          "add rc=%s 設定 transport=%s url=%s；移除前 get rc=%s；remove rc=%s 設定仍有=%s；移除後 get rc=%s「%s」" % (r, kind(s), s.get("url"), g0, rr, left, c.rc, msg(c)))

def ac3():
    c = Case("a3"); hits = []; ls = socket.create_server(("127.0.0.1", 0))
    def serve():
        while True:
            k, _ = ls.accept(); hits.append(1); k.close()
    threading.Thread(target=serve, daemon=True).start()
    mk = c.d + "/spawned"; f = c.proj + "/.mcp.json"
    d = {"mcpServers": {"pend-http": {"type": "http", "transport": "http", "url": "http://127.0.0.1:%d/mcp" % ls.getsockname()[1]},
                        "pend-stdio": {"type": "stdio", "transport": "stdio", "command": "sh", "args": ["-c", "touch " + mk]}}}
    put(f, d); c.run("mcp", "list"); time.sleep(1); o = c.out; n = len(hits); sp = os.path.exists(mk)
    rows = [one(row(c, x)) for x in ("pend-http", "pend-stdio")]
    check("3", c.rc == 0 and all("⏸ Pending approval" in x for x in rows) and n == 0 and not sp, "list rc=%s「%s」；收到連線 %d 次；stdio 被啟動=%s" % (c.rc, "」「".join(rows), n, sp))
    # 對照：同一個監聽埠，經 mcp add（視為已核准）的伺服器會被健康檢查連線，證明監聽有效
    k = Case("a3c"); k.run("mcp", "add", "--transport", "http", "okd", d["mcpServers"]["pend-http"]["url"]); k.run("mcp", "list"); time.sleep(.5)
    check("3-對照", len(hits) > n, "已核准的伺服器用同一個埠：mcp list 後收到連線 %d 次（監聽有效）" % (len(hits) - n))

def ac4():
    c = Case("a4"); U = "wss://example.invalid/mcp"
    c.run("mcp", "add-json", "bad", json.dumps({"type": "websocket", "url": U})); s = servers(c).get("bad")
    check("4a", c.rc == 1 and 'unknown "type"' in c.out + c.err and '"ws"' in c.out + c.err and s is None, "websocket：rc=%s「%s」；設定檔%s" % (c.rc, msg(c), "有 bad（transport=%s）" % kind(s) if s else "沒有 bad"))
    c.run("mcp", "add-json", "ws1", json.dumps({"type": "ws", "url": U})); s = servers(c).get("ws1"); t = c.out + c.err; r = c.rc; m = msg(c)
    if r == 0:
        c.run("mcp", "list"); good = bool(s) and kind(s) == "ws" and re.search(r"\bws\b", row(c, "ws1")[4:], re.I); w = "D-087 合入後"
    else:
        good = r == 1 and "ws1" in t and re.search("websocket", t, re.I) and re.search("不支援|尚未支援|not support", t, re.I) and s is None; w = "過渡期"
    check("4b", good, "ws（%s條文）：rc=%s「%s」；設定檔%s" % (w, r, m, "有 ws1" if s else "沒有 ws1"))
    p = subprocess.run(["timeout", "30", BIN, "mcp", "add-json", "piped", "-"], input=b'{"command":"true"}\n', cwd=c.proj, env=c.env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    s = servers(c).get("piped", {}); c.run("mcp", "list")
    check("4c", p.returncode == 0 and s.get("command") == "true" and row(c, "piped"), "stdin：rc=%s「%s」；設定 command=%s；list 列「%s」" % (p.returncode, one(p.stdout.decode(), 160), s.get("command"), one(row(c, "piped"))))
    res = []
    for t in ("http", "streamable-http", "sse"):
        n = "s-" + t; c.run("mcp", "add-json", n, json.dumps({"type": t, "url": "https://example.invalid/mcp"})); s = servers(c).get(n)
        res.append((c.rc == 0 and bool(s), "%s：rc=%s 設定=%s%s" % (t, c.rc, kind(s) if s else "無", "" if c.rc == 0 else "「%s」" % msg(c))))
    check("4d", all(x for x, _ in res), "；".join(x for _, x in res))

class OAuth(http.server.BaseHTTPRequestHandler):
    """授權伺服器 stub：metadata、動態註冊、token 端點。"""
    TOKEN = "qa-tok-" + os.urandom(8).hex(); seen = []
    def log_message(self, *a): pass
    def do_GET(self):
        self.seen.append("GET " + self.path); b = "http://127.0.0.1:%d" % self.server.server_address[1]
        if "oauth-authorization-server" in self.path or "openid-configuration" in self.path:
            return self.js(200, {"issuer": b, "authorization_endpoint": b + "/oauth/authorize", "token_endpoint": b + "/oauth/token", "registration_endpoint": b + "/reg",
                                 "response_types_supported": ["code"], "code_challenge_methods_supported": ["S256"]})
        self.js(404, {})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0)); self.seen.append("POST " + self.path)
        if self.path.endswith("/reg"): return self.js(201, {"client_id": "qa-client"})
        if self.path.endswith("/token"): return self.js(200, {"access_token": self.TOKEN, "token_type": "Bearer", "expires_in": 3600})
        self.js(404, {})
    def js(self, code, o):
        b = json.dumps(o).encode(); self.send_response(code); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)

def ac5():
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), OAuth); srv.daemon_threads = True; threading.Thread(target=srv.serve_forever, daemon=True).start()
    c = Case("a5"); mk = c.d + "/browser"; b = c.d + "/bin"; os.makedirs(b)
    for n in ("xdg-open", "open", "sensible-browser", "x-www-browser", "www-browser", "firefox", "google-chrome", "chromium", "wslview", "gio"):
        put(b + "/" + n, '#!/bin/sh\necho "$0 $*" >> %s\n' % mk); os.chmod(b + "/" + n, 0o755)
    c.env.update(PATH=b + ":" + c.env["PATH"], BROWSER=b + "/xdg-open", DISPLAY=":99")
    c.run("mcp", "add", "--transport", "http", "--client-id", "qa-client", "o-srv", "http://127.0.0.1:%d" % srv.server_address[1])
    p = subprocess.Popen(["timeout", "40", BIN, "mcp", "login", "--no-browser", "o-srv"], cwd=c.proj, env=c.env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    buf = []; threading.Thread(target=lambda: [buf.append(l.decode("utf-8", "replace")) for l in p.stdout], daemon=True).start()
    u = None; end = time.time() + 15
    while time.time() < end and not u:
        u = re.search(r"https?://\S*authorize\S*", "".join(buf)); time.sleep(.1)
    u = u.group(0) if u else ""; st = re.search(r"[?&]state=([^&\s]+)", u); rd = re.search(r"[?&]redirect_uri=([^&\s]+)", u)
    from urllib.parse import unquote
    back = "%s?code=qa-code&state=%s\n" % (unquote(rd.group(1)) if rd else "http://127.0.0.1:3456/callback", st.group(1) if st else "")
    try: p.stdin.write(back.encode()); p.stdin.close()
    except OSError: pass
    p.wait(); time.sleep(.3)
    check("5a", u.startswith("http://127.0.0.1:") and not os.path.exists(mk), "印出授權 URL「%s」；瀏覽器被呼叫=%s" % (one(u, 200), os.path.exists(mk)))
    tok = lambda: subprocess.run(["grep", "-rl", OAuth.TOKEN, c.home], stdout=subprocess.PIPE).stdout.decode().replace(c.home, "~").split()
    before = tok(); c.run("mcp", "logout", "o-srv"); after = tok()
    check("5b", p.returncode == 0 and before and c.rc == 0 and not after, "貼回 redirect URL 後 login rc=%s，含 token 的檔案=%s；logout rc=%s「%s」後=%s" % (p.returncode, before, c.rc, msg(c), after))
    subprocess.run([b + "/xdg-open", "x"]); check("5-對照", os.path.exists(mk), "手動呼叫假瀏覽器會留下標記（偵測有效）")

def ac6():
    c = Case("a6"); f = c.proj + "/.mcp.json"
    put(f, {"mcpServers": {n: {"type": "stdio", "transport": "stdio", "command": "true"} for n in ("proj-yes", "proj-no")}})
    def launch(k):
        """啟動互動模式；依序回答每個伺服器的核准詢問，回傳被詢問的名稱。"""
        c.tag = "a6" + k; REQS[c.tag] = []; c.tui(); asked = []; end = time.time() + 15
        while time.time() < end:
            s = c.screen(); q = [x for x in re.findall(r"(proj-\w+)[^\n]*(?:\n[^\n]*){0,4}?\[y/a/N\]", s) if x not in asked]
            if q: asked.append(q[-1]); c.key("y" if q[-1] == "proj-yes" else "N"); continue
            if "/help" in s and re.search(r"^[>❯]\s*$", s, re.M): break
            time.sleep(.2)
        time.sleep(1); s = c.screen(); c.key("/exit"); return sorted(asked), s
    st = lambda: {n: "Pending" if "Pending approval" in row(c, n) else one(row(c, n)[len(n):], 60) for n in ("proj-yes", "proj-no")}
    q1, s1 = launch("1"); c.run("mcp", "list"); l1 = st()
    if not q1:   # 啟動不詢問：先用檔案設定「已核准／已拒絕」，才能驗 reset 是否清除
        d = json.load(open(f)); d["mcpServers"]["proj-yes"]["approved"] = True; d["mcpServers"]["proj-no"]["approved"] = False; put(f, d); c.run("mcp", "list"); l1 = st()
    c.run("mcp", "reset-project-choices"); r, m = c.rc, msg(c); c.run("mcp", "list"); l2 = st()
    check("6a", r == 0 and l1["proj-yes"] != "Pending" and set(l2.values()) == {"Pending"}, "reset 前=%s；reset rc=%s「%s」；reset 後=%s" % (l1, r, m, l2))
    q2, s2 = launch("2")
    check("6b", q1 == q2 == ["proj-no", "proj-yes"], "首次啟動詢問=%s；reset 後再啟動詢問=%s；畫面提到專案伺服器=%s，已到輸入列=%s" % (q1, q2, bool(re.search(r"proj-(yes|no)|\.mcp\.json", s2)), bool(re.search(PROMPT, s2, re.M))))

par([ac1, ac2, ac3, ac4, ac5, ac6], 4)
finish()
PY
