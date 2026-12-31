#!/usr/bin/env bash
# 驗收腳本 D-283（REQ：backlog D-286/上方 D-283 列，REQ-316 FR-316-02／03、AC-316-04；D-218 Redo 子單）。
# 驗收條件：詢問中按方向鍵或 Alt+x 後，答案不得被判無效；↑↓Alt+x 後輸入 n：詢問仍在、不出現
#   "Please enter 'y' for yes or 'n' for no."、n 能拒絕（回合中斷）、標記檔不存在。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，預設 ommd>（需 tmux；舊版基準 bin 不存在，AC-316-06 舊版對比 SKIP）
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

export HOME="$SB/D-283-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1
cd "$SB" || exit 2
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
echo "受測執行檔：$BINP；$("$BINP" --version </dev/null 2>&1 | head -1)"
for c in python3 tmux; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done

python3 -I - "$SB" "$BINP" <<'PY'
import http.server, json, os, re, secrets, shlex, subprocess, sys, threading, time
SB, BINP = sys.argv[1:3]
ROOT = os.path.join(os.path.abspath(SB), "d283-" + secrets.token_hex(3)); os.makedirs(ROOT)
SOCK = ROOT + "/t.sock"; MODEL = "d283-m"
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
FAILS = []; REQS = {}; LOCK = threading.Lock()
def one(s, n=300): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, msg):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(msg)), flush=True)
    if not cond: FAILS.append(i)
def info(i, msg): print("INFO %s %s" % (i, one(msg)), flush=True)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]
        with LOCK: REQS.setdefault(tag, []).append(req)
        msgs = req.get("messages") or []
        last = msgs[-1].get("content") if msgs else ""
        text = last if isinstance(last, str) else "\n".join(b.get("text","") for b in last if isinstance(b, dict) and b.get("type") == "text")
        if re.search(r"(?m)^go\s*$", text):
            blocks = [("tool", "bash", {"command": "touch m1"})]
        else:
            blocks = [("text", "D283-DONE")]
        content = [({"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": b[1], "input": b[2]}) if b[0] == "tool" else {"type": "text", "text": b[1]} for b in blocks]
        self._json({"id": "msg_x", "type": "message", "role": "assistant", "model": MODEL, "content": content,
                    "stop_reason": "tool_use" if blocks[0][0] == "tool" else "end_turn", "stop_sequence": None,
                    "usage": {"input_tokens": 1, "output_tokens": 1}})
SRV = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); SRV.daemon_threads = True
threading.Thread(target=SRV.serve_forever, daemon=True).start(); URL = "http://127.0.0.1:%d" % SRV.server_address[1]
WRAP = ROOT + "/wrap.py"
open(WRAP, "w").write('''import json, subprocess, sys
out, argv = sys.argv[1], sys.argv[2:]
p = subprocess.run(argv)
json.dump({"rc": p.returncode}, open(out, "w"))
''')
def tm(*a): return subprocess.run(["tmux", "-u", "-S", SOCK, "-f", "/dev/null", *a], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")
def screen(tag): return tm("capture-pane", "-p", "-J", "-S", "-", "-t", tag)
def keysend(tag, *ks):
    for k in ks:
        if isinstance(k, float): time.sleep(k)
        elif k.startswith("L:"): tm("send-keys", "-t", tag, "-l", k[2:])
        else: tm("send-keys", "-t", tag, k)
def wait_for(tag, pred, t=15):
    end = time.time() + t
    while True:
        s = screen(tag)
        if pred(s): return True, s
        if time.time() >= end: return False, s
        time.sleep(0.1)
def pcount(s): return s.count("Do you want to proceed?")
def nreq(tag): return len(REQS.get(tag, []))
def marks(proj): return {i: os.path.exists(proj + "/m%d" % i) for i in (1,)}
def start(tag, binp, cols=120, rows=40):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"
    for p in (home + "/.ommd", proj): os.makedirs(p, exist_ok=True)
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TERM": "xterm-256color", "SHELL": "/bin/bash",
           "OMMD_API_KEY": "d283-fake-" + secrets.token_hex(6), "OMMD_BASE_URL": URL + "/" + tag, "OMMD_MODEL": MODEL,
           "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": d + "/tmp"}
    os.makedirs(d + "/tmp", exist_ok=True)
    cmd = shlex.join(["env", "-i", *["%s=%s" % kv for kv in env.items()], "python3", "-I", WRAP, d + "/exit.json", binp])
    tm("new-session", "-d", "-s", tag, "-x", str(cols), "-y", str(rows), "-c", proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    return d, proj
def new(tag, binp=None):
    REQS[tag] = []
    d, proj = start(tag, binp or BINP)
    ok, _ = wait_for(tag, lambda s: "❯" in s, 25)
    return d, proj, ok
def finish(tag, d):
    end = time.time() + 15; sent = False
    while time.time() < end:
        if os.path.exists(d + "/exit.json"): return json.load(open(d + "/exit.json"))
        if not sent and "❯" in screen(tag): keysend(tag, "L:/exit", "Enter"); sent = True
        time.sleep(0.2)
    return None

def case_a4(tag="a4", binp=None):
    """D-218 a4：↑↓Alt+x 後輸入 n：詢問仍在、無 Please enter、n 能拒絕、標記檔不存在。"""
    d, proj, ok = new(tag, binp)
    if not ok:
        check("4", False, "起始失敗：就緒=%s" % ok); return d
    keysend(tag, "L:go", "Enter")
    up, s = wait_for(tag, lambda s: pcount(s) >= 1, 20)
    if not up:
        check("4", False, "詢問未出現"); finish(tag, d); return d
    # 方向鍵與 Alt+x（ESC 與 [A 同一次寫入，避免 tmux 子行程間隔）
    keysend(tag, "Up", 0.3, "Down", 0.3, "M-x", 0.3)
    tm("send-keys", "-t", tag, "-l", "\x1b[A")
    time.sleep(1.5)
    s = screen(tag)
    still = pcount(s) == 1 and "Interrupted" not in s
    please = "Please enter" in s
    mk = marks(proj)
    n0 = nreq(tag)
    # 新版：2＝No（數字鍵直接作答，中斷回合）
    keysend(tag, "L:2")
    intr, s2 = wait_for(tag, lambda s: "Interrupted" in s, 15)
    time.sleep(2); mk2 = marks(proj); n2 = nreq(tag); rec = finish(tag, d)
    check("4", still and not please and intr and not mk2[1] and n2 == n0,
          "詢問仍在=%s；無 Please enter=%s；Interrupted=%s；標記 m1=%s（應無）；請求數 %d→%d（應不增）" % (
              still, not please, intr, mk2[1], n0, n2))
    info("4ev", "方向鍵後畫面尾：" + repr(s[-160:]) + "；2 後：" + repr(s2[s2.find("Do you want"):][:160]) if "Do you want" in s2 else repr(s2[-120:]))
    return d

def main():
    d = case_a4()
    try: subprocess.run(["tmux", "-S", SOCK, "kill-server"], stderr=subprocess.DEVNULL)
    except Exception: pass
    print("FAILS:", FAILS, flush=True)
    shutil_rmtree = None
    import shutil; shutil.rmtree(ROOT, True)
    sys.exit(1 if FAILS else 0)
main()
PY
rc=$?
exit $rc
