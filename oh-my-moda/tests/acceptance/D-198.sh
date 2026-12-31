#!/usr/bin/env bash
# 驗收腳本 D-198（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-308-queued-messages.md，AC-308-01～15）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 作法：PTY（tmux 私有 socket，情境標籤 q198<後綴>）＋127.0.0.1 stub 模型（依使用者文字觸發：SLOW 延遲回合、TOOL8 執行 8 秒工具、TWO 同批兩工具、ASK 需核准工具）。
#   判定依畫面（capture-pane，含捲動紀錄）與 stub 收到的請求內容（文字區塊、tool_result）；不看模型文字。
# AC-308-15（串流與非串流路徑）：佇列只存在互動串流主迴圈，非串流路徑只在 ModaModel（stream:false，經 agent-prompt），本項以原始碼判定範圍，列 SKIP，不計入。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-198-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ROOT=$(mktemp -d "$SB/acc-D198-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, http.server, json, os, re, secrets, subprocess, sys, threading, time, unicodedata
ROOT, BIN = sys.argv[1:3]
MODEL = "d198-model"; KEY = "d198-" + secrets.token_hex(10); LOCK = threading.Lock(); REQS = {}
DONE = "D198-DONE"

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
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"; req = json.loads(raw)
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
        self.tag = tag; self.sock = "q198" + tag[-6:]; self.d = os.path.join(ROOT, tag)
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

# ---- AC-308-01 / 02 ----
def g_01_02():
    tag = "q01"; s = Sess(tag, 100, 30)
    s.send("SLOW start", wait=1.2); s.send("hell world", wait=0.7); s.send("second msg", wait=0.7); s.send("draft", enter=False, wait=1.0)
    L = s.lines(); k, inp, j = s.box()
    ih = next((i for i, l in enumerate(L) if "hell world" in l), -1); isec = next((i for i, l in enumerate(L) if "second msg" in l), -1)
    iq = next((i for i, l in enumerate(L) if "Queued" in l), -1)
    ip = next((i for i, l in enumerate(L) if i > iq >= 0 and "…" in l), -1)
    ok1 = k is not None and inp == ["❯ draft"] and 0 <= ih < isec < iq < ip < k
    rec("01", ok1, "回應期間送 hell world／second msg（排入）、draft 未送：輸入列=%s；hell=%d second=%d Queued=%d 進度=%d 輸入框=%s" % (inp, ih, isec, iq, ip, k))
    ok_turn = wait_for(lambda: done_count(s) >= 2, 40)
    req = req_with(tag, lambda r: "hell world" in r["texts"] and "second msg" in r["texts"])
    ordered = bool(req) and req[0]["texts"].index("hell world") < req[0]["texts"].index("second msg")
    k2, inp2, _ = s.box()
    ok2 = ok_turn and len(req) == 1 and ordered and inp2 == ["❯ draft"] and s.count("hell world") == 1 and s.count("second msg") == 1
    rec("02", ok2, "回合結束：含兩則獨立文字區塊的請求數=%d，順序正確=%s；輸入列=%s；畫面各一次 hell=%d second=%d" % (len(req), ordered, inp2, s.count("hell world"), s.count("second msg")))
    s.kill()

# ---- AC-308-03 ----
def g_03():
    s = Sess("q03", 100, 30)
    s.send("SLOW x", wait=1.2); s.send("hint msg", wait=1.0)
    k, inp, _ = s.box(); hint = any("Press up to edit queued messages" in x for x in inp)
    s.send("", enter=True, wait=1.0)
    q_after = s.count("hint msg", hist=True)
    s.send("a", enter=False, wait=1.0); k2, inp2, _ = s.box()
    ok = hint and q_after == 1 and inp2 == ["❯ a"] and not any("Press up" in x for x in inp2)
    rec("03", ok, "排入一則、輸入列空：提示=%s；空 Enter 後 hint msg 出現 %d 次（預期 1，未新增）；輸入 a 後輸入列=%s" % (hint, q_after, inp2))
    s.kill()

