#!/usr/bin/env bash
# 驗收腳本 D-195（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md，AC-207-16）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 作法：PTY（tmux 私有 socket，每情境一個 session，標籤 q195<情境>）＋127.0.0.1 stub 模型；畫面用 capture-pane 還原後逐項比對。
# 不含 AC-207-16 的 /rename 一項（SA-115 驗收，2026-12-23 PM 裁決）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-195-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ROOT=$(mktemp -d "$SB/acc-D195-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import http.server, json, os, re, secrets, subprocess, sys, threading, time, unicodedata
ROOT, BIN = sys.argv[1:3]
MODEL = "d195-model"; KEY = "d195-" + secrets.token_hex(10); LOCK = threading.Lock()
DELAY = {"slow": 14}

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        last = ""
        for m in req.get("messages", []):
            if m.get("role") == "user":
                c = m.get("content")
                if isinstance(c, str): last = c
                elif isinstance(c, list):
                    t = [b.get("text", "") for b in c if isinstance(b, dict) and b.get("type") == "text"]
                    if t: last = t[-1]
        if "SLOW" in last: time.sleep(DELAY["slow"])
        blk = {"type": "text", "text": "D195-STUB-REPLY"}
        if not req.get("stream"):
            return self._json({"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [blk], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}), ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": blk["text"]}}), ("content_block_stop", {"index": 0}),
                     ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        self.close_connection = True

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]

def width(s): return sum(2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in s)
def tm(sock, *a): return subprocess.run(["tmux", "-L", sock, *a], capture_output=True, text=True)
def cap(sock, esc=False):
    return tm(sock, "capture-pane", "-p", *(["-e"] if esc else []), "-t", "s").stdout.split("\n")

class Sess:
    def __init__(self, tag, cols, rows, args, slow_ok=True):
        self.sock = "q195" + tag; self.cols = cols
        d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"
        os.makedirs(home + "/.ommd", exist_ok=True); os.makedirs(proj, exist_ok=True); os.makedirs(d + "/tmpd", exist_ok=True)
        open(home + "/.ommd/settings.json", "w").write(json.dumps({}))
        tm(self.sock, "kill-server")
        envs = {"PATH": os.environ["PATH"], "SHELL": "/bin/bash", "TERM": "xterm-256color", "LANG": "C.UTF-8", "HOME": home,
                "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": MODEL, "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": d + "/tmpd"}
        cmd = "exec " + BIN + " " + " ".join(args) + "; sleep 60"
        tm(self.sock, "-f", "/dev/null", "new-session", "-d", "-s", "s", "-x", str(cols), "-y", str(rows), "-c", proj,
           "env -i " + " ".join("%s=%s" % kv for kv in envs.items()) + " bash -c '" + cmd + "'")
        self.wait_ready(); time.sleep(3)
    def wait_ready(self, t=25):
        t0 = time.time()
        while time.time() - t0 < t:
            if any(l.startswith("❯") for l in self.lines()): time.sleep(0.5); return
            time.sleep(0.5)
    def lines(self): return [l.rstrip() for l in cap(self.sock)]
    def text(self): return "\n".join(cap(self.sock))
    def send(self, s, enter=True, wait=1.5):
        tm(self.sock, "send-keys", "-t", "s", "-l", s); time.sleep(0.8)
        if enter: tm(self.sock, "send-keys", "-t", "s", "C-m")
        time.sleep(wait)
    def key(self, k, wait=1.0):
        tm(self.sock, "send-keys", "-t", "s", k); time.sleep(wait)
    def frame(self):
        """回傳 (上分隔線, 輸入列們, 下分隔線)：取畫面最下方的輸入框（上分隔線、❯ 列、整列 ─ 的下分隔線）"""
        L = self.lines(); n = len(L)
        for k in range(n - 2, -1, -1):
            if L[k].endswith("─") and L[k + 1].startswith("❯"):
                j = k + 1
                while j < n and not re.fullmatch(r"─+", L[j]): j += 1
                if j < n: return L[k], [x for x in L[k + 1:j]], L[j]
        return None, [], None
    def kill(self): tm(self.sock, "kill-server")

def line_ok_full(l, cols): return l is not None and re.fullmatch(r"─+", l) is not None and width(l) == cols
rows_out = []
def rec(i, ok, desc): rows_out.append((i, ok, desc)); print(("PASS" if ok else "FAIL"), i, desc, flush=True)

