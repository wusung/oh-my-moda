#!/usr/bin/env bash
# 驗收腳本 SA-341（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-305-http-hook.md；AC-305-01～08、10～12）。
# 用法：bash <本檔> <沙盒路徑> <執行檔，例 ommd>
# 黑箱：127.0.0.1 stub 模型（qa_lib.py）＋本機 HTTP hook stub＋本機 proxy stub；全部假 HOME、假金鑰，不連外部服務。
# AC-305-09（cargo 測試）不跑；AC-305-07 的主機名稱解析到 169.254/16 依 REQ 由單元測試涵蓋。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
exec python3 -I - "$SB" "$BIN" "$HERE" SA-341 <<'PY'
import sys; sys.path.insert(0, sys.argv[3]); from qa_lib import *
import glob

HOOK, PROXY = {}, []          # HOOK[tag] = 收到的請求；RESP[tag] = 回應清單（最後一個重複使用）
RESP = {}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        b = self.rfile.read(int(self.headers.get("content-length") or 0)).decode("utf-8", "replace")
        tag = self.path.split("/")[1]
        with LOCK:
            HOOK.setdefault(tag, []).append({"path": self.path, "h": {k.lower(): v for k, v in self.headers.items()}, "body": b})
            q = RESP.get(tag, [(200, "")]); code, body = q.pop(0) if len(q) > 1 else q[0]
        if code == "sleep": time.sleep(float(body)); code, body = 200, ""
        try:
            self.send_response(code)
            if code == 307: self.send_header("location", HURL + "/" + tag + "-target")
            data = body.encode()
            if code != 204:
                self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(data)))
            self.end_headers()
            if code != 204: self.wfile.write(data)
        except (BrokenPipeError, ConnectionResetError): pass
class P(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _deny(self):
        # ommd 的模型請求也依 HTTP_PROXY 送到本 proxy：指向模型 stub 的照實轉送且不記錄，其餘（hook）記錄後回 403
        if self.command != "CONNECT" and self.path.startswith(URL + "/"):
            import http.client
            body = self.rfile.read(int(self.headers.get("content-length") or 0))
            conn = http.client.HTTPConnection("127.0.0.1", PORT, timeout=30)
            conn.request(self.command, self.path[len(URL):], body or None, {k: v for k, v in self.headers.items() if k.lower() not in ("host", "proxy-connection", "connection")})
            r = conn.getresponse(); data = r.read()
            self.send_response(r.status); self.send_header("content-type", r.getheader("content-type") or "application/json")
            self.send_header("content-length", str(len(data))); self.end_headers(); self.wfile.write(data); self.close_connection = True
            return
        with LOCK: PROXY.append((self.server.server_address[1], self.command, self.path))
        self.send_response(403); self.send_header("content-length", "0"); self.end_headers(); self.close_connection = True
    do_CONNECT = do_GET = do_POST = _deny
def serve(h):
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), h); s.daemon_threads = True
    threading.Thread(target=s.serve_forever, daemon=True).start(); return s.server_address[1]
HPORT = serve(H); HURL = "http://127.0.0.1:%d" % HPORT
PPORT = {}                    # 每個 proxy 情境一個埠，避免紀錄混在一起
BYP = ("--permission-mode", "bypassPermissions")
TOUCH = [("bash", {"command": "touch a"})]

def hk(url, **kw): return dict({"type": "http", "url": url}, **kw)
def pre(*hooks, **top): return dict({"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": list(hooks)}]}}, **top)
def case(tag, settings=None, resp=None, env=None, calls=TOUCH, args=BYP, run=True, **layers):
    if resp is not None: RESP[tag] = list(resp)
    if settings is not None: layers["custom"] = settings; args = (*args, "--settings", "../custom.json")
    c = Case(tag, script(calls), env=env, **layers)
    c.args = args
    if run: c.run("-p", *args, "--", "run touch a", t=60)
    return c
ex = lambda c, f="a": os.path.exists(c.proj + "/" + f)
res = lambda c: text_of(c.results) if c.results else ""
allout = lambda c: c.out + "\n" + c.err + "\n" + res(c)
hits = lambda tag: len(HOOK.get(tag, []))
u = lambda tag: HURL + "/" + tag