# ---- AC-308-04 ----
def g_04():
    tag = "q04"; s = Sess(tag, 100, 30)
    s.send("SLOW y", wait=1.2); s.send("m1", wait=0.6); s.send("m2", wait=0.6); s.send("dr", enter=False, wait=0.6); s.key("Up", wait=1.2)
    k, inp, _ = s.box(); pulled = inp == ["❯ m1", "  m2", "  dr"] and s.count("Queued", hist=False) == 0
    wait_for(lambda: done_count(s) >= 1, 40)
    before = len(req_with(tag, lambda r: "m1" in r["texts"]))
    k2, inp2, _ = s.box(); still = inp2 == ["❯ m1", "  m2", "  dr"]
    s.send("", enter=True, wait=1.0)
    wait_for(lambda: len(req_with(tag, lambda r: "m1" in r["texts"])) >= 1, 30)
    reqs = req_with(tag, lambda r: any("m1" in t for t in r["texts"]))
    body = "\n".join(reqs[0]["texts"]) if reqs else ""
    ok = pulled and before == 0 and still and len(reqs) == 1 and any(all(x in t for x in ("m1", "m2", "dr")) for t in reqs[0]["texts"])
    dump(tag)
    rec("04", ok, "↑ 取回：輸入列=%s；回合結束後 m1 請求數=%d（預期 0）；Enter 後請求數=%d，內容=%r" % (inp, before, len(reqs), body[:80]))
    s.kill()

# ---- AC-308-05 ----
def g_05():
    res = []
    for tag, key in (("q05a", "Escape"), ("q05b", "C-c")):
        s = Sess(tag, 100, 30)
        s.send("SLOW z", wait=1.2); s.send("m1", wait=0.6); s.send("m2", wait=0.6); s.send("dr", enter=False, wait=0.6)
        s.key(key, wait=2.0)
        got = wait_for(lambda: any("m1" in r["texts"] and "m2" in r["texts"] for r in REQS.get(tag, [])), 20)
        rq = [r for r in REQS.get(tag, []) if not r["cls"] and "m1" in r["texts"]]
        no_draft = bool(rq) and not any("dr" in r["texts"] for r in rq)
        k, inp, _ = s.box(); alive = k is not None
        res.append(("%s" % key, got and no_draft and inp == ["❯ dr"] and alive, "中斷後請求含 m1、m2=%s、不含草稿=%s；草稿=%s；仍存活=%s" % (got, no_draft, inp, alive)))
        s.kill()
    rec("05", all(r[1] for r in res), "；".join("%s：%s" % (a, c) for a, b, c in res))

# ---- AC-308-06 ----
def g_06():
    tag = "q06a"; s = Sess(tag, 100, 30)
    s.send("SLOW w", wait=1.2); s.send("m1", wait=0.6); s.send("!echo hi", wait=0.6); s.send("m3", wait=0.6)
    ok_w = wait_for(lambda: len(req_with(tag, lambda r: "m3" in r["texts"])) >= 1, 60)
    r1 = req_with(tag, lambda r: "m1" in r["texts"]); r3 = req_with(tag, lambda r: "m3" in r["texts"])
    ordered = bool(r1) and bool(r3) and REQS[tag].index(r1[0]) < REQS[tag].index(r3[0]) and not any("m3" in r["texts"] for r in r1) and not any("m1" in r["texts"] for r in r3)
    bang = s.count("hi", hist=True) > 0
    s.kill()
    tag2 = "q06b"; s2 = Sess(tag2, 100, 30)
    s2.send("SLOW v", wait=1.2); s2.send("/clear", wait=0.6); s2.send("after", wait=0.6)
    ok_b = wait_for(lambda: len(req_with(tag2, lambda r: "after" in r["texts"])) >= 1, 60)
    ra = req_with(tag2, lambda r: "after" in r["texts"])
    clean = bool(ra) and "SLOW" not in ra[0]["msgs"]
    s2.kill()
    rec("06", ok_w and ordered and ok_b and clean, "排入 m1、!echo hi、m3：依序=%s（m1 與 m3 不同請求）；!echo 輸出可見=%s；/clear 後 after 請求不含先前對話=%s（請求數 after=%d）" % (ordered, bang, clean, len(ra)))

