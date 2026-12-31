#!/usr/bin/env bash
# 驗收腳本 SA-376（第 1、2 批）（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-327-network-config.md，
# FR-327-01～08、10～12、OQ-1；docs/usage.md「企業網路：代理與自訂 CA」）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。需要 openssl。測試 CA、TLS 端點與代理都在本機執行時產生，不連外網。約 90 秒。
# 不驗：FR-327-13 /status（backlog：延後）、FR-327-09（D-245）、FR-327-14（D-244）、FR-327-02「專案層已信任時套用」（SA-320）。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
command -v openssl >/dev/null || { echo "SKIP all 需要 openssl"; exit 0; }
SHELL=/bin/bash exec timeout 290 python3 -I - "$SB" "$BIN" "$HERE" SA-376 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib
import base64, select, socket, socketserver, ssl

K = ROOT + "/pki"
os.makedirs(K)


def ossl(*a):
    subprocess.run(["openssl", *a], cwd=K, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def ca(name, isca="TRUE"):
    ossl("req", "-x509", "-newkey", "rsa:2048", "-nodes", "-keyout", name + ".key", "-out", name + ".pem", "-days", "2", "-subj", "/CN=qa-" + name,
         "-addext", "basicConstraints=critical,CA:" + isca, *(["-addext", "keyUsage=critical,keyCertSign,cRLSign"] if isca == "TRUE" else []))


def leaf(name, issuer, ext):
    ossl("req", "-newkey", "rsa:2048", "-nodes", "-keyout", name + ".key", "-out", name + ".csr", "-subj", "/CN=qa-" + name)
    put(K + "/" + name + ".ext", ext)
    ossl("x509", "-req", "-in", name + ".csr", "-CA", issuer + ".pem", "-CAkey", issuer + ".key", "-CAcreateserial", "-out", name + ".pem", "-days", "2", "-extfile", name + ".ext")


SAN = "subjectAltName=DNS:localhost,DNS:endpoint.test,IP:127.0.0.1\nextendedKeyUsage=serverAuth\nbasicConstraints=CA:FALSE\n"
CLI = "extendedKeyUsage=clientAuth\nbasicConstraints=CA:FALSE\n"
ca("ca"); ca("cca1"); ca("cca2"); ca("notca", "FALSE")
leaf("srv", "ca", SAN); leaf("srvbad", "notca", SAN); leaf("c1", "cca1", CLI); leaf("c2", "cca2", CLI)
PW, PPW, WPW = ("qa" + os.urandom(8).hex() for _ in range(3))   # 測試用假密碼，每次隨機產生
ossl("pkcs8", "-topk8", "-v2", "aes-256-cbc", "-in", "c1.key", "-out", "c1.enc.key", "-passout", "pass:" + PW)


def P(f):
    return K + "/" + f


put(P("mixed.pem"), open(P("ca.pem")).read() + "-----BEGIN CERTIFICATE-----\nbm90IGEgY2VydA==\n-----END CERTIFICATE-----\n")
put(P("nocert.pem"), "this is not a certificate\n")


def sctx(server="srv", client_ca=None):
    c = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    c.load_cert_chain(P(server + ".pem"), P(server + ".key"))
    if client_ca:
        c.verify_mode = ssl.CERT_REQUIRED
        c.load_verify_locations(P(client_ca + ".pem"))
    return c


class EP(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def send(self, b, ct="application/json", extra=()):
        self.send_response(200)
        self.send_header("content-type", ct)
        self.send_header("content-length", str(len(b)))
        self.send_header("connection", "close")
        for k, v in extra:
            self.send_header(k, v)
        self.end_headers()
        self.wfile.write(b)
        self.close_connection = True

    def note(self):
        sub = None
        if hasattr(self.connection, "getpeercert") and self.connection.getpeercert():
            sub = dict(x[0] for x in self.connection.getpeercert()["subject"]).get("commonName")
        self.server.seen.append((self.command, self.path, sub))

    def do_GET(self):
        self.note()
        if "usage" in self.path:
            return self.send(json.dumps({"five_hour": {"utilization": 12.5, "resets_at": "2027-01-01T00:00:00Z"}}).encode())
        if "models" in self.path:
            return self.send(json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode())
        self.send(b"{}")

    def do_POST(self):
        self.note()
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        if "/mcp" in self.path:
            r = {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}}, "serverInfo": {"name": "qa", "version": "1"}} if req.get("method") == "initialize" else {"tools": []}
            if "id" not in req:
                self.send_response(202); self.send_header("content-length", "0"); self.end_headers(); return
            return self.send(json.dumps({"jsonrpc": "2.0", "id": req["id"], "result": r}).encode())
        msgs = req.get("messages") or [{}]
        c = msgs[-1].get("content")
        texts = [c] if isinstance(c, str) else [b.get("text", "") for b in c or [] if b.get("type") == "text"]
        results = [b for b in c if isinstance(b, dict) and b.get("type") == "tool_result"] if isinstance(c, list) else []
        last = texts[-1] if texts else ""
        if results:
            self.server.results.append(text_of(results))
        if "RUNENV" in last and not results:
            blk = {"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": "bash", "input": {"command": "env | grep ^CLAUDE_CODE_ | sort"}}
            start, delta, stop = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}, "tool_use"
        else:
            start, delta, stop = {"type": "text", "text": ""}, {"type": "text_delta", "text": "REPLY-TWO" if "TURN2" in last else "REPLY-ONE" if "TURN1" in last else "STUB-DONE"}, "end_turn"
        body = b"".join(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode() for e, d in [
            ("message_start", {"message": {"id": "m%d" % time.time_ns(), "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
            ("content_block_start", {"index": 0, "content_block": start}), ("content_block_delta", {"index": 0, "delta": delta}), ("content_block_stop", {"index": 0}),
            ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})])
        self.send(body, "text/event-stream")


class Srv(socketserver.ThreadingTCPServer):
    daemon_threads = True

    def __init__(self, handler, ctx=None):
        super().__init__(("127.0.0.1", 0), handler)
        self.ctx, self.seen, self.results, self.drop, self.port = ctx, [], [], 0, self.server_address[1]
        threading.Thread(target=self.serve_forever, daemon=True).start()

    def finish_request(self, sock, addr):
        if self.drop > 0:
            self.drop -= 1
            sock.setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, b"\x01\x00\x00\x00\x00\x00\x00\x00")
            sock.close()
            return
        if self.ctx:
            try:
                sock.settimeout(30)
                sock = self.ctx.wrap_socket(sock, server_side=True)
            except (ssl.SSLError, OSError) as e:
                self.seen.append(("TLSFAIL", str(e)[:80], None))
                return
        try:
            self.RequestHandlerClass(sock, addr, self)
        except (ssl.SSLError, OSError):
            pass
        finally:
            if self.ctx:
                sock.close()

    def handle_error(self, *a):
        pass