def ac01():
    for tag, code in (("a1e", 200), ("a1n", 204)):
        c = case(tag, pre(hk(u(tag))), [(code, "")])
        q = HOOK.get(tag, [])
        j = json.loads(q[0]["body"]) if q else {}
        need = all(k in j for k in ("hook_event_name", "session_id", "cwd")) and j.get("tool_name") == "Bash" and (j.get("tool_input") or {}).get("command") == "touch a"
        ct = q[0]["h"].get("content-type", "") if q else ""
        check("01-%d" % code, len(q) == 1 and ex(c) and need and ct.startswith("application/json"),
              "回 %d 空內容：POST=%d 執行=%s content-type=%s tool_name=%s command=%s user-agent=%s" % (code, len(q), ex(c), ct, j.get("tool_name"), (j.get("tool_input") or {}).get("command"), q[0]["h"].get("user-agent") if q else None))

def ac02():
    deny = json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "HOOKREASON-02"}})
    c = case("a2d", pre(hk(u("a2d"))), [(200, deny)])
    check("02a", not ex(c) and "HOOKREASON-02" in res(c) and hits("a2d") == 1, "permissionDecision deny：執行=%s POST=%d 工具結果=%s" % (ex(c), hits("a2d"), one(res(c), 150)))
    c = case("a2s", {"hooks": {"Stop": [{"hooks": [hk(u("a2s"))]}]}}, [(200, json.dumps({"decision": "block", "reason": "STOPREASON-02"})), (200, "")], calls=[])
    seen = ["STOPREASON-02" in json.dumps(r["req"]["messages"], ensure_ascii=False) for r in c.reqs]
    check("02b", len(c.reqs) == 2 and seen == [False, True] and hits("a2s") == 2 and c.rc == 0, "Stop decision block：模型請求=%d（含理由 %s） hook POST=%d rc=%s" % (len(c.reqs), seen, hits("a2s"), c.rc))

FAILS = {"text": (200, "not json"), "array": (200, "[1]"),
         "schema": (200, json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "maybe"}})),
         "500": (500, json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": "SERVER500"}})),
         "307": (307, ""), "refused": None, "timeout": ("sleep", "4")}
def ac03():
    def one_(name, mode):
        tag = "f%s%s" % (name, mode[0])
        url = "http://127.0.0.1:1/hook" if name == "refused" else u(tag)
        kw = {"onFailure": "block"} if mode == "block" else {}
        if name == "timeout": kw["timeout"] = 1
        c = case(tag, pre(hk(url, **kw)), None if name == "refused" else [FAILS[name]])
        tgt = hits(tag + "-target")
        if mode == "block":
            r = allout(c)
            check("03-%s-block" % name, not ex(c) and url in r and tgt == 0, "設 block：執行=%s 訊息含網址=%s 轉址目標請求=%d；訊息=%s" % (ex(c), url in r, tgt, one(res(c), 220)))
        else:
            check("03-%s-default" % name, ex(c) and tgt == 0 and (name == "refused" or hits(tag) == 1), "未設 onFailure：執行=%s POST=%d 轉址目標請求=%d" % (ex(c), hits(tag), tgt))
    par([lambda n=n, m=m: one_(n, m) for n in FAILS for m in ("default", "block")])

