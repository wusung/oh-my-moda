#!/usr/bin/env bash
# 驗收腳本 D-244（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-327-network-config.md，AC-327-13＝FR-327-14；另加互動模式）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，預設 ommd>。
# 以 127.0.0.1 TLS stub（自簽憑證，經 SSL_CERT_FILE 信任）實測：message_stop 後直接斷線（不送 close_notify）、保持連線 10 秒、message_stop 之前斷線。
# 隔離 HOME：$SB/D-244-home（INCIDENT-claude-json-purge）；假金鑰；不讀 ~/.claude*、~/.moda、~/.ommd。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-244-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
echo "受測執行檔：$BINP；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
TLS="$SB/D-244-tls"; mkdir -p "$TLS"
printf 'subjectAltName=IP:127.0.0.1\nbasicConstraints=CA:FALSE\nkeyUsage=digitalSignature,keyEncipherment\nextendedKeyUsage=serverAuth\n' > "$TLS/leaf.ext"
printf 'basicConstraints=critical,CA:TRUE\nkeyUsage=critical,keyCertSign,cRLSign\n' > "$TLS/ca.ext"
( timeout 60 openssl req -x509 -newkey rsa:2048 -nodes -keyout "$TLS/ca.key" -out "$TLS/ca.pem" -days 2 -subj /CN=d244-test-ca -addext basicConstraints=critical,CA:TRUE -addext keyUsage=critical,keyCertSign,cRLSign \
  && timeout 60 openssl req -newkey rsa:2048 -nodes -keyout "$TLS/key.pem" -out "$TLS/leaf.csr" -subj /CN=127.0.0.1 \
  && timeout 60 openssl x509 -req -in "$TLS/leaf.csr" -CA "$TLS/ca.pem" -CAkey "$TLS/ca.key" -CAcreateserial -out "$TLS/cert.pem" -days 2 -extfile "$TLS/leaf.ext" ) >/dev/null 2>&1 || { echo "FAIL 0 產生測試 CA 與憑證失敗"; exit 1; }
python3 -I - "$SB" "$BINP" "$TLS/ca.pem" "$TLS/cert.pem" "$TLS/key.pem" <<'PY'
import json, os, re, secrets, shlex, shutil, socket, ssl, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
SB, BINP, CA, CERT, KEY = sys.argv[1:6]
ROOT = os.path.join(os.path.abspath(SB), "d244-" + secrets.token_hex(3)); os.makedirs(ROOT)
SOCK = ROOT + "/t.sock"; MODEL = "d244-m"; REPLY = "D244-REPLY-OK"
# 例外／中斷／逾時也關掉本次私有 socket 的 tmux server（remain-on-exit 會讓它永久存活）
import atexit, signal
_QA_PID = os.getpid()
def _qa_kill_tmux():
    if os.getpid() == _QA_PID:
        subprocess.run(["tmux", "-S", SOCK, "kill-server"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
atexit.register(_qa_kill_tmux)
def _qa_on_signal(num, frame):
    _qa_kill_tmux()
    os._exit(128 + num)
for _s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
    if signal.getsignal(_s) != signal.SIG_IGN:
        signal.signal(_s, _qa_on_signal)
FAILS = []; MODE = {}; REQS = {}; LOCK = threading.Lock()
def one(s, n=700): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, msg):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(msg)), flush=True)
    if not cond: FAILS.append(i)
def info(i, msg): print("INFO %s %s" % (i, one(msg)), flush=True)

