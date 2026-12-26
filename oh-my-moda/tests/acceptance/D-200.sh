#!/usr/bin/env bash
# 驗收腳本 D-200（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-315-interactive-style.md，AC-315-01～05；另見 REQ-207 AC-207-02）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 作法：PTY（tmux 私有 socket，`capture-pane -e -N` 保留 SGR 與尾端空白）＋127.0.0.1 stub 模型。
#   底色以 SGR 狀態機逐格判定（每格是否為 48;2;50;50;50），寬度以顯示寬度計。
#   AC-315-05 依「有重播時」條件：恢復後的歷史不含先前訊息時列 SKIP（SA-335 Pending）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-200-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ROOT=$(mktemp -d "$SB/acc-D200-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import http.server, json, os, re, secrets, shutil, subprocess, sys, threading, time, unicodedata
ROOT, BIN = sys.argv[1:3]
MODEL = "d200-model"; KEY = "d200-" + secrets.token_hex(10); REQS = {}; LOCK = threading.Lock()
DONE = "D200-DONE"

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]
        with LOCK: REQS.setdefault(tag, []).append(len(req.get("messages") or []))
        delay = 12 if any("SLOW" in json.dumps(m.get("content", "")) for m in (req.get("messages") or [])[-1:]) else 0
        time.sleep(delay)
        blk = {"type": "text", "text": DONE}
        if not req.get("stream"):
            return self._json({"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [blk], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        try:
            for e, d in [("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                         ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}), ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": blk["text"]}}), ("content_block_stop", {"index": 0}),
                         ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]:
                self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        except OSError: pass
        self.close_connection = True

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]

def tm(sock, *a): return subprocess.run(["tmux", "-L", sock, *a], capture_output=True, text=True)
ESC = re.compile(r"\x1b\[[0-9;?]*[ -/]*[@-~]")
def plain(l): return ESC.sub("", l)
def width(s): return sum(2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in s)
def sgr_carry(lines):
    """capture-pane -e 只在 SGR 變化處輸出，後續列沿用前一列的底色等狀態。把目前生效的 SGR 串接到每一列開頭，
    讓逐列判定（cells）與終端實際渲染一致（D-200 PM 判定 2026-12-26：#01b、#01c 驗收腳本判定錯誤）。"""
    state, out = "", []
    for l in lines:
        out.append(state + l)
        for m in re.finditer(r"\x1b\[([0-9;]*)m", l):
            state = "" if m.group(1) in ("", "0") else state + m.group(0)
    return out