class Proxy(socketserver.BaseRequestHandler):
    def handle(self):
        s, head = self.request, b""
        while b"\r\n\r\n" not in head:
            d = s.recv(4096)
            if not d:
                return
            head += d
        first = head.split(b"\r\n")[0].decode()
        meth, target = first.split()[:2]
        auth = re.search(rb"(?i)\r\nproxy-authorization: *([^\r]+)", head)
        self.server.seen.append((meth, target, auth[1].decode() if auth else None))
        hp = target if meth == "CONNECT" else re.sub(r"^\w+://", "", target).split("/")[0]
        u = socket.create_connection(("127.0.0.1", int(hp.rsplit(":", 1)[1])), 10)
        if meth == "CONNECT":
            s.sendall(b"HTTP/1.1 200 OK\r\n\r\n")
        else:
            path = "/" + re.sub(r"^\w+://", "", target).split("/", 1)[1]
            u.sendall(head.replace(target.encode(), path.encode(), 1))
        while True:
            r, _, _ = select.select([s, u], [], [], 30)
            if not r:
                break
            for a in r:
                d = a.recv(65536)
                if not d:
                    u.close()
                    return
                (u if a is s else s).sendall(d)


class PSrv(Srv):
    def finish_request(self, sock, addr):
        try:
            Proxy(sock, addr, self)
        except OSError:
            pass


