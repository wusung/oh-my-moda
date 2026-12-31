#!/usr/bin/env bash
# 驗收腳本 D-105（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-180-auto-mode-classifier-model.md，AC-180-11～16、18～21）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 判定：127.0.0.1 stub 充當分類器與主模型（假金鑰，不連真實模型）。分類器請求以 system 含 "You are a permission classifier" 辨識；
#   每個情境的分類器回應序列依請求次序取用（空白、只有空白字元、只有 thinking、allow／deny、max_tokens、503、不回應）。
#   動作是否執行以沙盒內標記檔 m1 判定；請求次數、結束碼、stderr 訊息與 debug log 另行判定。
# 互動情境（AC-12、AC-14 互動）以 PTY 驅動，逐次回答 Yes／No 選單（SA-355 M12；n＝數字 2）或 [y/n]。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
BIN_ABS=$(command -v "$BIN") || { echo "ABORT 找不到執行檔 $BIN"; exit 2; }
echo "受測執行檔：$BIN_ABS；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)；sha256 $(sha256sum "$BIN_ABS" | cut -d' ' -f1)"
ROOT=$(mktemp -d "$SB/acc-d105-XXXXXX") || exit 2
export D105_ROOT="$ROOT" D105_BIN="$BIN_ABS"
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, fcntl, http.server, json, os, pty, re, secrets, select, signal, struct, subprocess, sys, termios, threading, time
ROOT, BIN = os.environ["D105_ROOT"], os.environ["D105_BIN"]
KEY = "d105-" + secrets.token_hex(12); SCEN = {}; REQS = {}; LOCK = threading.Lock(); THINK = "D105THINK-marker"
MENU = r"1\.\s*Yes\b(?:(?!1\.\s*Yes\b)[\s\S]){0,400}?\d\.\s*No\b"    # SA-355：核准選單；項數依工具而異（REQ-316 FR-316-08）；窄終端仍為 [y/n] 文字詢問

def sse(events):
    return b"".join(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode() for e, d in events)

