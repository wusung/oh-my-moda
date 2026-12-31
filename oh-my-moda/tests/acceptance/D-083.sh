#!/usr/bin/env bash
# 驗收腳本 D-083（defect，無 REQ；依據 /home/ubuntu/Workspace/oh-my-moda/handoff/D-083-swe-20262109.md Acceptance Criteria；憑證情境沿用 SA-261.sh）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。openssl 在沙盒產生 root→中繼→leaf 鏈，127.0.0.1 HTTPS stub；SSL_CERT_FILE 只放該情境的 root。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for c in python3 git tmux openssl; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset TMUX SSL_CERT_FILE SSL_CERT_DIR HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
export HOME="$SB/D-083-home"; mkdir -p "$HOME"
ROOT="$SB/acc-D-083-$$"; mkdir -p "$ROOT" || exit 2
# 中斷／逾時／提早結束也關掉本次私有 socket 的 tmux server（remain-on-exit 會讓它永久存活）
trap 'tmux -S "$ROOT/t.sock" kill-server 2>/dev/null' EXIT; trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
cat > "$ROOT/t.py" <<'PY'
# ---- 共用：127.0.0.1 stub（base URL 路徑 /<tag> 分情境）、非互動執行、tmux 120x40 真 TTY 互動 ----
import http.server, json, os, re, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
ROOT, BIN = sys.argv[1:3]; FAIL = []; REQS = {}; ANSWER = {}; LOCK = threading.Lock()
def one(s, n=300): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, good, bad=None):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(good if cond else (bad or good), 700)), flush=True)
    if not cond: FAIL.append(i)