def case(tag, ep, env=None, host="127.0.0.1", scheme=None, **layers):
    c = Case(tag, endpoint=False, **layers)
    c.ep = ep
    url = "%s://%s:%d" % (scheme or ("https" if ep.ctx else "http"), host, ep.port)
    c.env = {"PATH": "/usr/bin:/bin", "HOME": c.home, "LANG": "C.UTF-8", "OMMD_API_KEY": "qa-fake-key", "OMMD_BASE_URL": url, "OMMD_MODEL": "moda",
             "CLAUDE_CODE_MAX_RETRIES": "1", "OMMD_TMPDIR": OMMD_TMP, "OMMD_MANAGED_SETTINGS_FILE": c.d + "/managed.json"}
    c.env.update(env or {})
    return c


def go(c, *a, prompt="hi"):
    c.run("-p", prompt, *a, t=40)
    c.ok = c.rc == 0 and ("STUB-DONE" in c.out)
    c.all = c.out + c.err
    return c


def warns(c, rx):
    return [l for l in c.err.splitlines() if re.search(rx, l) and not re.search(r"retrying", l)]


def brief(c):
    return "rc=%s ok=%s err=%r" % (c.rc, c.ok, one(c.err, 260))


def new_ep(server="srv", client_ca=None, plain=False):
    return Srv(EP, None if plain else sctx(server, client_ca))


def ab(tag, env, server="srv", **kw):
    return go(case(tag, new_ep(server), env, **kw))


EXTRA = {"NODE_EXTRA_CA_CERTS": P("ca.pem")}
# ---- CA（FR-327-03、04、11；AC-327-01～03、12）
c = ab("t1", {})
check("01-T1", not c.ok and "NODE_EXTRA_CA_CERTS" in c.err, "不設 CA → 失敗，訊息提示 NODE_EXTRA_CA_CERTS：%s" % brief(c))
c = ab("t2", EXTRA)
check("01-T2", c.ok, "NODE_EXTRA_CA_CERTS=測試 CA → 成功：%s" % brief(c))
c = ab("t6", {"NODE_EXTRA_CA_CERTS": P("mixed.pem")})
w = warns(c, r"NODE_EXTRA_CA_CERTS|mixed\.pem")
check("01-T6", c.ok and len(w) == 1, "一張可用一張壞 → 成功且警告一次：%s %s" % (w, brief(c)))
for tag, f, label in (("t4", "missing.pem", "檔案不存在"), ("t5", "nocert.pem", "沒有可用憑證")):
    c = ab(tag, {"NODE_EXTRA_CA_CERTS": P(f)})
    w = warns(c, r"NODE_EXTRA_CA_CERTS.*%s|%s" % (f, f))
    check("01-" + tag.upper(), not c.ok and len(w) >= 1, "%s → 連線失敗且有警告：%s %s" % (label, w, brief(c)))
    c = ab(tag + "s", {"NODE_EXTRA_CA_CERTS": P(f), "SSL_CERT_FILE": P("ca.pem")})
    w = warns(c, f)
    check("01-%s對照" % tag.upper(), c.ok and len(w) == 1, "%s＋系統憑證庫信任該端點 → 成功、警告一次：%s %s" % (label, w, brief(c)))
