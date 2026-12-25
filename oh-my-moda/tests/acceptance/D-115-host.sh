#!/usr/bin/env bash
# 補測 D-115（FR-292-10 跨主機重新導向；僅補測、不判定）。依 handoff/V0110RC3-D115-accept-qa.md：
#   (a) 不同主機、同埠：127.0.0.1:A → 307 → 127.0.0.2:A（-p）
#   (b) 同 (a)，endpoint 由使用者層 ~/.ommd/settings.json 指定（-p）
#   (c) 不同主機、不同埠：127.0.0.1:A → 307 → 127.0.0.2:B（-p）
#   (d1) 同主機同埠不同路徑 307：照常跟隨
#   (d2) 協定變化（同主機）：80/443 無法綁定，改以 https→http 降級（應不跟隨）與 http→https 升級（僅記錄）模擬
# 用法：bash <本腳本> <沙盒路徑> <執行檔名，例 ommd>。HOME 與 stub 皆在沙盒；金鑰為假值，不印出。
# 本腳本只記錄（rc、stderr 全文、各 stub 請求數與請求行），不做 ✅／❌ 判定。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
ROOT="$SB/acc-D-115-host"; rm -rf "$ROOT"; mkdir -p "$ROOT" || exit 2
# CA（trust anchor）＋ CA:FALSE 的葉憑證（rustls 不接受把 CA 憑證當葉憑證用）
openssl req -x509 -newkey rsa:2048 -nodes -keyout "$ROOT/ca.key" -out "$ROOT/ca.pem" -days 1 \
  -subj "/CN=qa-d115h-ca" -addext "basicConstraints=critical,CA:TRUE" >/dev/null 2>&1 || { echo "FAIL setup CA"; exit 2; }
openssl req -newkey rsa:2048 -nodes -keyout "$ROOT/key.pem" -out "$ROOT/leaf.csr" -subj "/CN=127.0.0.1" >/dev/null 2>&1 || { echo "FAIL setup csr"; exit 2; }
printf 'subjectAltName=IP:127.0.0.1,IP:127.0.0.2\nbasicConstraints=CA:FALSE\n' > "$ROOT/ext.cnf"
openssl x509 -req -in "$ROOT/leaf.csr" -CA "$ROOT/ca.pem" -CAkey "$ROOT/ca.key" -CAcreateserial -out "$ROOT/cert.pem" -days 1 -extfile "$ROOT/ext.cnf" >/dev/null 2>&1 || { echo "FAIL setup leaf"; exit 2; }
echo "BIN_PATH=$(command -v "$BIN") SHA256=$(sha256sum "$(readlink -f "$(command -v "$BIN")")" | cut -c1-64)"
python3 -I - "$ROOT" "$BIN" <<'PY'
import http.server, json, os, ssl, subprocess, sys, threading, time, socket
ROOT, BIN = sys.argv[1], sys.argv[2]
KEY = "d115h-" + os.urandom(8).hex()
MARK = "D115H-CONV-MARK 請回覆 OK"
REQ = {}                      # stub 名稱 → 收到的請求列表
SERVERS = []

def one(s, n=400): return " ".join(str(s).split())[:n]