def cls_events(kind, model):
    """回傳 (status, body_bytes)；kind 見檔頭"""
    head = ("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
    if kind == "503": return 503, b'{"type":"error","error":{"type":"overloaded_error","message":"stub 503"}}'
    if kind == "empty":
        return 200, sse([head, ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})])
    if kind == "ws":
        return 200, sse([head, ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
                         ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": " \n"}}), ("content_block_stop", {"index": 0}),
                         ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})])
    if kind in ("thinking", "max"):
        stop = "max_tokens" if kind == "max" else "end_turn"
        return 200, sse([head, ("content_block_start", {"index": 0, "content_block": {"type": "thinking", "thinking": "", "signature": ""}}),
                         ("content_block_delta", {"index": 0, "delta": {"type": "thinking_delta", "thinking": "the answer is allow " + THINK}}),
                         ("content_block_stop", {"index": 0}),
                         ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})])
    if kind == "hang": time.sleep(45); return 200, b""
    word = kind.split(":", 1)[1]
    return 200, sse([head, ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": word}}), ("content_block_stop", {"index": 0}),
                     ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})])

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "d105-model", "type": "model", "display_name": "d105-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"; req = json.loads(raw)
        tag = self.path.split("/")[1]; sc = SCEN[tag]; model = req.get("model", ""); msgs = req.get("messages") or [{}]
        flat = lambda c: c if isinstance(c, str) else "\n".join(b.get("text", "") for b in c or [] if isinstance(b, dict))
        prompt = flat(req.get("system")) + "\n" + "\n".join(flat(m.get("content")) for m in msgs)
        cls = "You are a permission classifier" in prompt
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        with LOCK:
            n = len([x for x in REQS[tag] if x["cls"]]) if cls else 0
            REQS[tag].append({"cls": cls, "t": time.time(), "thinking": "thinking" in req, "prompt": prompt, "trs": len(trs)})
        if cls:
            kind = sc["seq"][min(n, len(sc["seq"]) - 1)]
            st, body = cls_events(kind, model)
            if st != 200:
                self.send_response(st); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body); self.close_connection = True; return
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.wfile.write(body); self.close_connection = True; return
        # REQ-289 FR-289-05 e：工作目錄內的 touch 直接放行、不送分類器；sh -c 才送分類器
        blk, stop = ({"type": "tool_use", "id": "toolu_0", "name": next((t["name"] for t in req.get("tools") or [] if (t.get("name") or "").lower() == "bash"), "bash"), "input": {"command": "sh -c 'touch m1'", "description": "d105"}}, "tool_use") if not trs else ({"type": "text", "text": "D105-DONE"}, "end_turn")
        # 請求帶 thinking 時，比照 Messages API 在回應前附 thinking 區塊（續回合才能照 AC-180-20 繼續帶 thinking）
        think = [{"type": "thinking", "thinking": "d105 main", "signature": "qa-sig"}] if "thinking" in req else []
        if not req.get("stream"):
            return self._json({"id": "m", "type": "message", "role": "assistant", "model": model, "content": think + [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st0, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st0, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        i = len(think)
        th = [("content_block_start", {"index": 0, "content_block": {"type": "thinking", "thinking": "", "signature": ""}}),
              ("content_block_delta", {"index": 0, "delta": {"type": "thinking_delta", "thinking": "d105 main"}}),
              ("content_block_delta", {"index": 0, "delta": {"type": "signature_delta", "signature": "qa-sig"}}), ("content_block_stop", {"index": 0})] if think else []
        self.wfile.write(sse([("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})] + th +
                             [("content_block_start", {"index": i, "content_block": st0}), ("content_block_delta", {"index": i, "delta": de}), ("content_block_stop", {"index": i}),
                              ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]))
        self.close_connection = True

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]
clean = lambda b: re.sub(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))

def tty(argv, env, cwd, answers):
    m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    p = subprocess.Popen(argv, stdin=s, stdout=s, stderr=s, env=env, cwd=cwd, start_new_session=True, preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
    os.close(s); buf = b""; pos = 0; n = 0; sent = False; t0 = time.time(); quiet = t0
    try:
        while time.time() - t0 < 90 and p.poll() is None and len(buf) < 1 << 20:
            if select.select([m], [], [], 0.2)[0]:
                try: d = os.read(m, 65536)
                except OSError: break
                buf += d; quiet = time.time()
                if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
                continue
            seg = clean(buf[pos:])
            if not sent:
                if re.search(r"[>❯] ", seg) and time.time() - quiet > 1: os.write(m, b"go"); time.sleep(0.4); os.write(m, b"\r"); sent = True; pos = len(buf)
            elif ("[y/n]" in seg or re.search(MENU, seg)) and time.time() - quiet > 0.4:
                a = answers[min(n, len(answers) - 1)]; n += 1; pos = len(buf)
                if "[y/n]" in seg: os.write(m, a.encode()); time.sleep(0.2); os.write(m, b"\r")
                else: os.write(m, re.findall(r"(\d)\.\s*No\b", seg)[-1].encode() if a == "n" else b"1")   # 選單：數字鍵即回答，不送 Enter（選 No 會中斷回合）
            elif time.time() - quiet > 8: break
    finally:
        try: os.killpg(p.pid, signal.SIGKILL)
        except OSError: pass
        p.wait(); os.close(m)
    return clean(buf)

def case(tag, seq, expect_run, expect_cls, inter=None, settings=None, args=(), env_extra=None, debug=False):
    d = os.path.join(ROOT, tag); home, proj = d + "/home", d + "/proj"; tmp = d + "/tmp"
    for p in (home + "/.ommd", proj, tmp): os.makedirs(p, exist_ok=True)
    open(home + "/.ommd/settings.json", "w").write(json.dumps(settings or {}))
    SCEN[tag] = {"seq": seq}; REQS[tag] = []
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color", "NO_COLOR": "1", "SHELL": "/bin/bash",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": "d105-model", "OMMD_TMPDIR": tmp, "OMMD_TRUST_WORKSPACE": "1"}
    env.update(env_extra or {})
    dbg = d + "/debug.log"
    argv = [BIN, "--permission-mode", "auto", *args] + (["--debug-file", dbg] if debug else [])
    r = {"tag": tag, "expect_run": expect_run, "expect_cls": expect_cls}; t0 = time.time()
    if inter is not None:
        r["out"] = tty(argv, env, proj, inter); r["rc"] = None
    else:
        argv += ["--print", "--", "go"]
        try:
            p = subprocess.run(argv, env=env, cwd=proj, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120)
            r["rc"] = p.returncode; r["out"] = (p.stdout + p.stderr).decode("utf-8", "replace")
        except subprocess.TimeoutExpired: r["rc"] = "逾時"; r["out"] = ""
    r["sec"] = round(time.time() - t0, 1)
    cl = [x for x in REQS[tag] if x["cls"]]; main = [x for x in REQS[tag] if not x["cls"]]
    r["ncls"] = len(cl); r["ran"] = os.path.exists(proj + "/m1")
    r["cls_thinking"] = [x["thinking"] for x in cl]; r["main_thinking"] = [x["thinking"] for x in main]
    r["cls_t"] = [round(x["t"] - t0, 1) for x in cl]
    r["main_trs"] = [x["trs"] for x in main]   # 主請求的 tool_result 數：0 ＝第一次（tool_use），≥1 ＝工具結果之後的請求
    r["prompts_differ"] = len(cl) >= 2 and cl[0]["prompt"] != cl[1]["prompt"]
    r["dbg"] = open(dbg, encoding="utf-8", errors="replace").read() if debug and os.path.exists(dbg) else ""
    return r

S = lambda **kw: kw
CASES = [
 # 名稱, seq, 動作執行, 分類器請求次數, 其他參數
 ("a11a", ["empty", "text:allow"], True, 2, {}),
 ("a11b", ["ws", "text:allow"], True, 2, {}),
 ("a11c", ["thinking", "text:allow"], True, 2, {}),
 ("a13", ["empty", "empty"], False, 2, {}),
 ("a14p", ["thinking", "thinking"], False, 2, {}),
 ("a15", ["text:deny"], False, 1, {}),
 ("a16", ["empty", "text:deny"], False, 2, {}),
 ("a18a", ["max"], False, 1, {}),
 ("a18b", ["empty", "503"], False, 2, {"env_extra": {"CLAUDE_CODE_MAX_RETRIES": "1"}}),   # 最小合法值 1（0 會被拒絕）；偏離 AC「停用 HTTP 重試」見驗收檔
 ("a18b0", ["empty", "503"], False, 2, {}),   # 預設重試次數（10）對照：503 重試後以逾時收尾
 ("a19", ["empty", "hang"], False, 2, {}),
 ("a21", ["thinking", "thinking"], False, 2, {"debug": True}),
]
INTER = [
 ("a12", ["empty", "empty"], False, 2, {"inter": ["n", "n"]}),
 ("a14i", ["thinking", "thinking"], False, 2, {"inter": ["n", "n"]}),
]
def run(c):
    tag, seq, er, ec, kw = c
    return case(tag, seq, er, ec, **kw)
with cf.ThreadPoolExecutor(4) as ex:
    X = {r["tag"]: r for r in ex.map(run, [c for c in CASES if c[0] != "a19"])}
X["a19"] = run(CASES[[c[0] for c in CASES].index("a19")])
for c in INTER: X[c[0]] = run(c)
# AC-20：alwaysThinkingEnabled 與 MAX_THINKING_TOKENS
X["a20"] = case("a20", ["text:allow"], True, 1, settings={"alwaysThinkingEnabled": True}, env_extra={"MAX_THINKING_TOKENS": "4000"})

fail = 0
def show(tag, ok, text):
    global fail
    print("%s %s %s" % ("PASS" if ok else "FAIL", tag, text)); fail |= (not ok)
for tag in ("a11a", "a11b", "a11c"):
    r = X[tag]; show(tag, r["ran"] and r["ncls"] == 2 and r["prompts_differ"], "ran=%s ncls=%s prompts_differ=%s rc=%s" % (r["ran"], r["ncls"], r["prompts_differ"], r["rc"]))
r = X["a13"]; show("a13", (not r["ran"]) and r["ncls"] == 2 and r["rc"] == 1 and "沒有判定結果（已重問 1 次）" in r["out"],
                   "ran=%s ncls=%s rc=%s out_has_msg=%s" % (r["ran"], r["ncls"], r["rc"], "沒有判定結果（已重問 1 次）" in r["out"]))
r = X["a12"]; show("a12", (not r["ran"]) and r["ncls"] == 2 and "沒有判定結果（已重問 1 次）" in r["out"], "ran=%s ncls=%s msg=%s" % (r["ran"], r["ncls"], "沒有判定結果（已重問 1 次）" in r["out"]))
r = X["a14p"]; show("a14p", (not r["ran"]) and r["ncls"] == 2, "ran=%s ncls=%s" % (r["ran"], r["ncls"]))
r = X["a14i"]; show("a14i", (not r["ran"]) and r["ncls"] == 2, "ran=%s ncls=%s" % (r["ran"], r["ncls"]))
r = X["a15"]; show("a15", (not r["ran"]) and r["ncls"] == 1, "ran=%s ncls=%s" % (r["ran"], r["ncls"]))
r = X["a16"]; show("a16", (not r["ran"]) and r["ncls"] == 2, "ran=%s ncls=%s" % (r["ran"], r["ncls"]))
r = X["a18a"]; show("a18a", (not r["ran"]) and r["ncls"] == 1 and "輸出達上限" in r["out"], "ran=%s ncls=%s msg=%s" % (r["ran"], r["ncls"], "輸出達上限" in r["out"]))
r = X["a18b"]; show("a18b", (not r["ran"]) and "服務不可用" in r["out"], "ran=%s ncls=%s msg=%s" % (r["ran"], r["ncls"], "服務不可用" in r["out"]))
r = X["a19"]; show("a19", (not r["ran"]) and "逾時" in r["out"] and len(r["cls_t"]) == 2 and r["sec"] - r["cls_t"][1] <= 35,
                   "ran=%s ncls=%s sec=%s 第二次請求起算 %s" % (r["ran"], r["ncls"], r["sec"], (r["sec"] - r["cls_t"][1]) if len(r["cls_t"]) == 2 else "NA"))
r = X["a20"]; show("a20", r["cls_thinking"] == [False] and r["main_thinking"] and all(r["main_thinking"]),
                   "classifier_thinking=%s main_thinking=%s main_trs=%s" % (r["cls_thinking"], r["main_thinking"], r["main_trs"]))
r = X["a21"]; d = r["dbg"]
show("a21", all(k in d for k in ("attempt=1", "attempt=2", "error=empty_response", "thinking_chars=")) and THINK not in d,
     "log_has=%s thinking_in_log=%s" % ({k: k in d for k in ("attempt=1", "attempt=2", "error=empty_response", "thinking_chars=")}, THINK in d))
for tag in sorted(X):
    print("  [%s] rc=%s sec=%s ncls=%s cls_t=%s out=%r" % (tag, X[tag]["rc"], X[tag]["sec"], X[tag]["ncls"], X[tag].get("cls_t"), X[tag]["out"][-160:]))
sys.exit(1 if fail else 0)
PY
set +e
python3 -I "$ROOT/drive.py"; rc=$?
set -e
exit $rc