c = ab("nca", {"NODE_EXTRA_CA_CERTS": P("notca.pem")}, server="srvbad")
check("02", not c.ok, "未標示 CA 的自簽憑證簽發的端點 → 失敗：%s" % brief(c))
c = ab("s1", {"SSL_CERT_FILE": P("ca.pem")})
check("03-a", c.ok, "SSL_CERT_FILE=測試 CA → 成功：%s" % brief(c))
c = ab("s2", {"SSL_CERT_FILE": P("ca.pem"), "CLAUDE_CODE_CERT_STORE": "bundled"})
check("03-b", not c.ok, "再加 CERT_STORE=bundled → 失敗：%s" % brief(c))
c = ab("s3", dict(EXTRA, SSL_CERT_FILE=P("ca.pem"), CLAUDE_CODE_CERT_STORE="bundled"))
check("03-c", c.ok, "再加 NODE_EXTRA_CA_CERTS → 成功：%s" % brief(c))
c = ab("s4", {"SSL_CERT_FILE": P("ca.pem"), "CLAUDE_CODE_CERT_STORE": "foo"})
w = warns(c, r"CERT_STORE|foo")
check("03-d", c.ok and len(w) == 1, "值 foo → 警告一次、行為同未設定：%s %s" % (w, brief(c)))
c = ab("s5", {"SSL_CERT_FILE": P("ca.pem"), "CLAUDE_CODE_CERT_STORE": "system"})
check("03-e", c.ok, "值 system → 成功：%s" % brief(c))
c = ab("oq1", {"NODE_TLS_REJECT_UNAUTHORIZED": "0"})
w = warns(c, r"NODE_TLS_REJECT_UNAUTHORIZED")
check("OQ-1", not c.ok and len(w) == 1, "NODE_TLS_REJECT_UNAUTHORIZED=0 → 說明一次、仍驗證憑證：%s %s" % (w, brief(c)))
c = ab("oq1c", dict(EXTRA, NODE_TLS_REJECT_UNAUTHORIZED="0"))
check("OQ-1對照", c.ok, "同設定加可信 CA → 成功：%s" % brief(c))
c = go(case("uenv", new_ep(), user={"env": EXTRA}))
check("02-user-env", c.ok, "使用者設定 env 的 NODE_EXTRA_CA_CERTS 有效（FR-327-02）：%s" % brief(c))

# ---- mTLS（FR-327-05；AC-327-04、05、11、12）
CERT = {"CLAUDE_CODE_CLIENT_CERT": P("c1.pem"), "CLAUDE_CODE_CLIENT_KEY": P("c1.key")}
ENC = {"CLAUDE_CODE_CLIENT_CERT": P("c1.pem"), "CLAUDE_CODE_CLIENT_KEY": P("c1.enc.key"), "CLAUDE_CODE_CLIENT_KEY_PASSPHRASE": PW}


def mt(tag, env, **kw):
    return go(case(tag, new_ep(client_ca="cca1"), dict(EXTRA, **env), **kw), prompt=kw.pop("prompt", "hi"))


for tag, env, label in (("m1", CERT, "M1 憑證＋私鑰"), ("m3", ENC, "M3 加密私鑰＋正確密碼")):
    c = mt(tag, env)
    subs = sorted({s for _, _, s in c.ep.seen if s})
    check("04-" + tag, c.ok and subs == ["qa-c1"], "%s → 成功，端點記錄主體=%s %s" % (label, subs, brief(c)))
for tag, env, label, need in (("m0", {}, "M0 不設", []), ("m2", {"CLAUDE_CODE_CLIENT_CERT": P("c1.pem")}, "M2 只設憑證", ["CLAUDE_CODE_CLIENT_CERT", "CLAUDE_CODE_CLIENT_KEY"]),
                              ("m4", dict(ENC, CLAUDE_CODE_CLIENT_KEY_PASSPHRASE=WPW), "M4 密碼錯誤", ["CLAUDE_CODE_CLIENT_KEY_PASSPHRASE"])):
    c = mt(tag, env)
    check("04-" + tag, not c.ok and all(n in c.err for n in need) and WPW not in c.all and PW not in c.all, "%s → 失敗，訊息含 %s、不含密碼：%s" % (label, need, brief(c)))