# ---- AC-308-07 ----
def g_07():
    tag = "q07"; s = Sess(tag, 100, 30)
    s.send("SLOW ASK go", wait=1.0); time.sleep(1.0); s.send("y", wait=1.0)
    shown = wait_for(lambda: "Do you want to proceed?" in s.text(), 30)
    time.sleep(2.0)
    print("   DBG07 screen:", [l for l in s.lines() if l.strip()][-12:], flush=True)
    marker_before = os.path.exists(s.proj + "/ask1"); still = "Do you want to proceed?" in s.text()
    queued_y = s.count("Queued", hist=False) >= 1
    s.send("1", wait=2.0)   # SA-355：選單選項 1＝Yes（數字鍵直接作答；y 不再作用）
    ran = wait_for(lambda: os.path.exists(s.proj + "/ask1"), 15)
    rec("07", shown and not marker_before and still and queued_y and ran, "工作中排入 y；核准詢問顯示=%s；詢問期間未執行=%s；詢問仍在=%s；排隊區仍有 y=%s；答 1 後執行=%s" % (shown, not marker_before, still, queued_y, ran))
    s.kill()

# ---- AC-308-08 ----
def g_08():
    tag = "q08"; s = Sess(tag, 100, 30)
    s.send("SLOW p", wait=1.2)
    tm(s.sock, "set-buffer", "p1\np2\np3\np4\np5"); tm(s.sock, "paste-buffer", "-p", "-t", "s"); time.sleep(1.5)
    print("   DBG08 screen:", [l for l in s.lines() if l.strip()][-10:], flush=True)
    # 佔位符格式 `[Pasted text #N +M lines]`（REQ-201 FR-201-01；本 session 第一次貼上 N=1）
    k, inp, _ = s.box(); not_queued = any("[Pasted text #1 +5 lines]" in x for x in inp) and not any("Queued" in l for l in s.lines())
    s.send("", enter=True, wait=1.0)
    queued = s.count("Queued") >= 1
    ok_req = wait_for(lambda: len(req_with(tag, lambda r: any("p1\np2\np3\np4\np5" in t for t in r["texts"]))) >= 1, 60)
    rec("08", not_queued and queued and ok_req, "工作中貼上 5 行：未排入且留在輸入列=%s（輸入列行數 %d）；Enter 後排入=%s；送出內容為完整 5 行=%s" % (not_queued, len(inp), queued, ok_req))
    s.kill()

# ---- AC-308-09 ----
def g_09():
    tag = "q09"; s = Sess(tag, 80, 14)
    items = ["q%d" % i for i in range(1, 11)]; items[4] = "x" * 300; items[5] = "中文排隊測試" * 3
    s.send("SLOW LONG n", wait=1.5)
    for t in items: s.send(t, wait=0.5)
    L = s.lines(); k, inp, j = s.box()
    above = "\n".join(L[:k]) if k else ""
    marks = [r"(?<!\w)q%d(?!\d)" % i for i in (1, 2, 3, 4, 7, 8, 9, 10)] + [r"xxxxx", r"中文排隊測試"]
    visible = sum(1 for m in marks if re.search(m, above))
    mo = re.search(r"\+(\d+) more queued", above); omitted = int(mo.group(1)) if mo else 0
    omit_ok = visible + omitted == 10 and (mo is not None) == (visible < 10)
    print("   DBG09 above:", [l for l in L[:k] if l.strip()][-14:] if k else L[-14:], flush=True)
    print("   DBG09 visible=%d omitted=%d omit_ok=%s" % (visible, omitted, omit_ok), flush=True)
    widths_ok = all(width(l) <= 80 for l in L)
    ok_box = k is not None and j is not None
    s.key("C-l", wait=0.5)
    tm(s.sock, "resize-window", "-x", "60", "-y", "14"); time.sleep(2.5)
    L2 = s.lines(); k2, inp2, j2 = s.box(); widths60 = all(width(l) <= 60 for l in L2)
    got = wait_for(lambda: len(req_with(tag, lambda r: "q10" in r["texts"])) >= 1, 80)
    r = req_with(tag, lambda r: "q10" in r["texts"])
    flat = [t for x in REQS.get(tag, []) if not x["cls"] for t in x["texts"]]
    seq = all(t in flat for t in items) and [flat.index(t) for t in items] == sorted(flat.index(t) for t in items)
    dump(tag)
    rec("09", ok_box and widths_ok and omit_ok and k2 is not None and widths60 and got and seq, "80×14 排入 10 則：省略數正確=%s（可見 %d＋省略 %d）；底部區完整=%s；寬度≤80=%s；縮為 60 欄後輸入框仍在=%s、寬度≤60=%s；回合結束後 10 則依序送出=%s" % (omit_ok, visible, omitted, ok_box, widths_ok, k2 is not None, widths60, seq))
    with open(os.path.join(ROOT, "d09-screen.txt"), "w") as f: f.write("\n".join(L2))
    s.kill()