CTX = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); CTX.load_cert_chain(CERT, KEY)
def sse(cut):
    ev = [("message_start", {"message": {"id": "msg_x", "type": "message", "role": "assistant", "model": MODEL, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
          ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
          ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": REPLY}}),
          ("content_block_stop", {"index": 0}),
          ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
          ("message_stop", {})]
    if cut == "before_stop": ev = ev[:-2]          # 結束事件之前斷線
    return ev
def handle(conn):
    try:
        tls = CTX.wrap_socket(conn, server_side=True)
        buf = b""
        while b"\r\n\r\n" not in buf:
            d = tls.recv(65536)
            if not d: return
            buf += d
        head, rest = buf.split(b"\r\n\r\n", 1)
        m = re.search(rb"(?i)content-length:\s*(\d+)", head); n = int(m.group(1)) if m else 0
        while len(rest) < n: rest += tls.recv(65536)
        line = head.split(b"\r\n")[0].decode("latin-1"); path = line.split(" ")[1]; tag = path.split("/")[1]
        if "/v1/models" in path:
            b = json.dumps({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False}).encode()
            tls.sendall(b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: %d\r\nconnection: close\r\n\r\n" % len(b) + b)
            tls.close(); return
        mode = MODE[tag]
        with LOCK: REQS[tag].append({"t": time.time(), "path": path})
        tls.sendall(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n")
        t_stop = None
        for e, d in sse(mode["cut"]):
            tls.sendall(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode())
            if e == "message_stop": t_stop = time.time()
        with LOCK: REQS[tag][-1]["t_stop"] = t_stop
        if mode.get("hold"): time.sleep(10)
        tls.close()   # 不呼叫 unwrap：不送 TLS close_notify，直接關閉 TCP
    except (ssl.SSLError, OSError):
        try: conn.close()
        except OSError: pass
LS = socket.socket(); LS.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); LS.bind(("127.0.0.1", 0)); LS.listen(16)
PORT = LS.getsockname()[1]
def accept_loop():
    while True:
        c, _ = LS.accept(); threading.Thread(target=handle, args=(c,), daemon=True).start()
threading.Thread(target=accept_loop, daemon=True).start()

def env_for(tag):
    home = os.path.join(ROOT, tag, "home"); proj = os.path.join(ROOT, tag, "proj"); tmp = os.path.join(ROOT, tag, "tmp")
    for p in (home + "/.ommd", proj, tmp): os.makedirs(p, exist_ok=True)
    return home, proj, tmp, {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TERM": "xterm-256color", "SHELL": "/bin/bash",
            "OMMD_API_KEY": "d244-fake-" + secrets.token_hex(6), "OMMD_BASE_URL": "https://127.0.0.1:%d/%s" % (PORT, tag), "OMMD_MODEL": MODEL,
            "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": tmp, "SSL_CERT_FILE": CA, "NO_PROXY": "127.0.0.1", "no_proxy": "127.0.0.1"}

def run_p(tag, cut, hold=False):
    MODE[tag] = {"cut": cut, "hold": hold}; REQS[tag] = []
    home, proj, tmp, env = env_for(tag)
    t0 = time.time()
    try:
        p = subprocess.run([BINP, "-p", "go"], cwd=proj, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=50)
        rc, out, err = p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
    except subprocess.TimeoutExpired:
        rc, out, err = "逾時", "", ""
    t1 = time.time()
    r = REQS[tag]; ts = [x.get("t_stop") for x in r if x.get("t_stop")]
    return {"rc": rc, "out": out, "err": err, "n": len([x for x in r if "/v1/messages" in x["path"]]), "t_exit": t1, "t_stop": ts[-1] if ts else None, "t0": t0}

def tm(*a): return subprocess.run(["tmux", "-u", "-S", SOCK, "-f", "/dev/null", *a], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")

def main():
    with ThreadPoolExecutor(3) as ex:
        f1 = ex.submit(run_p, "s1", "full")
        f2 = ex.submit(run_p, "s2", "full", True)
        f3 = ex.submit(run_p, "s3", "before_stop")
        r1, r2, r3 = f1.result(), f2.result(), f3.result()
    check("1", r1["rc"] == 0 and REPLY in r1["out"] and r1["n"] == 1,
          "message_stop 後直接斷線（無 close_notify）：-p exit=%s；回覆顯示=%s；模型請求數=%s（應為 1）；stderr=%s" % (r1["rc"], REPLY in r1["out"], r1["n"], one(r1["err"], 200)))
    dt = (r2["t_exit"] - r2["t_stop"]) if r2["t_stop"] else None
    check("2", r2["rc"] == 0 and REPLY in r2["out"] and dt is not None and dt <= 2.0 and r2["n"] == 1,
          "message_stop 後保持連線 10 秒：-p exit=%s；回覆顯示=%s；message_stop 到結束 %.2f 秒（應 ≤2）；請求數=%s" % (r2["rc"], REPLY in r2["out"], dt or -1, r2["n"]))
    check("3", r3["rc"] != 0 and REPLY not in r3["out"],
          "message_stop 之前斷線：-p exit=%s（應非 0）；回覆顯示=%s（應否）；stderr=%s" % (r3["rc"], REPLY in r3["out"], one(r3["err"], 300)))
    # 互動模式：message_stop 後直接斷線
    tag = "i1"; MODE[tag] = {"cut": "full", "hold": False}; REQS[tag] = []
    home, proj, tmp, env = env_for(tag)
    sess = tag
    cmd = " ".join(["env", "-i", *["%s=%s" % kv for kv in env.items()], "timeout", "90", BINP])
    tm("new-session", "-d", "-s", sess, "-x", "120", "-y", "40", "-c", proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    end = time.time() + 25; ready = False
    while time.time() < end:
        if "❯" in tm("capture-pane", "-p", "-J", "-S", "-", "-t", sess): ready = True; break
        time.sleep(0.2)
    tm("send-keys", "-t", sess, "-l", "go"); tm("send-keys", "-t", sess, "Enter")
    end = time.time() + 20; scr = ""
    while time.time() < end:
        scr = tm("capture-pane", "-p", "-J", "-S", "-", "-t", sess)
        if REPLY in scr: break
        time.sleep(0.2)
    time.sleep(3); scr = tm("capture-pane", "-p", "-J", "-S", "-", "-t", sess)
    tm("send-keys", "-t", sess, "-l", "/exit"); tm("send-keys", "-t", sess, "Enter")
    err_shown = bool(re.search(r"(?i)error|錯誤|exit", "".join(scr.splitlines()[-3:]))) and REPLY not in scr
    n = len([x for x in REQS[tag] if "/v1/messages" in x["path"]])
    tm("kill-server")
    check("4", ready and REPLY in scr and not re.search(r"(?i)\berror\b|錯誤", scr) and n == 1,
          "互動模式，message_stop 後直接斷線：就緒=%s；回覆顯示=%s；畫面含 error／錯誤=%s；請求數=%d（應 1）" % (ready, REPLY in scr, bool(re.search(r"(?i)\berror\b|錯誤", scr)), n))
    subprocess.run(["tmux", "-S", SOCK, "kill-server"], stderr=subprocess.DEVNULL)
    shutil.rmtree(os.path.join(ROOT, "_"), True)
    print("FAILS:", FAILS, flush=True)
    sys.exit(1 if FAILS else 0)
main()
PY
rc=$?
exit $rc