c = go(case("m5", new_ep(client_ca="cca1"), dict(EXTRA, **ENC)), "--permission-mode", "bypassPermissions", prompt="RUNENV")
r = "\n".join(c.ep.results)
check("05", "CLAUDE_CODE_CLIENT_CERT=" in r and "CLAUDE_CODE_CLIENT_KEY=" in r and "PASSPHRASE" not in r and PW not in r, "Bash env 有兩個路徑變數、沒有密碼：%r" % one(r, 300))
dbg = ROOT + "/dbg.log"
c = go(case("dbg", new_ep(client_ca="cca1"), dict(EXTRA, **ENC)), "--debug=network", "--debug-file", dbg)
log = open(dbg).read() if os.path.exists(dbg) else ""
check("12-log", c.ok and all(P(f) in log for f in ("ca.pem", "c1.pem", "c1.enc.key")) and PW not in log + c.all and "PRIVATE KEY-----" not in log,
      "debug log 有 CA、憑證、私鑰路徑，沒有密碼與私鑰內容：%r" % one([l for l in log.splitlines() if "/pki/" in l], 400))
dbg2 = ROOT + "/dbg2.log"
c = go(case("dbgf", new_ep(client_ca="cca1"), dict(EXTRA, **dict(ENC, CLAUDE_CODE_CLIENT_KEY_PASSPHRASE=WPW))), "--debug=network", "--debug-file", dbg2)
log = open(dbg2).read() if os.path.exists(dbg2) else ""
l = [x for x in log.splitlines() if re.search(r"c1\.enc\.key|PASSPHRASE|密碼|私鑰", x)]
check("12-log-失敗原因", bool(l) and WPW not in log, "密碼錯誤時 debug log 記原因、不含密碼：%r" % one(l, 300))
c = go(case("penv", new_ep(client_ca="cca1"), EXTRA, project={"env": CERT}))
check("11-project-mtls", not c.ok and not [s for _, _, s in c.ep.seen if s], "未信任的 -p：專案層 env 的用戶端憑證不套用：%s" % brief(c))
c = go(case("lenv", new_ep(client_ca="cca1"), EXTRA, local={"env": CERT}))
check("11-local-mtls", not c.ok and not [s for _, _, s in c.ep.seen if s], "未信任的 -p：local 層不套用：%s" % brief(c))
c = go(case("uenvm", new_ep(client_ca="cca1"), EXTRA, user={"env": CERT}))
check("11-對照", c.ok, "同樣的值寫在使用者設定 env → 套用：%s" % brief(c))
c = go(case("pstore", new_ep(), {"SSL_CERT_FILE": P("ca.pem")}, project={"env": {"CLAUDE_CODE_CERT_STORE": "bundled"}}))
check("11-project-store", c.ok, "未信任的 -p：專案層 env 的 CERT_STORE=bundled 不套用：%s" % brief(c))
c = go(case("ustore", new_ep(), {"SSL_CERT_FILE": P("ca.pem")}, user={"env": {"CLAUDE_CODE_CERT_STORE": "bundled"}}))
check("11-store對照", not c.ok, "使用者設定 env 的 CERT_STORE=bundled 套用：%s" % brief(c))