def ac04():
    h = hk(u("a4"), headers={"Authorization": "Bearer $MY_TOKEN", "X-Other": "${OTHER}"}, allowedEnvVars=["MY_TOKEN"])
    env = {"MY_TOKEN": "tok123QA", "OTHER": "oth456QA"}
    c = case("a4", pre(h), env=env); g = HOOK["a4"][-1]["h"] if hits("a4") else {}
    check("04a", g.get("authorization") == "Bearer tok123QA" and g.get("x-other", "") == "", "allowedEnvVars=[MY_TOKEN]：Authorization=%r X-Other=%r" % (g.get("authorization"), g.get("x-other")))
    c = case("a4b", pre(hk(u("a4b"), headers=h["headers"], allowedEnvVars=["MY_TOKEN"]), httpHookAllowedEnvVars=["OTHER"]), env=env)
    g = HOOK["a4b"][-1]["h"] if hits("a4b") else {}
    check("04b", g.get("authorization", "").strip() == "Bearer" and g.get("x-other", "") == "", "httpHookAllowedEnvVars=[OTHER]：Authorization=%r X-Other=%r POST=%d" % (g.get("authorization"), g.get("x-other"), hits("a4b")))
    c = case("a4c", pre(hk(u("a4c"), headers={"X-V": "$MY_TOKEN"}, allowedEnvVars=["MY_TOKEN"])), env={"MY_TOKEN": "abc\r\nX-Injected: 1"})
    g = HOOK["a4c"][-1]["h"] if hits("a4c") else {}
    check("04c", "x-injected" not in g, "值含 CRLF：POST=%d 多出 x-injected=%s X-V=%r" % (hits("a4c"), "x-injected" in g, g.get("x-v")))

def grep_tree(d, needle):
    out = []
    for base, _, files in os.walk(d):
        for f in files:
            p = os.path.join(base, f)
            if p.endswith("custom.json"): continue
            try:
                if needle.encode() in open(p, "rb").read(): out.append(os.path.relpath(p, d))
            except OSError: pass
    return out

def ac05():
    h = hk(u("a5"), headers={"X-Token": "$ANTHROPIC_AUTH_TOKEN", "X-My": "$MY_TOKEN"}, allowedEnvVars=["ANTHROPIC_AUTH_TOKEN", "MY_TOKEN"])
    c = case("a5", pre(h), env={"ANTHROPIC_AUTH_TOKEN": "FAKEAUTH-05-zzz", "MY_TOKEN": "FAKEMY-05-zzz"})
    g = HOOK["a5"][-1]["h"] if hits("a5") else {}
    check("05a", hits("a5") == 1 and "FAKEAUTH" not in json.dumps(g) and g.get("x-my") == "FAKEMY-05-zzz", "ANTHROPIC_AUTH_TOKEN 不展開：POST=%d X-Token=%r X-My=%r（對照：一般變數有展開）" % (hits("a5"), g.get("x-token"), g.get("x-my")))
    check("05b", "ANTHROPIC_AUTH_TOKEN" in c.err, "stderr 有變數名稱警告：%s" % one("\n".join(l for l in c.err.splitlines() if "ANTHROPIC_AUTH" in l), 200))
    bad = grep_tree(c.d, "FAKEAUTH-05-zzz") + grep_tree(c.d, "FAKEMY-05-zzz"); ctl = grep_tree(c.d, "run touch a")
    check("05c", not bad and bool(ctl) and "FAKEAUTH" not in c.out + c.err and "FAKEMY" not in c.out + c.err,
          "假值搜尋情境目錄（含 HOME 的日誌、逐字稿）與 stdout/stderr：命中=%s；對照搜尋提示字串命中 %d 檔 %s" % (bad, len(ctl), ctl[:3]))

def ac06():
    nomatch = ["http://blocked.invalid/*"]
    for tag, lst, label in (("a6a", nomatch, "不相符樣式"), ("a6b", [], "[]")):
        c = case(tag, pre(hk(u(tag)), allowedHttpHookUrls=lst))
        check("06-%s" % tag[-1], ex(c) and hits(tag) == 0, "%s：POST=%d 執行=%s" % (label, hits(tag), ex(c)))
        t2 = tag + "B"; c = case(t2, pre(hk(u(t2), onFailure="block"), allowedHttpHookUrls=lst))
        check("06-%s-block" % tag[-1], not ex(c) and hits(t2) == 0 and "allowedHttpHookUrls" in allout(c), "%s＋block：POST=%d 執行=%s 訊息=%s" % (label, hits(t2), ex(c), one(res(c), 200)))
    c = case("a6m", user={"allowedHttpHookUrls": nomatch}, project=pre(hk(u("a6m")), allowedHttpHookUrls=["http://127.0.0.1:*"]))
    check("06-merge", ex(c) and hits("a6m") == 1, "使用者層（~/.ommd）不符＋專案層相符：POST=%d 執行=%s" % (hits("a6m"), ex(c)))
    url = "http://127.0.0.1:1@evil.invalid/"
    c = case("a6h", pre(hk(url, onFailure="block"), allowedHttpHookUrls=["http://127.0.0.1:*"]))
    check("06-userinfo", not ex(c) and "allowedHttpHookUrls" in allout(c), "樣式 127.0.0.1:* 對 %s：執行=%s 訊息=%s" % (url, ex(c), one(res(c), 200)))

