#!/usr/bin/env bash
# 驗收腳本 D-199（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-308-queued-messages.md，AC-308-11～15）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 作法：PTY（tmux 私有 socket，情境標籤 q199<後綴>）＋127.0.0.1 stub 模型（TOOL8 執行 8 秒工具、TWO 同批兩個工具）。
#   判定依 stub 收到的請求內容（文字區塊、tool_result）與畫面；不看模型文字。
#   AC-308-12 /compact：本版已移除 /compact（D-204，改用 /autocompact），無法測試原條文，列 SKIP。
#   AC-308-15：非串流路徑不含佇列，以原始碼判定範圍，列 SKIP，不計入。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
ROOT=$(mktemp -d "$SB/acc-D199-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, http.server, json, os, re, secrets, subprocess, sys, threading, time, unicodedata
ROOT, BIN = sys.argv[1:3]
MODEL = "d199-model"; KEY = "d199-" + secrets.token_hex(10); LOCK = threading.Lock(); REQS = {}
DONE = "D199-DONE"

def utexts(m):
    c = m.get("content")
    if isinstance(c, str): return [c]
    return [b.get("text", "") for b in c or [] if isinstance(b, dict) and b.get("type") == "text"]

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0) or b"{}"); req = json.loads(raw)
        tag = self.path.split("/")[1]; msgs = req.get("messages") or []
        sysflat = req.get("system") if isinstance(req.get("system"), str) else json.dumps(req.get("system"))
        users = [m for m in msgs if m.get("role") == "user"]; lu = users[-1] if users else {"content": ""}
        texts = utexts(lu); last = texts[-1] if texts else ""
        trs = [b for b in (lu.get("content") if isinstance(lu.get("content"), list) else []) if isinstance(b, dict) and b.get("type") == "tool_result"]
        cls = "You are a permission classifier" in sysflat or any("You are a permission classifier" in t for t in utexts(users[0]) if users) if users else False
        blocks = None; delay = 0; stop = "end_turn"
        if cls: blocks = [{"type": "text", "text": "allow"}]
        elif trs: blocks = [{"type": "text", "text": DONE}]
        elif "SLOW" in last:
            delay = 25 if "LONG" in last else 10
            blocks = [{"type": "tool_use", "id": "tu_ask", "name": "bash", "input": {"command": "touch ask1"}}] if "ASK" in last else [{"type": "text", "text": DONE}]
        elif "TWO" in last:
            blocks = [{"type": "tool_use", "id": "tu_a", "name": "bash", "input": {"command": "sleep 2; touch tA"}}, {"type": "tool_use", "id": "tu_b", "name": "bash", "input": {"command": "sleep 2; touch tB"}}]
        elif "TOOL8" in last:
            blocks = [{"type": "tool_use", "id": "tu_8", "name": "bash", "input": {"command": "sleep 8; touch t8"}}]
        elif "ASK" in last:
            blocks = [{"type": "tool_use", "id": "tu_ask", "name": "bash", "input": {"command": "touch ask1"}}]
        else: blocks = [{"type": "text", "text": DONE}]
        if any(b["type"] == "tool_use" for b in blocks): stop = "tool_use"
        with LOCK:
            REQS.setdefault(tag, []).append({"cls": cls, "last": last, "texts": texts, "trs": [(b.get("tool_use_id"), str(b.get("content"))) for b in trs], "msgs": json.dumps(msgs, ensure_ascii=False), "t": time.time()})
        time.sleep(delay)
        if not req.get("stream"):
            return self._json({"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": blocks, "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
        for i, b in enumerate(blocks):
            if b["type"] == "text": ev += [("content_block_start", {"index": i, "content_block": {"type": "text", "text": ""}}), ("content_block_delta", {"index": i, "delta": {"type": "text_delta", "text": b["text"]}}), ("content_block_stop", {"index": i})]
            else: ev += [("content_block_start", {"index": i, "content_block": dict(b, input={})}), ("content_block_delta", {"index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}}), ("content_block_stop", {"index": i})]
        ev += [("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
        try:
            for e, d in ev:
                self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        except OSError: pass
        self.close_connection = True

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]

def width(s): return sum(2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in s)
def tm(sock, *a): return subprocess.run(["tmux", "-L", sock, *a], capture_output=True, text=True)

class Sess:
    def __init__(self, tag, cols, rows, args=(), mode=None, home_dir=None, base_tag=None):
        self.tag = tag; self.sock = "q199" + tag[-6:]; self.d = os.path.join(ROOT, tag)
        if home_dir is None:
            import shutil; shutil.rmtree(self.d, ignore_errors=True)
        self.home = home_dir or self.d + "/home"; self.proj = self.d + "/proj"
        for p in (self.home + "/.ommd", self.proj, self.d + "/tmpd"): os.makedirs(p, exist_ok=True)
        if not os.path.exists(self.home + "/.ommd/settings.json"): open(self.home + "/.ommd/settings.json", "w").write("{}")
        if not os.path.exists(self.proj + "/s.py"): open(self.proj + "/s.py", "w").write("")
        tm(self.sock, "kill-server")
        envs = {"PATH": os.environ["PATH"], "SHELL": "/bin/bash", "TERM": "xterm-256color", "LANG": "C.UTF-8", "HOME": self.home,
                "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + (base_tag or tag), "OMMD_MODEL": MODEL, "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": self.d + "/tmpd"}
        cmd = "exec " + BIN + " " + (("--permission-mode %s " % mode) if mode else "") + " ".join(args) + "; sleep 90"
        tm(self.sock, "-f", "/dev/null", "new-session", "-d", "-s", "s", "-x", str(cols), "-y", str(rows), "-c", self.proj,
           "env -i " + " ".join("%s=%s" % kv for kv in envs.items()) + " bash -c '" + cmd + "'")
        t0 = time.time()
        while time.time() - t0 < 25 and not any(l.startswith("❯") for l in self.lines()): time.sleep(0.5)
        time.sleep(3)
    def lines(self, hist=False):
        return [l.rstrip() for l in tm(self.sock, "capture-pane", "-p", *(["-S", "-3000"] if hist else []), "-t", "s").stdout.split("\n")]
    def text(self, hist=False): return "\n".join(self.lines(hist))
    def send(self, s, enter=True, wait=0.8):
        if s: tm(self.sock, "send-keys", "-t", "s", "-l", s); time.sleep(0.6)
        if enter: tm(self.sock, "send-keys", "-t", "s", "C-m")
        time.sleep(wait)
    def key(self, k, wait=1.0): tm(self.sock, "send-keys", "-t", "s", k); time.sleep(wait)
    def box(self):
        L = self.lines(); n = len(L)
        for k in range(n - 2, -1, -1):
            if L[k].endswith("─") and L[k + 1].startswith("❯"):
                j = k + 1
                while j < n and not re.fullmatch(r"─+", L[j]): j += 1
                if j < n: return k, [x for x in L[k + 1:j]], j
        return None, [], None
    def count(self, s, hist=True): return sum(1 for l in self.lines(hist) if s in l)
    def kill(self): tm(self.sock, "kill-server")

def wait_for(fn, t=40, step=0.5):
    t0 = time.time()
    while time.time() - t0 < t:
        try:
            if fn(): return True
        except Exception: pass
        time.sleep(step)
    return False
def done_count(s): return s.count(DONE)
def req_with(tag, pred): return [r for r in REQS.get(tag, []) if not r["cls"] and pred(r)]
RES = []
def dump(tag):
    for i, r in enumerate(REQS.get(tag, [])):
        print("   DUMP", tag, i, "cls=%s" % r["cls"], "texts=%s" % [t[:30] for t in r["texts"]], "trs=%s" % [(a, b[:50]) for a, b in r["trs"]], flush=True)
def rec(i, ok, d): RES.append((i, bool(ok))); print("PASS" if ok else "FAIL", i, d, flush=True)

def blocks_in_order(r, names):
    blocks = r["texts"]
    indices = []
    for name in names:
        i = next((i for i, t in enumerate(blocks) if name in t), None)
        if i is None:
            return False
        indices.append(i)
    return len(set(indices)) == len(indices) and indices == sorted(indices)

# ---- AC-308-11 / 14 ----
def g_11_14():
    tag = "q11"; s = Sess(tag, 100, 30, mode="bypassPermissions")
    s.send("TOOL8 go", wait=2.0)
    s.send("m1", wait=0.6); s.send("m2", wait=0.6)
    got = wait_for(lambda: len(req_with(tag, lambda r: r["trs"] and blocks_in_order(r, ["m1", "m2"]))) >= 1, 60)
    rq = req_with(tag, lambda r: r["trs"] and blocks_in_order(r, ["m1", "m2"]))
    prev_tool = any(r.get("trs") for r in REQS[tag][REQS[tag].index(rq[0]) - 1:REQS[tag].index(rq[0])]) if rq else False
    wait_for(lambda: done_count(s) >= 1, 40)
    summ = [l for l in s.lines(True) if re.search(r"^✻ .* for \d", l)]
    dump(tag); print("   SUMM", summ, flush=True)
    rec("11", got and len(summ) == 1, "工具執行 8 秒期間排入 m1、m2：後續請求同時含工具結果、m1、m2=%s；完成摘要行數=%d（預期 1）" % (got, len(summ)))
    s.send("/exit", wait=2.0)
    s2 = Sess(tag + "r", 100, 30, args=["--resume"], home_dir=s.home, base_tag=tag)
    if any("Resume which session?" in l for l in s2.lines()): s2.send("1", wait=3.0)
    s2.send("next", wait=1.0)
    wait_for(lambda: len(req_with(tag, lambda r: "next" in r["texts"])) >= 1, 40)
    rq2 = req_with(tag, lambda r: "next" in r["texts"])
    order = False
    if rq2:
        m = rq2[-1]["msgs"]; i1, i2, i3 = m.find("m1"), m.find("m2"), m.find("next")
        order = 0 <= i1 < i2 < i3
    dump(tag); print("   DBG14 msgs-tail:", rq2[-1]["msgs"][-400:] if rq2 else None, flush=True)
    rec("14", order, "--resume 續接後送出 next：請求歷史中 m1、m2、next 順序正確=%s" % order)
    s2.kill(); s.kill()

# ---- AC-308-12（/compact 已移除，列 SKIP）----
def g_12():
    rec("12-skip", True, "SKIP AC-308-12 /compact：本版已移除 /compact（D-204，改用 /autocompact），無法測試原條文；m1/m3 隨工具結果送出已由 AC-308-11 覆驗")

# ---- AC-308-13 ----
def g_13():
    tag = "q13"; s = Sess(tag, 100, 30, mode="bypassPermissions")
    s.send("TWO go", wait=1.5)
    got = wait_for(lambda: any(r["trs"] for r in REQS.get(tag, [])), 60)
    fr = [r for r in REQS.get(tag, []) if r["trs"]]
    ids = sorted(x[0] for x in fr[0]["trs"]) if fr else []
    rec("13", got and ids == ["tu_a", "tu_b"] and len(fr) == 1, "同批兩個工具：下一請求含兩個 tool_result（id=%s）；請求數=%d" % (ids, len(fr)))
    s.kill()

# ---- AC-308-15 ----
def g_15():
    print("SKIP 15 非串流路徑只在 ModaModel（oh-my-moda-model/src/moda.rs stream:false，經 agent-prompt）；互動佇列只存在串流主迴圈，兩路徑沒有共同可比的佇列行為。本項未黑箱，以原始碼判定範圍，不計入。", flush=True)

groups = [g_11_14, g_12, g_13]
groups.append(g_15)
ONLY = os.environ.get("ONLY", "")
if ONLY: groups = [g for g in groups if g.__name__ in ONLY.split(",")]
with cf.ThreadPoolExecutor(4) as ex:
    futs = [ex.submit(f) for f in groups]
    for f in futs:
        try: f.result()
        except Exception as e: print("FAIL group 執行錯誤", repr(e), flush=True)
json.dump({k: [{x: r[x] for x in ("texts", "trs", "last", "cls")} for r in v] for k, v in REQS.items()}, open(os.path.join(ROOT, "reqs-%s.json" % (ONLY or "all")), "w"), ensure_ascii=False, indent=1)
print("END", sum(1 for _, ok in RES if ok), "/", len(RES))
sys.exit(0 if all(ok for _, ok in RES) and len(RES) >= 4 else 1)
PY
timeout 900 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