# ---- 憑證輪替（FR-327-06；AC-327-06）
def rotate(tag, disable=False, cert_only=False):
    ep = new_ep(client_ca="cca1")
    d = ROOT + "/" + tag + "-pki"
    os.makedirs(d)
    for f in ("c1.pem", "c1.key"):
        put(d + "/client." + f.split(".")[1], open(P(f)).read())
    env = dict(EXTRA, CLAUDE_CODE_CLIENT_CERT=d + "/client.pem", CLAUDE_CODE_CLIENT_KEY=d + "/client.key", OMMD_TRUST_WORKSPACE="1", SHELL="/bin/bash")
    if disable:
        env["CLAUDE_CODE_DISABLE_MTLS_RELOAD_ON_STALE_CONNECTION"] = "1"
    c = case(tag, ep, env)
    c.tui()
    c.wait(PROMPT, 30)
    time.sleep(1.5)
    c.key("TURN1")
    one_ok = c.wait("REPLY-ONE", 30)
    time.sleep(1.5)
    n1 = len(ep.seen)
    put(d + "/client.pem", open(P("c2.pem")).read())
    if cert_only:
        ep.drop = 1
    else:
        put(d + "/client.key", open(P("c2.key")).read())
        ep.ctx = sctx("srv", "cca2")
    c.key("TURN2")
    two_ok = c.wait("REPLY-TWO", 25)
    subs = [s for m, p, s in ep.seen[n1:] if m == "POST"]
    time.sleep(1)
    scr = c.screen()
    c.key("/exit")
    return one_ok, two_ok, subs, scr, ep.seen[n1:]


o, t, subs, scr, seen = rotate("rot")
check("06-a", o and t and "qa-c2" in subs, "第 2 輪前換憑證與私鑰 → 第 2 輪成功：turn1=%s turn2=%s 主體=%s" % (o, t, subs))
o, t, subs, scr, seen = rotate("rotd", disable=True)
check("06-b", o and not t and "qa-c2" not in subs, "DISABLE_MTLS_RELOAD=1 → 第 2 輪失敗：turn1=%s turn2=%s 端點=%s" % (o, t, one([x[:2] for x in seen], 200)))
o, t, subs, scr, seen = rotate("rotc", cert_only=True)
check("06-c", o and t and subs and set(subs) == {"qa-c1"}, "只換憑證不換私鑰（第 2 輪首條連線被重設）→ 不當機、沿用原憑證：turn1=%s turn2=%s 主體=%s" % (o, t, subs))


# ---- 代理（FR-327-07、08、10；AC-327-07～09）
def pr(tag, env, scheme="https", host="endpoint.test"):
    ep = new_ep(plain=(scheme == "http"))
    a, b = PSrv(Proxy), PSrv(Proxy)
    u = {"A": "http://user:%s@127.0.0.1:%d" % (PPW, a.port), "B": "http://127.0.0.1:%d" % b.port,
         "S": "socks5://user:%s@127.0.0.1:%d" % (PPW, a.port), "SU": "SOCKS5://user:%s@127.0.0.1:%d" % (PPW, a.port), "F": "ftp://user:%s@127.0.0.1:%d" % (PPW, a.port),
         "N": "127.0.0.1:%d" % a.port, "E": ""}
    e = dict(EXTRA, **{k: u.get(v, v) for k, v in env.items()})
    c = go(case(tag, ep, e, host=host))
    c.a, c.b = len(a.seen), len(b.seen)
    c.auth = [x[2] for x in a.seen]
    return c


def st(c):
    return "代理A=%d B=%d 端點=%d %s" % (c.a, c.b, len(c.ep.seen), brief(c))


def one_of(tag, env, want, label, **kw):
    c = pr(tag, env, **kw)
    got = (c.a > 0, c.b > 0)
    check("07-" + tag, c.ok and got == (want == "A", want == "B"), "%s → 只有代理 %s 收到：%s" % (label, want, st(c)))
    return c