def ac07():
    t0 = time.time(); c = case("a7a", pre(hk("http://169.254.1.1/", onFailure="block"))); dt = time.time() - t0
    check("07-linklocal", not ex(c) and re.search(r"(?i)link.?local|metadata|reserved", allout(c)) is not None and dt < 20, "169.254.1.1＋block：執行=%s 耗時=%.1fs 訊息=%s" % (ex(c), dt, one(res(c), 220)))
    for tag, host in (("a7i", "127.0.0.1"), ("a7l", "localhost")):
        c = case(tag, pre(hk("http://%s:%d/%s" % (host, HPORT, tag), onFailure="block")))
        check("07-%s" % host, ex(c) and hits(tag) == 1, "%s：POST=%d 執行=%s 結果=%s" % (host, hits(tag), ex(c), one(res(c), 120)))

def ac08():
    c = case("a8d", pre(hk(u("a8d")), hk(u("a8d"))))
    c2 = case("a8c", pre(hk(u("a8c") + "/x"), hk(u("a8c") + "/y")))
    check("08-dedupe", ex(c) and hits("a8d") == 1 and hits("a8c") == 2, "相同 handler 兩個：POST=%d；對照兩個不同網址：POST=%d" % (hits("a8d"), hits("a8c")))
    c = case("a8e", pre(hk("")))
    w = [l for l in c.err.splitlines() if "url" in l.lower()]
    check("08-emptyurl", ex(c) and bool(w), "url 空字串：執行=%s 警告=%s" % (ex(c), one(w, 220)))