def info(i, s): print("INFO %s %s" % (i, one(s, 700)), flush=True)
def text_of(c):
    if isinstance(c, str): return c
    if isinstance(c, dict): return c.get("text") or text_of(c.get("content") or "")
    return "\n".join(text_of(x) for x in c or [])
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"; req = json.loads(raw); tag = self.path.split("/")[1]
        if "count_tokens" in self.path: return self._json({"input_tokens": 1})
        msgs = req.get("messages") or []; rec = {"t": time.time(), "done": None, "req": req, "raw": raw.decode("utf-8", "replace"), "system": text_of(req.get("system")),
            "tools": [t.get("name") for t in req.get("tools") or []], "last": text_of(msgs[-1].get("content")) if msgs else "", "first": text_of(msgs[0].get("content")) if msgs else "",
            "results": [b for b in (msgs[-1].get("content") if msgs and isinstance(msgs[-1].get("content"), list) else []) if isinstance(b, dict) and b.get("type") == "tool_result"]}
        with LOCK: REQS.setdefault(tag, []).append(rec)
        t = {"text": "allow"} if "permission classifier" in rec["raw"] else ANSWER.get(tag, lambda r: {"text": "STUB-DONE"})(rec)
        time.sleep(t.get("delay", 0)); rec["done"] = time.time()
        blk = {"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": t["tool"], "input": t["input"]} if "tool" in t else {"type": "text", "text": t["text"]}
        stop = "tool_use" if "tool" in t else "end_turn"; model = req.get("model") or "moda"; mid = "msg_%d" % time.time_ns()
        try:
            if self.path.endswith("/chat/completions"): return self._json({"id": mid, "object": "chat.completion", "model": model, "choices": [{"index": 0, "message": {"role": "assistant", "content": t.get("text", "")}, "finish_reason": "stop"}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
            if not req.get("stream"): return self._json({"id": mid, "type": "message", "role": "assistant", "model": model, "content": [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
            st, de = (dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}) if "tool" in t else ({"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]})
            body = b"".join(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode() for e, d in [
                ("message_start", {"message": {"id": mid, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                ("content_block_start", {"index": 0, "content_block": st}), ("content_block_delta", {"index": 0, "delta": de}), ("content_block_stop", {"index": 0}),
                ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})])
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError): pass
S = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); S.daemon_threads = True; threading.Thread(target=S.serve_forever, daemon=True).start()
URL = "http://127.0.0.1:%d" % S.server_address[1]
def put(p, s, mode=None):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f: f.write(s if isinstance(s, str) else json.dumps(s))
    if mode: os.chmod(p, mode)
def get(p):
    try: return open(p, encoding="utf-8", errors="replace").read()
    except OSError: return ""
def jget(p):
    try: return json.loads(get(p))
    except ValueError: return None
def git(d, *a): subprocess.run(["git", "-C", d, "-c", "user.name=qa", "-c", "user.email=qa@sandbox.invalid", "-c", "commit.gpgsign=false", *a], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
class Case:
    """一個情境：獨立假 HOME（<tag>/home）與 git 專案（<tag>/proj）。"""
    def __init__(s, tag, settings=None, answer=None, env=None):
        s.tag = tag; s.home = "%s/%s/home" % (ROOT, tag); s.proj = "%s/%s/proj" % (ROOT, tag)
        os.makedirs(s.home + "/.ommd"); os.makedirs(s.proj); REQS[tag] = []
        if answer: ANSWER[tag] = answer
        if settings is not None: put(s.home + "/.ommd/settings.json", settings)
        git(s.proj, "init", "-q", "-b", "main"); put(s.proj + "/README", "base\n"); git(s.proj, "add", "README"); git(s.proj, "commit", "-qm", "init")
        s.env = dict(os.environ, HOME=s.home, OMMD_BASE_URL=URL + "/" + tag, OMMD_API_KEY="qa-" + os.urandom(8).hex(), OMMD_MODEL="moda", LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1", GIT_CONFIG_NOSYSTEM="1", **(env or {}))
    @property
    def reqs(s): return REQS[s.tag]
    def run(s, *a, t=60):
        p = subprocess.run(["timeout", str(t), BIN, *a], cwd=s.proj, env=s.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        s.rc, s.out, s.err = p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace"); return s
    def tm(s, *a): return subprocess.run(["tmux", "-u", "-S", ROOT + "/t.sock", "-f", "/dev/null", *a], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")
    def tui(s, *a):
        ev = [x for k in s.env if k.startswith(("HOME", "OMMD_", "LANG", "LC_ALL", "PATH", "SSL_CERT", "NO_PROXY", "no_proxy", "GIT_CONFIG")) for x in ("-e", "%s=%s" % (k, s.env[k]))]
        with LOCK: s.tm("new-session", "-d", "-s", s.tag, "-x", "120", "-y", "40", "-c", s.proj, *ev, "timeout", "150", BIN, *a, ";", "set-option", "-g", "remain-on-exit", "on")
        return s
    def hist(s): return s.tm("capture-pane", "-p", "-J", "-S", "-", "-t", s.tag)
    def key(s, text): s.tm("send-keys", "-t", s.tag, "-l", text); time.sleep(0.3); s.tm("send-keys", "-t", s.tag, "Enter"); return time.time()
    def wait(s, rx, t=20):
        end = time.time() + t
        while time.time() < end:
            if re.search(rx, s.hist(), re.M): return time.time()
            time.sleep(0.15)
        return None
    def wreq(s, f, t=20):
        end = time.time() + t
        while time.time() < end:
            r = [x for x in list(s.reqs) if f(x)]
            if r: return r
            time.sleep(0.1)
        return []
PROMPT = r"^\s*[>❯]"
def par(fns, n=4):
    with ThreadPoolExecutor(n) as ex: return [f.result() for f in [ex.submit(f) for f in fns]]
def finish(): print("  產物：" + ROOT); sys.stdout.flush(); os._exit(1 if FAIL else 0)
print("  ROOT=%s；%s" % (ROOT, one(subprocess.run(["timeout", "30", BIN, "--version"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE).stdout.decode())), flush=True)
import socket, ssl
PKI = ROOT + "/pki"; os.makedirs(PKI)
CA, KU = "basicConstraints=critical,CA:TRUE\n", "keyUsage=critical,keyCertSign,cRLSign\n"
EXT = {"ok": CA + KU, "noca": "basicConstraints=critical,CA:FALSE\n" + KU, "noku": CA + "keyUsage=critical,digitalSignature\n", "eku": CA + KU + "extendedKeyUsage=clientAuth\n",
       "leaf": "basicConstraints=CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=serverAuth\nsubjectAltName=IP:127.0.0.1\n"}
def ossl(*a): subprocess.run(["openssl", *a], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
def cert(n, ext, issuer=None):
    b = "%s/%s" % (PKI, n); put(b + ".cnf", EXT[ext] + "subjectKeyIdentifier=hash\n" + ("authorityKeyIdentifier=keyid\n" if issuer else ""))
    ossl("genpkey", "-algorithm", "EC", "-pkeyopt", "ec_paramgen_curve:P-256", "-out", b + ".key"); ossl("req", "-new", "-key", b + ".key", "-subj", "/O=QA D083/CN=D083 " + n, "-out", b + ".csr")
    ossl("x509", "-req", "-in", b + ".csr", "-days", "30", "-extfile", b + ".cnf", "-out", b + ".crt", *(["-CA", "%s/%s.crt" % (PKI, issuer), "-CAkey", "%s/%s.key" % (PKI, issuer), "-set_serial", "0x" + os.urandom(8).hex()] if issuer else ["-signkey", b + ".key"]))
class TLS(http.server.ThreadingHTTPServer):
    daemon_threads = True
    def handle_error(self, *a): pass
    def finish_request(self, sock, addr): H(self.ctx.wrap_socket(sock, server_side=True), addr, self)
def tls_case(n, root, inter):
    cert(n + "-root", root); cert(n + "-int", inter, n + "-root"); cert(n + "-leaf", "leaf", n + "-int")
    put("%s/%s.chain" % (PKI, n), get("%s/%s-leaf.crt" % (PKI, n)) + get("%s/%s-int.crt" % (PKI, n)))
    s = TLS(("127.0.0.1", 0), H); s.ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); s.ctx.load_cert_chain("%s/%s.chain" % (PKI, n), "%s/%s-leaf.key" % (PKI, n))
    threading.Thread(target=s.serve_forever, daemon=True).start()
    c = Case(n, {}, env={"SSL_CERT_FILE": "%s/%s-root.crt" % (PKI, n)}); c.env["OMMD_BASE_URL"] = "https://127.0.0.1:%d/%s" % (s.server_address[1], n); return c
NOCA, NOUSE = "certificate is not a CA", "not valid for this usage"
SC = {"ctl": ("ok", "ok", None, None), "rootnoca": ("noca", "ok", NOCA, "root"), "intnoca": ("ok", "noca", NOCA, "int"), "rootnoku": ("noku", "ok", NOUSE, "root"), "intnoku": ("ok", "noku", NOUSE, "int"), "rooteku": ("eku", "ok", NOUSE, "root"), "inteku": ("ok", "eku", NOUSE, "int")}
C = dict(zip(SC, par([lambda n=n, v=v: tls_case(n, v[0], v[1]) for n, v in SC.items()])))
T = tls_case("tui", "noca", "ok")
# v0.11.0 起連線錯誤預設重試 10 次（D-106），會超過等待時限；用 docs/usage.md 記載的 CLAUDE_CODE_MAX_RETRIES 降為 1 次，之前的版本會忽略它
refused = Case("refused", {}, env={"CLAUDE_CODE_MAX_RETRIES": "1"}); s = socket.socket(); s.bind(("127.0.0.1", 0)); refused.env["OMMD_BASE_URL"] = "http://127.0.0.1:%d" % s.getsockname()[1]   # 已 bind 未 listen＝拒絕連線
silent = Case("silent", {}, env={"OMMD_MODEL_CONNECT_TIMEOUT_SECS": "2", "CLAUDE_CODE_MAX_RETRIES": "1"}); q = socket.socket(); q.bind(("127.0.0.1", 0)); q.listen(16); silent.env["OMMD_BASE_URL"] = "https://127.0.0.1:%d" % q.getsockname()[1]   # 收連線、不回 TLS 握手
slow = Case("slow", {}, lambda r: {"text": "LATE", "delay": 12}, env={"OMMD_MODEL_READ_TIMEOUT_SECS": "2"})
def tui(): T.tui(); T.wait(PROMPT); time.sleep(1); T.key("hello"); T.wait("not a CA|failed|rror", 25); time.sleep(1); T.scr = T.hist()
par([tui] + [lambda c=c: c.run("-p", "say hi", t=50) for c in list(C.values()) + [refused, silent, slow]], 6)
def msg(c): return " / ".join(l for l in c.err.splitlines() if re.search(r"failed|rror|<-", l)) or c.err[-300:]
c = C["ctl"]; check("0", c.rc == 0 and "STUB-DONE" in c.out and len(c.reqs) == 1, "對照：合格 CA 鏈連線成功，rc=%s stdout=%s" % (c.rc, one(c.out)), "對照組失敗，以下拒絕不足為證：rc=%s %s" % (c.rc, msg(c)))
for n, (r, i, why, who) in SC.items():
    if not why: continue
    c = C[n]; e = c.out + c.err; subj = "D083 %s-%s" % (n, who); line = [l for l in e.splitlines() if why in l]
    print("  [%s] rc=%s HTTP 請求=%d stderr：%s" % (n, c.rc, len(c.reqs), one(msg(c), 600)), flush=True)
    check("2a-" + n, c.rc != 0 and not c.reqs and bool(line), "TLS 拒絕訊息含原因「%s」" % why, "訊息缺原因「%s」" % why)
    check("2b-" + n, any(subj in l for l in line), "同一行含被拒憑證 subject「%s」" % subj, "訊息缺 subject「%s」：%s" % (subj, one(line)))
w = T.scr.replace("\n", ""); check("2-tui", NOCA in w and "D083 tui-root" in w, "互動模式畫面同樣含原因與 subject：" + one(w[max(0, w.find("failed") - 80):], 400), "互動畫面：" + one(T.scr, 600))
for n, c, rx, why in (("refused", refused, r"<- .*[Cc]onnection refused", "一般分支（連線被拒）"), ("silent", silent, r"connect timeout after 2s.*<-", "連線逾時分支"), ("slow", slow, r"read timeout, no data for 2s.*<-", "讀取逾時分支")):
    check("1-" + n, c.rc != 0 and re.search(rx, c.err), "%s：rc=%s %s" % (why, c.rc, one(msg(c), 500)))
finish()
PY
timeout 200 python3 -I "$ROOT/t.py" "$ROOT" "$BIN" </dev/null; rc=$?
tmux -S "$ROOT/t.sock" kill-server 2>/dev/null
exit $rc