c = one_of("P1", {"HTTP_PROXY": "A"}, "A", "https 端點只設 HTTP_PROXY")
check("07-P7", c.auth and c.auth[0] == "Basic " + base64.b64encode(("user:" + PPW).encode()).decode() and PPW not in c.all, "代理帳密以 Proxy-Authorization 送出、不出現在輸出")
one_of("P2", {"HTTPS_PROXY": "A"}, "A", "http 端點只設 HTTPS_PROXY", scheme="http")
one_of("P9", {"ALL_PROXY": "A"}, "A", "只設 ALL_PROXY")
one_of("L3", {"ALL_PROXY": "B", "HTTP_PROXY": "A"}, "A", "ALL_PROXY 與 HTTP_PROXY 都設")
one_of("P3s", {"HTTPS_PROXY": "A", "HTTP_PROXY": "B"}, "A", "兩者都設、https 端點")
one_of("P3h", {"HTTPS_PROXY": "A", "HTTP_PROXY": "B"}, "A", "兩者都設、http 端點", scheme="http")
one_of("P8", {"https_proxy": "A", "HTTPS_PROXY": "B"}, "A", "大小寫都設用小寫")
one_of("P8h", {"http_proxy": "A", "HTTP_PROXY": "B"}, "A", "http_proxy 與 HTTP_PROXY")
one_of("ord", {"HTTPS_PROXY": "A", "http_proxy": "B"}, "A", "順序 HTTPS_PROXY 先於 http_proxy")
one_of("empty", {"HTTPS_PROXY": "E", "HTTP_PROXY": "A"}, "A", "空值略過")
one_of("all-l", {"all_proxy": "A", "ALL_PROXY": "B"}, "A", "all_proxy 先於 ALL_PROXY")
one_of("P5", {"HTTPS_PROXY": "N"}, "A", "代理沒寫 http://")

for tag, v, label in (("P4", "a.example endpoint.test", "空白分隔"), ("P4b", "a.example,endpoint.test", "逗號分隔"), ("P4c", "test", "母網域 test"), ("L2", "*", "*")):
    c = pr(tag, {"HTTPS_PROXY": "A", "NO_PROXY": v})
    check("08-" + tag, c.a == 0 and c.b == 0 and len(c.ep.seen) == 0, "NO_PROXY %s → 代理 0 個請求（對照 07-*）：%s" % (label, st(c)))
c = pr("lo", {"HTTPS_PROXY": "A"}, host="localhost")
check("08-localhost", c.ok and c.a >= 1, "localhost 端點設代理 → 經代理：%s" % st(c))
c = pr("lon", {"HTTPS_PROXY": "A", "NO_PROXY": "localhost"}, host="localhost")
check("08-localhost-NO", c.ok and c.a == 0 and len(c.ep.seen) >= 1, "NO_PROXY=localhost → 直接連線成功：%s" % st(c))

PWALL = []
for tag, env, host, scheme, label in (("K1", {"ALL_PROXY": "S"}, "127.0.0.1", "https", "ALL_PROXY=socks5 https"), ("K2", {"ALL_PROXY": "S"}, "127.0.0.1", "http", "http 端點"),
                                      ("K10", {"all_proxy": "S"}, "localhost", "https", "all_proxy、localhost"), ("Ku", {"ALL_PROXY": "SU"}, "127.0.0.1", "https", "大寫 SOCKS5"),
                                      ("Kf", {"ALL_PROXY": "F"}, "127.0.0.1", "https", "ftp")):
    c = pr(tag, env, host=host, scheme=scheme)
    PWALL.append(c.all)
    w = warns(c, r"(?i)all_proxy")
    check("09-" + tag, c.ok and c.a == 0 and len(c.ep.seen) >= 1 and len(w) == 1, "%s → 直接連線成功、警告一次：%s %s" % (label, w, st(c)))