def ac10():
    def pc(tag, url, envextra, block=True, setno=(), dead=False):
        port = 1 if dead else serve(P); PPORT[tag] = port
        cred = envextra.pop("cred", "")
        purl = "http://%s127.0.0.1:%d" % (cred, port)
        RESP[tag] = [(200, "")]
        c = case(tag, pre(hk(url, **({"onFailure": "block"} if block else {}))), run=False)
        for k in ("NO_PROXY", "no_proxy"): c.env.pop(k, None)
        for k in setno: c.env[k[0]] = k[1]
        for k in envextra.pop("vars", ("HTTP_PROXY", "HTTPS_PROXY")): c.env[k] = purl
        c.run("-p", *c.args, "--", "run touch a", t=60)
        c.plog = [(m, p) for q, m, p in PROXY if q == port]
        return c
    for i, (url, no) in enumerate((("http://169.254.1.1/", ()), ("https://169.254.1.1/", ()), ("http://[fe80::1]/", ()), ("http://169.254.1.1/", (("NO_PROXY", "169.254.1.1"),)))):
        c = pc("p%d" % i, url, {}, setno=no)
        check("10-ip%d" % i, not ex(c) and c.plog == [] and c.rc == 0, "%s%s：執行=%s rc=%s proxy 請求=%s 模型請求=%d 訊息=%s" % (url, "（列入 NO_PROXY）" if no else "", ex(c), c.rc, c.plog, len(c.reqs), one(res(c), 150)))
    for tag, url, vars_, want in (("pn1", "http://sa-hook.invalid/", ("HTTP_PROXY", "HTTPS_PROXY"), "sa-hook.invalid"),
                                  ("pn2", "https://sa-hook.invalid/", ("HTTP_PROXY", "HTTPS_PROXY"), "sa-hook.invalid"),
                                  ("pn3", "https://sa-hook.invalid/", ("HTTP_PROXY",), "sa-hook.invalid")):
        c = pc(tag, url, {"vars": vars_})
        got = [x for x in c.plog if want in x[1]]
        dns = re.search(r"(?i)dns|resolve|lookup|name or service", allout(c)) is not None
        check("10-%s" % tag, bool(got) and got[0][0] == "CONNECT" and not dns and not ex(c), "%s（%s）：proxy 收到=%s DNS 錯誤=%s 403＋block 後執行=%s 訊息=%s" % (url, "+".join(vars_), c.plog, dns, ex(c), one(res(c), 160)))
    for tag, host in (("pl1", "127.0.0.1"), ("pl2", "localhost")):
        c = pc(tag, "http://%s:%d/%s" % (host, HPORT, tag), {})
        via = [x for x in c.plog if str(HPORT) in x[1]]
        check("10-%s" % host, hits(tag) == 1 and not via and ex(c), "%s 不設 NO_PROXY：hook stub POST=%d proxy 收到 hook=%s 執行=%s proxy 全部請求=%s" % (host, hits(tag), via, ex(c), c.plog[:3]))
    loop = (("NO_PROXY", "127.0.0.1"),)   # proxy 無法連線的情境：模型 stub 直連，其餘仍走 proxy
    c = pc("pdead", "http://sa-hook.invalid/", {}, dead=True, setno=loop)
    check("10-unreachable", not ex(c) and bool(c.reqs) and hits("pdead") == 0, "proxy 位址無法連線＋block：執行=%s 模型請求=%d 訊息=%s" % (ex(c), len(c.reqs), one(res(c), 200)))
    for tag, dead in (("pc403", False), ("pcdead", True)):
        c = pc(tag, "http://sa-hook.invalid/", {"cred": "qauser:FAKEPROXYPW9@"}, dead=dead, setno=loop if dead else ())
        leak = grep_tree(c.d, "FAKEPROXYPW9"); inout = "FAKEPROXYPW9" in allout(c)
        check("10-%s" % tag, not leak and not inout and not ex(c) and bool(c.reqs), "proxy 含假帳密（%s）：輸出含密碼=%s 檔案命中=%s 執行=%s 訊息=%s" % ("無法連線" if dead else "回 403", inout, leak, ex(c), one(res(c), 160)))

def warns(s): return [l for l in s.splitlines() if "not supported by ommd" in l]
def ac11():
    two = lambda **first: {"hooks": {"PreToolUse": [{"hooks": [dict({"type": "prompt", "prompt": "MARKER-P1"}, **first), {"type": "prompt", "prompt": "MARKER-P2"}]}]}}
    stop = lambda **kw: {"hooks": {"Stop": [{"hooks": [dict({"type": "mcp_tool", "server": "MARKER-M", "tool": "x"}, **kw)]}]}}
    c = case("b1", user=two(), project=stop())
    w = warns(c.err)
    ok = len(w) == 2 and any('.ommd/settings.json: hooks.PreToolUse: "prompt"' in l and "(2 hook" in l for l in w) and any('.claude/settings.json: hooks.Stop: "mcp_tool"' in l and "(1 hook" in l for l in w)
    check("11a", ok and "MARKER" not in c.err and not warns(c.out) and ex(c), "-p：stderr 警告 %d 行 %s；含標記=%s stdout 警告=%d 執行=%s" % (len(w), w, "MARKER" in c.err, len(warns(c.out)), ex(c)))
    c = case("b2", user=two(onFailure="block"), project=stop())
    w = warns(c.err); blk = [l for l in w if "Matching actions are blocked" in l]
    check("11b", len(blk) == 1 and "PreToolUse" in blk[0] and not ex(c), "prompt onFailure block：擋下句=%d 行、執行=%s" % (len(blk), ex(c)))
    c = case("b3", project=stop(onFailure="block"))
    w = warns(c.err)
    check("11c", len(w) == 1 and "Matching actions" not in c.err and c.rc == 0 and "STUB-DONE" in c.out, "Stop mcp_tool block：警告=%d 含擋下句=%s rc=%s 回合結束=%s" % (len(w), "Matching actions" in c.err, c.rc, "STUB-DONE" in c.out))
    both = two(); both["hooks"]["PreToolUse"].append({"hooks": [{"type": "command", "command": "touch hookran"}]})
    c = case("b4", user=both, calls=TOUCH)
    c2 = case("b5", user=dict(both, permissions={"deny": ["Bash"]}))
    check("11d", ex(c, "hookran") and ex(c) and not ex(c2), "同檔 command hook 執行=%s；加 permissions.deny[Bash] 後 touch 執行=%s（對照未加時=%s）" % (ex(c, "hookran"), ex(c2), ex(c)))
    c = case("b6", user=pre(hk(u("b6")), {"type": "command", "command": "true"}))
    check("11e", not warns(c.err) and hits("b6") == 1 and ex(c), "只有 command 與 http：警告=%d（對照 hook POST=%d）" % (len(warns(c.err)), hits("b6")))
    c = case("b7", user=two(), project=stop(), args=(*BYP, "--setting-sources", "project"))
    w = warns(c.err)
    check("11f", len(w) == 1 and "mcp_tool" in w[0], "--setting-sources project：警告=%s" % w)