# ---- AC-308-10 ----
def g_10():
    tag = "q10"; s = Sess(tag, 80, 9)
    s.send("SLOW m", wait=1.5); s.send("line A", wait=0.6); s.send("line B", wait=0.6)
    got = wait_for(lambda: any("line B" in t for r in REQS.get(tag, []) for t in r["texts"]), 60)
    time.sleep(3)
    rq = req_with(tag, lambda r: any("line A" in t or "line B" in t for t in r["texts"])); alltxt = "\n".join(sum([r["texts"] for r in rq], [])); allv = "line A" in alltxt and "line B" in alltxt
    dump(tag); print("   DBG10 screen:", [l for l in s.lines(True) if l.strip()][-12:], flush=True)
    rec("10", got and allv, "80×9 工作中輸入兩行：兩行送達=%s（請求數 %d）" % (allv, len(rq)))
    s.kill()

# ---- AC-308-11 / 14 ----
def blocks_in_order(r, names):
    # 各名稱必須落在不同文字區塊，且出現順序與 names 相同（FR-308-10）；
    # 前綴不影響判定，兩者合併於同一區塊時回 False（FAIL）。
    blocks = r["texts"]
    indices = []
    for name in names:
        i = next((i for i, t in enumerate(blocks) if name in t), None)
        if i is None:
            return False
        indices.append(i)
    return len(set(indices)) == len(indices) and indices == sorted(indices)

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

# ---- AC-308-12 ----
def g_12():
    tag = "q12"; s = Sess(tag, 100, 30, mode="bypassPermissions")
    s.send("TOOL8 go", wait=2.0); s.send("m1", wait=0.6); s.send("/compact", wait=0.6); s.send("m3", wait=0.6)
    got = wait_for(lambda: len(req_with(tag, lambda r: r["trs"] and blocks_in_order(r, ["m1", "m3"]))) >= 1, 60)
    rq = req_with(tag, lambda r: r["trs"] and blocks_in_order(r, ["m1", "m3"]))
    no_compact_in = bool(rq) and not any("/compact" in t for t in rq[0]["texts"])
    wait_for(lambda: done_count(s) >= 1, 40); time.sleep(3)
    compact_seen = s.count("compact", hist=True) > 0 or s.count("Compact", hist=True) > 0
    unknown = s.count("Unknown command: /compact", hist=True) > 0
    dump(tag)
    rec("12", got and no_compact_in and compact_seen and not unknown, "工具期間排入 m1、/compact、m3：m1、m3 隨工具結果送出=%s；/compact 不在該請求=%s；回合結束後 /compact 執行（畫面出現 compact）=%s；Unknown command: /compact=%s" % (got, no_compact_in, compact_seen, unknown))
    s.kill()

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
    print("SKIP 15 非串流路徑只在 ModaModel（oh-my-moda-model/src/moda.rs:179 stream:false，經 agent-prompt 等子命令）；互動佇列只存在串流主迴圈，兩路徑沒有共同可比的佇列行為。本項未黑箱，以原始碼判定範圍，不計入。", flush=True)

groups = [g_01_02, g_03, g_04, g_05, g_06, g_07, g_08, g_09, g_10, g_11_14, g_12, g_13]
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
sys.exit(0 if all(ok for _, ok in RES) and len(RES) >= 12 else 1)
PY
timeout 900 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