c = pr("Ke", {"ALL_PROXY": "S"})
PWALL.append(c.all)
check("09-K非本機", c.a == 0 and len(warns(c, "ALL_PROXY")) == 1 and re.search(r"(?i)dns|resolve|lookup|endpoint\.test", c.err), "非本機名稱：ALL_PROXY 同樣略過（直接解析 endpoint.test 失敗）：%s" % st(c))
c = pr("K4", {"ALL_PROXY": "S", "HTTP_PROXY": "B"})
PWALL.append(c.all)
check("09-K4", c.ok and c.b >= 1 and c.a == 0, "ALL_PROXY=socks5＋HTTP_PROXY → 只有 HTTP_PROXY 收到：%s" % st(c))
for tag, env, var in (("K6", {"HTTPS_PROXY": "S"}, "HTTPS_PROXY"), ("K6u", {"HTTPS_PROXY": "SU"}, "HTTPS_PROXY"), ("K6l", {"https_proxy": "SU"}, "https_proxy"),
                      ("K11", {"HTTP_PROXY": "S"}, "HTTP_PROXY"), ("K11u", {"HTTP_PROXY": "SU"}, "HTTP_PROXY"), ("K8", {"HTTPS_PROXY": "S", "ALL_PROXY": "B"}, "HTTPS_PROXY"),
                      ("K6f", {"HTTPS_PROXY": "F"}, "HTTPS_PROXY")):
    c = pr(tag, env, host="127.0.0.1")
    PWALL.append(c.all)
    check("09-" + tag, c.rc == 1 and c.a == 0 and c.b == 0 and len(c.ep.seen) == 0 and var in c.err, "%s → exit 1、代理與端點 0 請求、訊息含 %s：%s" % (tag, var, st(c)))
c = pr("K7", {"HTTPS_PROXY": "S", "NO_PROXY": "127.0.0.1"}, host="127.0.0.1")
PWALL.append(c.all)
check("09-K7", c.ok and c.a == 0 and len(c.ep.seen) >= 1, "K6＋NO_PROXY 涵蓋端點 → 直接連線成功：%s" % st(c))
check("09-帳密", not [x for x in PWALL if PPW in x], "代理帳號密碼不出現在任何輸出（%d 次執行）" % len(PWALL))
c = case("ver", new_ep(), {"HTTPS_PROXY": "socks5://127.0.0.1:1"}).run("--version")
check("09-version", c.rc == 0, "HTTPS_PROXY=socks5 下 --version 正常：rc=%s err=%r" % (c.rc, one(c.err, 200)))
c = case("boot", new_ep(), {"HTTPS_PROXY": "socks5://127.0.0.1:1", "OMMD_TRUST_WORKSPACE": "1", "SHELL": "/bin/bash"}).tui()
check("09-interactive", c.wait(PROMPT, 30), "HTTPS_PROXY=socks5 下互動模式啟動到提示框")
c.key("/exit")

# ---- AC-327-10（FR-327-01）：各種請求都經代理
a = PSrv(Proxy)
ep = new_ep()
env = dict(EXTRA, HTTPS_PROXY="http://127.0.0.1:%d" % a.port, OMMD_USAGE_ENDPOINT="https://endpoint.test:%d/plan-usage" % ep.port)


def via(label, i, pred, c):
    got = [x for x in ep.seen if pred(x)]
    check(i, bool(got) and len(a.seen) >= 1, "%s 經代理且 TLS 成功：端點收到=%s 代理=%d rc=%s err=%r" % (label, got[:2], len(a.seen), c.rc, one(c.err, 200)))
    del a.seen[:], ep.seen[:]


c = go(case("u-model", ep, env, host="endpoint.test"))
via("模型請求", "10-model", lambda x: x[0] == "POST" and "messages" in x[1], c)
c = case("u-usage", ep, env, host="endpoint.test").run("usage", "--detail")
via("ommd usage 方案查詢", "10-usage", lambda x: "plan-usage" in x[1], c)
c = case("u-mcp", ep, env, host="endpoint.test")
c.run("mcp", "add", "--transport", "http", "-s", "user", "qa", "https://endpoint.test:%d/mcp" % ep.port)
c.run("mcp", "list")
via("ommd mcp list 健康檢查", "10-mcp", lambda x: "/mcp" in x[1], c)
c = case("u-list", ep, dict(env, OMMD_TRUST_WORKSPACE="1", SHELL="/bin/bash"), host="endpoint.test").tui()
c.wait(PROMPT, 30)
time.sleep(1.5)
c.key("/model")
time.sleep(4)
c.rc, c.err = None, c.screen()[-200:]
via("模型清單（互動 /model）", "10-models", lambda x: x[0] == "GET" and "models" in x[1], c)
finish()
PY