def ac11_tui():
    c = Case("t11", script([]), user={"hooks": {"PreToolUse": [{"hooks": [{"type": "prompt", "prompt": "MARKER-P1"}, {"type": "prompt", "prompt": "MARKER-P2"}]}]}},
             project={"hooks": {"Stop": [{"hooks": [{"type": "mcp_tool", "server": "MARKER-M", "tool": "x"}]}]}}, env={"OMMD_TRUST_WORKSPACE": "1"})
    c.tui()
    up = c.wait(PROMPT, 30)
    turns = 0
    for i in (1, 2, 3):
        n = len(c.reqs); c.key("turn%d" % i)
        end = time.time() + 20
        while time.time() < end and len(c.reqs) <= n: time.sleep(0.2)
        time.sleep(1.5); turns += len(c.reqs) > n
    s = c.screen(); joined = s.replace("\n", "")
    n1, n2 = joined.count('"prompt" hooks are not supported'), joined.count('"mcp_tool" hooks are not supported')
    c.tm("kill-session", "-t", c.tag)
    check("11g", up and turns == 3 and n1 == 1 and n2 == 1 and "MARKER" not in s, "互動模式 %d 回合：prompt 警告出現 %d 次、mcp_tool 警告 %d 次、含標記=%s" % (turns, n1, n2, "MARKER" in s))

def ac12():
    foo = {"hooks": {"PreToolUse": [{"hooks": [{"type": "foo", "command": "echo x"}]}]}, "permissions": {"allow": ["Bash"]}}
    c = case("c1", foo, args=())
    c2 = case("c2", {"permissions": {"allow": ["Bash"]}}, args=())
    w = [l for l in c.err.splitlines() if "Unknown hook type" in l or "hooks.PreToolUse.0.hooks.0.type" in l]
    check("12a", "Unknown hook type" in c.err and "hooks.PreToolUse.0.hooks.0.type" in c.err and "custom.json" in c.err, "stderr=%s" % one(w, 300))
    check("12b", not ex(c) and ex(c2), "default 模式：含 foo 的檔 permissions.allow 不套用（執行=%s）；對照無 foo（執行=%s）" % (ex(c), ex(c2)))
    c = case("c3", {"hooks": {"PreToolUse": [{"hooks": [{"command": "touch b"}]}]}})
    check("12c", ex(c, "b") and ex(c), "省略 type 的 hook：當 command 執行（b=%s，工具執行=%s）" % (ex(c, "b"), ex(c)))

for f in (ac01, ac02, ac03, ac04, ac05, ac06, ac07, ac08, ac10, ac11, ac11_tui, ac12):
    try: f()
    except Exception as e: check(f.__name__, False, "執行例外：%r" % e)
print("SKIP 09 AC-305-09 為 cargo 測試，本輪限制不跑 cargo")
finish()
PY
