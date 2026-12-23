#!/usr/bin/env bash
# 驗收腳本 D-122（defect；依據 docs/requirements/backlog.md D-122 列、/home/ubuntu/Workspace/oh-my-moda/handoff/RC17-accept-qa.md）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。互動模式滿 3 回合後，使用者輸入的下一行不得遺失。
# 方法沿用 v0.8.0-rc.16 的重現（ommd-sandbox/20261222-205633-rc16-lostline 的 v.py）：python pty 160x40，連送 6 行，
#   四種輸入方式 split（文字與 Enter 分開）／chunk（一次寫出）／chars（逐字）／slow（第 4 行起先等 4 秒）。
# 判定以 stub 實際收到的使用者訊息為準（全部送達、順序不變、各只送一次），不只看畫面。約 50 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for c in python3 git tmux; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset TMUX SSL_CERT_FILE SSL_CERT_DIR HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
export HOME="$SB/D-122-home"; mkdir -p "$HOME"
ROOT="$SB/acc-D-122-$$"; mkdir -p "$ROOT" || exit 2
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
        t = {"text": "allow"} if "permission classifier" in rec["raw"] and not getattr(ANSWER.get(tag), "cls", False) else ANSWER.get(tag, lambda r: {"text": "STUB-DONE"})(rec)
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
VERSION = one(subprocess.run(["timeout", "30", BIN, "--version"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE).stdout.decode())
NEW = (lambda m: m is not None and (m[1] == "0" and (m[2] == "1" or int(m[2]) >= 11) or int(m[1]) > 0))(re.search(r"(\d+)\.(\d+)\.\d+", VERSION))   # v0.11.0 起；main 的產物版號是 0.1.0
print("  ROOT=%s；%s" % (ROOT, VERSION), flush=True)
import fcntl, pty, select, struct, termios
def drive(c, mode, lines):
    """送出 lines；每行等到回覆（一般文字）或 2.5 秒（斜線指令）。回傳 [(行, 有回覆, 該行之後的畫面)]"""
    m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    p = subprocess.Popen(["timeout", "100", BIN], stdin=s, stdout=s, stderr=s, close_fds=True, start_new_session=True, cwd=c.proj, env=dict(c.env, TERM="xterm-256color")); os.close(s)
    raw = bytearray(); res = []
    def pump(t, until=None):
        a = len(raw); e = time.time() + t
        while time.time() < e:
            if select.select([m], [], [], .05)[0]:
                try: raw.extend(os.read(m, 65536))
                except OSError: return False
            if until and until in raw[a:]: return True
        return False
    def send(t):
        if mode == "chars":
            for ch in t: os.write(m, ch.encode()); pump(.08)
            os.write(m, b"\r")
        elif mode == "chunk": os.write(m, (t + "\r").encode())
        else: os.write(m, t.encode()); pump(.3); os.write(m, b"\r")
    pump(3)
    for i, t in enumerate(lines, 1):
        if mode == "slow" and i > 3: pump(4)
        a = len(raw); send(t); hit = pump(2.5) if t.startswith("/") else pump(6, b"STUB-DONE"); pump(.8)
        res.append((t, hit, re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b[78]", "", bytes(raw[a:]).decode("utf-8", "replace")).replace("\r", "")))
    send("/exit"); e = time.time() + 8
    while p.poll() is None and time.time() < e: pump(.2)
    exited = p.returncode == 0
    if not exited: p.terminate()
    put("%s/%s.screen" % (ROOT, c.tag), re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", bytes(raw).decode("utf-8", "replace")))
    return res, exited
def users(c):   # 每個請求新增的最後一則（行）是這次輸入；前面的歷史須與已送出的內容、順序完全一致
    out = []
    for r in c.reqs:
        if NEW:     # D-077：歷史分則送出，user／assistant 交替，助理的回覆也要在原位
            ms = [[m.get("role"), text_of(m.get("content")).strip()] for m in r["req"]["messages"]]; want = [x for u in out for x in (["user", u], ["assistant", "STUB-DONE"])]
            out.append(ms[-1][1] if ms[:-1] == want and ms[-1][0] == "user" else "歷史不符：%s" % ms); continue
        # 舊版把先前對話併在同一則 user 訊息
        ls = r["last"].strip().split("\n"); prev = [x for x in ls[:-1] if x != "STUB-DONE"]
        out.append(ls[-1] if prev == out else "歷史不符：%s" % ls)
    return out
SIX = ["line%d" % i for i in range(1, 7)]; CFG = SIX[:3] + ["/config"] + SIX[4:]
RECAP = {"預設": None, "on": {"sessionRecap": True}, "off": {"sessionRecap": False}}
def six(name, key, mode):
    c = Case("six-%s-%s" % (key, mode), RECAP[name]); r, ex = drive(c, mode, SIX); u = users(c); hits = [h for _, h, _ in r]
    return ("1-%s-%s" % (key, mode), u == SIX and all(hits) and ex, "sessionRecap=%s、%s：6 行回覆 %s；stub 依序收到 %s；/exit 正常結束=%s" % (name, mode, json.dumps(hits), u, ex))
def cfg(name, key, mode):
    c = Case("cfg-%s-%s" % (key, mode), RECAP[name]); r, ex = drive(c, mode, CFG); u = users(c); scr = r[3][2]
    body = [l.strip() for l in scr.split("\n") if l.strip() and l.strip() != "/config" and not re.match(r"^\s*[─>❯]", l) and "esc to" not in l]
    return ("2-%s-%s" % (key, mode), u == SIX[:3] + SIX[4:] and "/config" in scr and len(body) >= 1 and "Unknown" not in scr and ex,
            "sessionRecap=%s、%s：第 4 行 /config 的輸出「%s」；stub 收到 %s（不含 /config）；/exit 正常結束=%s" % (name, mode, " | ".join(body)[:260], u, ex))
jobs = [lambda a=a: six(*a) for a in [("預設", "default", "split"), ("預設", "default", "chunk"), ("預設", "default", "chars"), ("預設", "default", "slow"), ("on", "on", "split"), ("on", "on", "chunk"), ("off", "off", "split"), ("off", "off", "chunk")]]
jobs += [lambda a=a: cfg(*a) for a in [("預設", "default", "split"), ("預設", "default", "chunk"), ("on", "on", "split"), ("off", "off", "split")]]
for i, cond, msg in par(jobs, 6): check(i, cond, msg)
finish()
PY
timeout 200 python3 -I "$ROOT/t.py" "$ROOT" "$BIN" </dev/null; rc=$?
tmux -S "$ROOT/t.sock" kill-server 2>/dev/null
exit $rc