# 1：100 欄、--name D-154-swe-ommd
s = Sess("a", 100, 30, ["--name", "D-154-swe-ommd"])
top, inp, bot = s.frame(); full = s.text()
m = re.fullmatch(r"─+ D-154-swe-ommd ─", top or "")
ok1 = bool(m) and width(top) == 100 and bool(inp) and inp[0].startswith("❯") and bot is not None and re.fullmatch(r"─+", bot) is not None and "[D-154-swe-ommd]" not in full
rec("1", ok1, "100 欄 --name：上分隔線=%r 寬=%s；輸入列=%r；下分隔線=%r；畫面含 [名稱]=%s" % (top, width(top or ""), inp[:1], bot, "[D-154-swe-ommd]" in full))
title = tm(s.sock, "display", "-p", "-t", "s", "#{pane_title}").stdout.strip()
rec("1t", "D-154-swe-ommd" in title, "終端標題（pane_title）=%r（AC-056-03）" % title)
s.kill()

# 2：沒有名稱
s = Sess("b", 100, 30, [])
top, inp, bot = s.frame()
rec("2", line_ok_full(top, 100) and line_ok_full(bot, 100) and bool(inp) and inp[0].startswith("❯"), "無名稱：上=%r 下=%r 輸入列=%r" % (top, bot, inp[:1]))
s.kill()

# 3：--name work；/clear、/clear done、/resume done
s = Sess("c", 100, 30, ["--name", "work"])
t0, _, _ = s.frame(); pre = t0 is not None and t0.endswith(" work ─")
s.send("/clear", wait=2.5); t1, _, _ = s.frame(); a = t1 is not None and t1.endswith(" work ─")
s.send("/clear done", wait=2.5); t2, _, _ = s.frame(); b = line_ok_full(t2, 100)
s.send("/resume done", wait=3); t3, _, _ = s.frame(); c = t3 is not None and t3.endswith(" done ─")
rec("3", pre and a and b and c, "--name work 啟動=%r；/clear 後=%r；/clear done 後=%r；/resume done 後=%r" % (t0, t1, t2, t3))
s.kill()

# 4：兩行輸入
s = Sess("d", 100, 30, ["--name", "D-154-swe-ommd"])
top0, _, _ = s.frame()
tm(s.sock, "set-buffer", "line1\nline2")
tm(s.sock, "paste-buffer", "-p", "-t", "s"); time.sleep(2.0)
top1, inp, bot = s.frame()
rec("4", top1 == top0 and len(inp) >= 2 and inp[0] == "❯ line1" and inp[1] == "  line2", "兩行輸入：上分隔線不變=%s；輸入列=%r" % (top1 == top0, inp[:3]))
s.kill()

# 5：縮到 60 欄
s = Sess("e", 60, 30, ["--name", "D-154-swe-ommd"])
top, inp, bot = s.frame()
rec("5", bool(top) and top.endswith(" D-154-swe-ommd ─") and width(top) == 60, "60 欄 --name：上分隔線=%r 寬=%s" % (top, width(top or "")))
s.kill()

# 6：40 欄、名稱超過 37 欄
LONG = "D-154-swe-ommd-with-a-very-long-session-name-xyz"
s = Sess("f", 40, 30, ["--name", LONG])
top, inp, bot = s.frame()
rec("6", bool(top) and top.endswith("… ─") and width(top) == 40, "40 欄、名稱寬 %d：上分隔線=%r 寬=%s" % (width(LONG), top, width(top or "")))
s.kill()

# 7：工作中
s = Sess("g", 100, 30, ["--name", "D-154-swe-ommd"]); time.sleep(3)
s.send("SLOW hi", wait=3.0)
top, inp, bot = s.frame()
scr = s.text(); busy = "SLOW hi" in scr and "D195-STUB-REPLY" not in scr   # 已送出、回覆未到＝確實在工作中
ok7 = busy and bool(top) and re.fullmatch(r"─+ D-154-swe-ommd ─", top) is not None and width(top) == 100 and bool(inp) and inp[0].startswith("❯") and bot is not None and re.fullmatch(r"─+", bot) is not None
rec("7", ok7, "工作中（stub 延遲 %ss，已送出且回覆未到=%s）：上=%r；輸入列=%r；下=%r" % (DELAY["slow"], busy, top, inp[:1], bot))
s.kill()
print("END", sum(1 for _, ok, _ in rows_out if ok), "/", len(rows_out))
sys.exit(0 if all(ok for _, ok, _ in rows_out) else 1)
PY
timeout 400 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