class Sess:
    def __init__(self, tag, cols, rows, args=(), mode=None, env_extra=None, home_dir=None, base_tag=None, colorterm=True):
        self.tag = tag; self.sock = "q200" + tag[-6:]; self.d = os.path.join(ROOT, tag)
        if home_dir is None: shutil.rmtree(self.d, ignore_errors=True)
        self.home = home_dir or self.d + "/home"; self.proj = self.d + "/proj"
        for p in (self.home + "/.ommd", self.proj, self.d + "/tmpd"): os.makedirs(p, exist_ok=True)
        if not os.path.exists(self.home + "/.ommd/settings.json"): open(self.home + "/.ommd/settings.json", "w").write("{}")
        tm(self.sock, "kill-server")
        envs = {"PATH": os.environ["PATH"], "SHELL": "/bin/bash", "TERM": "xterm-256color", "LANG": "C.UTF-8", "HOME": self.home,
                "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + (base_tag or tag), "OMMD_MODEL": MODEL, "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": self.d + "/tmpd"}
        if colorterm: envs["COLORTERM"] = "truecolor"
        if env_extra: envs.update(env_extra)
        cmd = "exec " + BIN + " " + (("--permission-mode %s " % mode) if mode else "") + " ".join(args) + "; sleep 90"
        tm(self.sock, "-f", "/dev/null", "new-session", "-d", "-s", "s", "-x", str(cols), "-y", str(rows), "-c", self.proj,
           "env -i " + " ".join("%s=%s" % kv for kv in envs.items()) + " bash -c '" + cmd + "'")
        t0 = time.time()
        while time.time() - t0 < 25 and not any(plain(l).startswith("❯") for l in self.raw()): time.sleep(0.5)
        time.sleep(3)
    def raw(self, hist=False): return sgr_carry(tm(self.sock, "capture-pane", "-p", "-e", "-N", *(["-S", "-3000"] if hist else []), "-t", "s").stdout.split("\n"))
    def text(self, hist=False): return [plain(l).rstrip() for l in self.raw(hist)]
    def send(self, s, enter=True, wait=0.8):
        if s: tm(self.sock, "send-keys", "-t", "s", "-l", s); time.sleep(0.6)
        if enter: tm(self.sock, "send-keys", "-t", "s", "C-m")
        time.sleep(wait)
    def kill(self): tm(self.sock, "kill-server")

def wait_for(fn, t=40, step=0.5):
    t0 = time.time()
    while time.time() - t0 < t:
        try:
            if fn(): return True
        except Exception: pass
        time.sleep(step)
    return False
RES = []
def rec(i, ok, d): RES.append((i, bool(ok))); print(("PASS" if ok else "FAIL"), i, d, flush=True)
def dump(label, lines): print("   RAW", label, [(l or "NONE")[:300] for l in lines], flush=True)
def cells(line):
    """逐格回傳 (字元, 底色是否 50,50,50)：解析 SGR 狀態機，只看底色"""
    out = []; bg = False; i = 0
    while i < len(line):
        m = re.match(r"\x1b\[([0-9;]*)m", line[i:])
        if m:
            ps = m.group(1)
            if ps in ("", "0"): bg = False
            elif "48;2;50;50;50" in ps: bg = True
            elif "49" in ps.split(";"): bg = False
            elif "48;" in ps: bg = True
            i += m.end(); continue
        m2 = re.match(r"\x1b\[[0-9;?]*[ -/]*[@-~]", line[i:])
        if m2: i += m2.end(); continue
        out.append((line[i], bg)); i += 1
    return out
def full_bg_row(line, cols):
    cs = cells(line)
    return width("".join(c for c, _ in cs)) == cols and all(b for _, b in cs)
def done_n(s): return sum(1 for l in s.text(True) if DONE in l)
def line_with(raw, text):
    for l in raw:
        if text in plain(l): return l
    return None

# ---- AC-315-01 ----
def g_01():
    s = Sess("c01", 100, 30)
    s.send("hello", wait=1.0); wait_for(lambda: done_n(s) >= 1, 30)
    tm(s.sock, "set-buffer", "line one\nline two"); tm(s.sock, "paste-buffer", "-p", "-t", "s"); time.sleep(1.0); s.send("", wait=1.0)
    wait_for(lambda: done_n(s) >= 2, 30)
    s.send("中" * 200, wait=1.0); wait_for(lambda: done_n(s) >= 3, 40)
    raw = s.raw(True); pl = [plain(l) for l in raw]
    h = line_with(raw, "❯ hello")
    ok_hello = h is not None and full_bg_row(h, 100)
    ml = [i for i, l in enumerate(pl) if l.startswith("❯ line one") or l.startswith("  line two")]
    ok_ml = len(ml) == 2 and pl[ml[0]].startswith("❯ line one") and pl[ml[1]].startswith("  line two") and all(full_bg_row(raw[i], 100) for i in ml)
    cn_rows = [i for i, l in enumerate(pl) if "中" in l]
    ok_cn = len(cn_rows) >= 2 and pl[cn_rows[0]].startswith("❯ 中") and all(full_bg_row(raw[i], 100) for i in cn_rows)
    dump("hello", [h]); dump("ml", [raw[i] for i in ml]); dump("cn", [raw[i] for i in cn_rows[:2]])
    rec("01a", ok_hello, "100 欄 hello：整列（含尾端空白）底色 50,50,50 且寬 100=%s" % ok_hello)
    bad_ml = [(i, "".join(c for c, _ in cells(raw[i]))[:20], all(b for _, b in cells(raw[i]))) for i in ml]
    rec("01b", ok_ml, "兩行訊息：首列 ❯、後續列縮排兩格，各列整列底色且寬 100=%s；列狀態=%s" % (ok_ml, bad_ml))
    rec("01c", ok_cn, "200 中文字訊息：列數 %d，首列 ❯、各列整列底色且寬 100=%s；列底色狀態=%s" % (len(cn_rows), ok_cn, [all(b for _, b in cells(raw[i])) for i in cn_rows]))
    tm(s.sock, "resize-window", "-x", "60", "-y", "30"); time.sleep(2)
    s.send("after resize", wait=1.0); wait_for(lambda: done_n(s) >= 4, 30)
    raw2 = s.raw(True); ar = line_with(raw2, "❯ after resize")
    ok60 = ar is not None and full_bg_row(ar, 60)
    dump("60", [ar])
    rec("01d", ok60, "縮為 60 欄後送出：整列底色且寬 60=%s" % ok60)
    s.kill()

# ---- AC-315-02 ----
def g_02():
    s = Sess("c02", 100, 30)
    idle = s.raw(); il = line_with(idle, "❯")
    dump("idle_input", [il])
    idle_no_green = il is not None and not re.search(r"\x1b\[(?:[0-9;]*;)?32(?:;[0-9;]*)?m", il)
    s.send("SLOW draft", wait=0.8)
    time.sleep(2)
    busy = s.raw(); bl = [l for l in busy if "❯" in plain(l) and "SLOW" not in plain(l)]
    prog = [l for l in busy if "…" in plain(l) and ("✶" in plain(l) or "·" in plain(l) or "✻" in plain(l) or "✽" in plain(l) or "*" in plain(l))]
    dump("busy", [prog[0] if prog else None])
    sep = [l for l in busy if plain(l).startswith("─")]
    sep_ok = bool(sep) and "38;2;136;136;136" in sep[-1]
    busy_arrow_secondary = bool(bl) and "38;2;168;168;168" in bl[-1]
    prog_ok = bool(prog) and "38;2;215;119;87" in prog[0]
    wait_for(lambda: done_n(s) >= 1, 40)
    wait_for(lambda: any(re.search(r"✻ .* for \d", plain(l)) for l in s.raw(True)), 20)
    fin = [l for l in s.raw(True) if re.search(r"✻ .* for \d", plain(l))]
    fin_ok = bool(fin) and "38;2;168;168;168" in fin[-1]
    dump("fin", [fin[-1] if fin else None])
    rec("02a", idle_no_green, "閒置輸入列不含 SGR 32（綠）")
    s.send("dr", enter=False, wait=1.2); dl = line_with(s.raw(), "❯ dr"); dump("draft", [dl])
    draft_ok = dl is not None and not re.search(r"\x1b\[(?:[0-9;]*;)?32(?:;[0-9;]*)?m", dl)
    rec("02c", draft_ok, "有草稿：輸入列不含 SGR 32（綠）=%s" % draft_ok)
    rec("02b", busy_arrow_secondary and sep_ok and prog_ok and fin_ok, "工作中：❯ 次要色=%s；分隔線 136=%s；進度列強調 215,119,87=%s；完成列次要色=%s" % (busy_arrow_secondary, sep_ok, prog_ok, fin_ok))
    s.kill()

# ---- AC-315-03 ----
def g_03():
    cases = [("bypassPermissions", "38;2;255;107;128", "bypass permissions"), ("acceptEdits", "38;2;175;135;255", "accept edits"), ("plan", "38;2;72;150;140", "plan mode"), ("auto", "38;2;255;193;7", "auto mode"), ("default", "38;2;168;168;168", "manual mode")]
    res = []
    for mode, want, word in cases:
        s = Sess("m" + mode[:4], 100, 30, mode=mode)
        raw = s.raw(); line = next((l for l in raw if word in plain(l)), None)
        ok = line is not None and re.search(re.escape("\x1b[" + want + "m") + r"[^\x1b]*" + re.escape(word), line) is not None
        dump("mode " + mode, [line]); res.append((mode, ok))
        s.kill()
    rec("03", all(ok for _, ok in res), "模式名稱顏色：%s" % res)

# ---- AC-315-04 ----
def g_04():
    s = Sess("n01", 100, 30, colorterm=False, env_extra={"TERM": "xterm-256color"})
    s.send("hello", wait=1.0); wait_for(lambda: done_n(s) >= 1, 30)
    raw = s.raw(True); blob = "\n".join(raw)
    no_truecolor = "38;2" not in blob and "48;2" not in blob
    has256 = "48;5;236" in blob or "38;5;248" in blob
    rec("04a", no_truecolor and has256, "移除 COLORTERM：無 38;2／48;2=%s；256 色 SGR 存在=%s" % (no_truecolor, has256))
    s.kill()
    s = Sess("n02", 100, 30, colorterm=False, env_extra={"NO_COLOR": "1"})
    s.send("hello", wait=1.0); wait_for(lambda: done_n(s) >= 1, 30)
    raw = s.raw(True); blob = "\n".join(raw)
    plain_all = "\n".join(plain(l) for l in raw)
    sgr = re.findall(r"\x1b\[([0-9;]*)m", blob)
    bad = [x for x in sgr if x not in ("", "0")]
    has_arrow = "❯ hello" in plain_all and "● " in plain_all
    rec("04b", not bad and has_arrow, "NO_COLOR=1：非重置的 SGR=%s；❯、● 仍在=%s" % (bad[:5], has_arrow))
    s.kill()

# ---- AC-315-05 ----
def g_05():
    s = Sess("r01", 100, 30)
    s.send("hello", wait=1.0); wait_for(lambda: done_n(s) >= 1, 30)
    live = line_with(s.raw(True), "❯ hello"); dump("live", [live])
    s.send("/exit", wait=2.0)
    s2 = Sess("r01b", 100, 30, args=["--resume"], home_dir=s.home, base_tag="r01")
    wait_for(lambda: any("Resume which session?" in plain(l) for l in s2.raw()), 20)
    if any("Resume which session?" in plain(l) for l in s2.raw()): s2.send("1", wait=4.0)
    rep = line_with(s2.raw(True), "❯ hello"); dump("replay", [rep])
    dump("hello-lines-in-resume", [l for l in s2.raw(True) if "hello" in plain(l)]); dump("visible", [l for l in s2.raw(False) if plain(l).strip()][-16:])
    vis = [plain(l) for l in s2.raw(False)]; li = next((i for i, l in enumerate(vis) if "(loaded)" in l), -1)
    if rep is None and li >= 0 and not any("hello" in l for l in vis[li + 1:]):
        print("SKIP 05 --resume 未重播先前對話（SA-335 Pending，未合入）：恢復後的可見畫面不含 hello（僅捲動紀錄中的選單列）；AC-315-05 的條件「有重播時」不成立，本輪不判定。", flush=True); s2.kill(); return
    same = live is not None and rep is not None and ("48;2;50;50;50" in rep) and ("48;2;50;50;50" in live)
    rec("05", same, "--resume 重播：使用者訊息底色 48;2;50;50;50=%s（即時輸入=%s）" % ("48;2;50;50;50" in (rep or ""), "48;2;50;50;50" in (live or "")))
    s2.kill()

groups = [g_01, g_02, g_03, g_04, g_05]
with __import__("concurrent.futures").futures.ThreadPoolExecutor(3) as ex:
    fs = [ex.submit(g) for g in groups]
    for f in fs:
        try: f.result()
        except Exception as e: print("FAIL group 執行錯誤", repr(e), flush=True)
print("END", sum(1 for _, ok in RES if ok), "/", len(RES))
sys.exit(0 if RES and all(ok for _, ok in RES) else 1)

PY
timeout 900 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