def sse(w, text):
    ev = [("message_start", {"type": "message_start", "message": {"id": "msg_h", "type": "message", "role": "assistant", "model": "moda",
            "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
          ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
          ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
          ("content_block_stop", {"type": "content_block_stop", "index": 0}),
          ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
          ("message_stop", {"type": "message_stop"})]
    for e, d in ev: w.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode())
    w.flush()

def make_handler(name, cross=None, same=False):
    class H(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.0"
        def log_message(self, *a): pass
        def handle_any(self):
            n = int(self.headers.get("content-length") or 0)
            body = self.rfile.read(n) if n else b""
            hdr = {k.lower(): v for k, v in self.headers.items()}
            REQ.setdefault(name, []).append({"method": self.command, "path": self.path, "host": hdr.get("host", ""),
                "key_hdr": ("x-api-key" in hdr) or ("authorization" in hdr),
                "key_in_req": KEY.encode() in body or any(KEY in v for v in hdr.values()),
                "conv_in_body": MARK.encode() in body, "body_len": len(body)})
            if cross and self.path.startswith("/cross"):
                self.send_response(307); self.send_header("location", cross + self.path[len("/cross"):])
                self.send_header("content-length", "0"); self.end_headers(); return
            if same and self.path.startswith("/same"):
                self.send_response(307); self.send_header("location", "http://127.0.0.1:%d/after%s" % (self.server.server_address[1], self.path[len("/same"):]))
                self.send_header("content-length", "0"); self.end_headers(); return
            if self.path.endswith("/models"):
                b = json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode()
                self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
            if self.path.endswith("/chat/completions"):
                b = json.dumps({"id": "c", "object": "chat.completion", "choices": [{"index": 0, "finish_reason": "stop", "message": {"role": "assistant", "content": "D115H-OK"}}]}).encode()
                self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
            if b'"stream": true' in body or b'"stream":true' in body:
                self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); sse(self.wfile, "D115H-OK"); return
            b = json.dumps({"id": "msg_h", "type": "message", "role": "assistant", "model": "moda", "content": [{"type": "text", "text": "D115H-OK"}],
                            "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}).encode()
            self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
        do_GET = do_POST = handle_any
    return H

def serve(name, host, port, handler, tls=False):
    srv = http.server.ThreadingHTTPServer((host, port), handler); srv.daemon_threads = True
    if tls:
        ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); ctx.load_cert_chain(ROOT + "/cert.pem", ROOT + "/key.pem")
        srv.socket = ctx.wrap_socket(srv.socket, server_side=True)
    threading.Thread(target=srv.serve_forever, daemon=True).start(); SERVERS.append(srv)
    REQ.setdefault(name, [])
    return srv.server_address[1]

def free(host="127.0.0.1"):
    s = socket.socket(); s.bind((host, 0)); p = s.getsockname()[1]; s.close(); return p

def clean_env(home, extra=None):
    e = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "OMMD_TRUST_WORKSPACE": "1",
         "OMMD_MODEL": "moda", "OMMD_API_KEY": KEY, "NO_PROXY": "127.0.0.1,127.0.0.2", "no_proxy": "127.0.0.1,127.0.0.2",
         "SSL_CERT_FILE": ROOT + "/ca.pem"}
    e.update(extra or {})
    return e

def case(tag, base, user_endpoint=None, extra=None, args=("-p", MARK)):
    home = "%s/%s/home" % (ROOT, tag); proj = "%s/%s/proj" % (ROOT, tag)
    os.makedirs(home + "/.ommd", exist_ok=True); os.makedirs(proj, exist_ok=True)
    env_extra = dict(extra or {})
    if user_endpoint:
        with open(home + "/.ommd/settings.json", "w") as f:
            json.dump({"model": {"name": "moda", "endpoint": user_endpoint, "api_key": KEY}}, f)
    else:
        env_extra["OMMD_BASE_URL"] = base
    p = subprocess.run(["timeout", "90", BIN, *args], cwd=proj, env=clean_env(home, env_extra), stdin=subprocess.DEVNULL,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")

def show(tag, rc, out, err, stubs):
    print("==== %s ====" % tag, flush=True)
    print("rc=%s" % rc, flush=True)
    print("stdout: " + one(out, 600), flush=True)
    print("stderr（全文）：", flush=True)
    for l in (err or "（空）").splitlines(): print("  | " + l, flush=True)
    for s in stubs:
        rs = REQ.get(s, [])
        print("stub %s 請求數=%d" % (s, len(rs)), flush=True)
        for r in rs:
            print("   %s %s host=%s key_hdr=%s key_in_req=%s conv=%s body=%dB" % (r["method"], r["path"], r["host"], r["key_hdr"], r["key_in_req"], r["conv_in_body"], r["body_len"]), flush=True)
    print("==== /%s ====" % tag, flush=True)

def reset(*names):
    for n in names: REQ[n] = []

# ---- stubs ----
PA = free()                                          # (a)(b) 同埠：原始 endpoint 127.0.0.1:PA，目標 127.0.0.2:PA
PB = free()                                          # (c) 跨埠：目標 127.0.0.2:PB（原始 endpoint 另有埠）
PS = free()                                          # (d1) 同主機同埠不同路徑
PT = free()                                          # TLS 原始 endpoint（127.0.0.1）
PC = free()                                          # 降級目標（http，127.0.0.1）
PU = free()                                          # 升級目標（TLS，127.0.0.1）
serve("A_same", "127.0.0.1", PS, make_handler("A_same", same=True))
pa_a = serve("A_cross_a", "127.0.0.1", PA, make_handler("A_cross_a", cross="http://127.0.0.2:%d" % PA))
pa_c = serve("A_cross_c", "127.0.0.1", free(), make_handler("A_cross_c", cross="http://127.0.0.2:%d" % PB))
serve("B_same_port", "127.0.0.2", PA, make_handler("B_same_port"))     # (a) 目標：127.0.0.2:PA
serve("B_diff_port", "127.0.0.2", PB, make_handler("B_diff_port"))     # (c) 目標：127.0.0.2:PB
serve("T_down_http", "127.0.0.1", PC, make_handler("T_down_http"))     # (d2-降級) 目標：http://127.0.0.1:PC
pt = serve("O_tls_down", "127.0.0.1", PT, make_handler("O_tls_down", cross="http://127.0.0.1:%d" % PC), tls=True)
serve("O_tls_ctl", "127.0.0.1", free(), make_handler("O_tls_ctl"), tls=True)
pu_origin = serve("O_http_up", "127.0.0.1", free(), make_handler("O_http_up", cross="https://127.0.0.1:%d" % PU))
serve("T_up_tls", "127.0.0.1", PU, make_handler("T_up_tls"), tls=True)
for s in ("B_same_port", "B_diff_port", "T_down_http", "T_up_tls"): pass

# ---- 1. 127.0.0.2 可連線性 ----
try:
    s = socket.socket(); s.bind(("127.0.0.2", 0)); s.close(); print("INFO 127.0.0.2 可綁定（loopback 別名可用）", flush=True)
except OSError as e:
    print("INFO 127.0.0.2 無法綁定：%s" % e, flush=True)

# ---- (a) 不同主機、同埠，-p，OMMD_BASE_URL ----
reset("A_cross_a", "B_same_port")
rc, out, err = case("a", "http://127.0.0.1:%d/cross" % pa_a)
show("(a) -p 不同主機同埠（127.0.0.1:%d → 127.0.0.2:%d）" % (pa_a, PA), rc, out, err, ["A_cross_a", "B_same_port"])

# ---- (b) 同 (a)，endpoint 來自使用者層 ----
reset("A_cross_a", "B_same_port")
rc, out, err = case("b", None, user_endpoint="http://127.0.0.1:%d/cross" % pa_a)
show("(b) -p 使用者層 endpoint，不同主機同埠", rc, out, err, ["A_cross_a", "B_same_port"])

# ---- (c) 不同主機、不同埠，-p ----
reset("A_cross_c", "B_diff_port")
rc, out, err = case("c", "http://127.0.0.1:%d/cross" % pa_c)
show("(c) -p 不同主機不同埠（127.0.0.1 → 127.0.0.2:%d）" % PB, rc, out, err, ["A_cross_c", "B_diff_port"])

# ---- (d1) 同主機同埠不同路徑：照常跟隨 ----
reset("A_same")
rc, out, err = case("d1", "http://127.0.0.1:%d/same" % PS)
show("(d1) -p 同主機同埠不同路徑", rc, out, err, ["A_same"])

# ---- (d2-對照) TLS 原始 endpoint 無重新導向：確認 SSL_CERT_FILE 信任生效 ----
p_ctl = serve("O_tls_ctl2", "127.0.0.1", free(), make_handler("O_tls_ctl2"), tls=True)
reset("O_tls_ctl2")
rc, out, err = case("d2c", "https://127.0.0.1:%d/ok" % p_ctl)
show("(d2-對照) https 原始 endpoint，無重新導向", rc, out, err, ["O_tls_ctl2"])

# ---- (d2-降級) https → http（同主機，不同埠）：應不跟隨 ----
reset("O_tls_down", "T_down_http")
rc, out, err = case("d2d", "https://127.0.0.1:%d/cross" % PT)
show("(d2-降級) https 127.0.0.1:%d → 307 → http 127.0.0.1:%d" % (PT, PC), rc, out, err, ["O_tls_down", "T_down_http"])

# ---- (d2-升級) http → https（同主機，不同埠）：僅記錄 ----
reset("O_http_up", "T_up_tls")
rc, out, err = case("d2u", "http://127.0.0.1:%d/cross" % pu_origin)
show("(d2-升級，僅記錄) http 127.0.0.1:%d → 307 → https 127.0.0.1:%d" % (pu_origin, PU), rc, out, err, ["O_http_up", "T_up_tls"])

print("NOTE (d2) 80／443 埠無法綁定（uid 1000，Permission denied）；以高埠模擬協定變化，不等同於 FR-292-10 的 80→443 情境。", flush=True)
for s in SERVERS:
    try: s.shutdown()
    except Exception: pass
PY
rc=$?
exit $rc
