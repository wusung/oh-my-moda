#!/usr/bin/env bash
# 驗收腳本 SA-201（REQ：docs/requirements/sa/REQ-201-paste-collapse.md AC-201-01～10）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-22 改版（v0.8.0-rc.17 重驗）：原本需要真實模型而 SKIP 的 AC-201-03／04／06／07 全部改以 127.0.0.1 stub 實測；不再讀金鑰檔。
#   PTY 160x40 驅動；「模型收到什麼」以 stub 收到的請求內容為準。AC-201-10 是編譯測試，黑箱無法跑，由驗收檔引用 CI 結果。約 30 秒。
# 2026-12-22 依 PM 裁決（4dc3cb669）調整：AC-201-01 加驗「按 Enter 之前 stub 沒有收到請求」（1-enter）；
#   AC-201-08 的 transcript 改為須保留貼上全文（供續接），log、遙測等其他檔案仍不得含貼上內容（8-transcript）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for c in python3 git tmux; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset TMUX SSL_CERT_FILE SSL_CERT_DIR HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
export HOME="$SB/SA-201-home"; mkdir -p "$HOME"
ROOT="$SB/acc-SA-201-$$"; mkdir -p "$ROOT" || exit 2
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
print("  ROOT=%s；%s" % (ROOT, one(subprocess.run(["timeout", "30", BIN, "--version"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE).stdout.decode())), flush=True)
import fcntl, pty, select, stat, struct, termios
PS, PE = "\x1b[200~", "\x1b[201~"
class T:
    """PTY 會話"""
    def __init__(s, tag, *args, case=None, term="xterm-256color"):
        s.c = case or Case(tag); m, sl = pty.openpty(); fcntl.ioctl(sl, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0)); s.m = m; s.raw = bytearray(); s.n0 = len(s.c.reqs)
        ev = dict(s.c.env); ev.pop("TERM", None)
        if term: ev["TERM"] = term
        s.p = subprocess.Popen(["timeout", "60", BIN, *args], stdin=sl, stdout=sl, stderr=sl, close_fds=True, start_new_session=True, cwd=s.c.proj, env=ev); os.close(sl); s.pump(3)
    def pump(s, t, until=None):
        a = len(s.raw); e = time.time() + t
        while time.time() < e:
            if select.select([s.m], [], [], .05)[0]:
                try: s.raw.extend(os.read(s.m, 65536))
                except OSError: return False
            if until and until in s.raw[a:]: return True
        return False
    def w(s, t, wait=.3): os.write(s.m, t.encode()); s.pump(wait)
    def enter(s, t=8): os.write(s.m, b"\r"); hit = s.pump(t, b"STUB-DONE"); s.pump(1); return hit
    def scr(s): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", bytes(s.raw).decode("utf-8", "replace")).replace("\r", "")
    def end(s):
        s.w("/exit"); os.write(s.m, b"\r"); e = time.time() + 6
        while s.p.poll() is None and time.time() < e: s.pump(.2)
        if s.p.poll() is None: s.p.terminate()
        put("%s/%s.screen" % (ROOT, s.c.tag), s.scr()); return s
    def got(s): return [r["last"] for r in s.c.reqs[s.n0:]]   # 模型收到的內容（每個請求一筆）
def hold(s): return re.findall(r"\[Pasted text #\d+ \+\d+ lines\]", s)
def lines(p, n): return "\n".join("%s %d" % (p, i) for i in range(1, n + 1))
def cachefiles(c): d = c.home + "/.moda/paste-cache"; return [d + "/" + f for f in sorted(os.listdir(d))] if os.path.isdir(d) else []
def a1():
    t = T("a1"); x = lines("paste line", 10); t.w(PS + x + PE, 1.5); before = t.scr(); n = len(t.got()); t.enter(); t.end(); g = t.got()
    return [("1", "[Pasted text #1 +10 lines]" in t.scr() and len(g) == 1 and x in g[0] and "[Pasted text" not in g[0], "bracketed paste 10 行 → 佔位符 %s（按 Enter 前就顯示=%s）；模型請求 %d 次（按 Enter 前 %d 次）；內容「%s」" % (sorted(set(hold(t.scr()))), bool(hold(before)), len(g), n, one(g[0] if g else "", 160))),
            ("1-enter", bool(hold(before)) and n == 0, "貼上後 1.5 秒、還沒按 Enter：顯示佔位符=%s、stub 已收到 %d 個請求（須為 0）" % (bool(hold(before)), n))]
def a2():
    out = []
    for tag, wrap in (("a2-bracketed", True), ("a2-plain", False)):
        t = T(tag); x = "x" * 100; t.w(PS + x + PE if wrap else x, .8); t.enter(); t.end(); g = t.got()
        out.append(("2-" + tag[3:], not hold(t.scr()) and x in t.scr().replace("\n", "") and [i.strip() for i in g] == [x], "1 行 100 字元（%s）→ 佔位符 %s；模型收到 %d 則、內容相同=%s" % ("bracketed" if wrap else "無標記", hold(t.scr()) or "無", len(g), [i.strip() for i in g] == [x])))
    return out
def a3():
    t = T("a3"); x = lines("body", 10); t.w("BEFORE " + PS + x + PE + " AFTER-TEXT", 1); t.enter(); t.end(); g = t.got()
    return [("3-oneblock", len(g) == 1 and ("BEFORE " + x + " AFTER-TEXT") in g[0] and "[Pasted text" not in g[0], "前文、貼上、後文在同一批資料到達 → 模型請求 %d 次，內容「%s」" % (len(g), one(g[0] if g else "", 200)))]
def a3t():   # 真實操作順序：貼上 → 停 1 秒 → 打字 → Enter
    t = T("a3t"); x = lines("body", 10); t.w(PS + x + PE, 1.2); n = len(t.got()); t.w("AFTER-TEXT", .5); t.enter(); t.end(); g = t.got()
    return [("3-typed", len(g) == 1 and x in g[0] and "AFTER-TEXT" in g[0] and "[Pasted text" not in g[0], "貼上後停 1 秒再打 AFTER-TEXT、按 Enter → 打字前已送出 %d 則；模型請求共 %d 次，依序「%s」（規格：1 次，含貼上全文＋該文字）" % (n, len(g), " ／ ".join(one(i.split("STUB-DONE")[-1], 150) for i in g)))]
def a4():
    out = []
    for nm, key in (("ctrl-u", "\x15"), ("ctrl-w", "\x17"), ("backspace", "\x7f")):
        t = T("a4-" + nm); x = lines("SECRETBODY", 10); t.w(PS + x + PE, 1.2); shown = bool(hold(t.scr())); n = len(t.got()); t.w(key, .6); t.w("KEEP", .4); t.enter(); t.end(); g = t.got()
        out.append(("4-" + nm, shown and n == 0 and len(g) == 1 and "SECRETBODY" not in g[0] and "[Pasted text" not in g[0] and "KEEP" in g[0], "貼上後按 %s 再輸入 KEEP 送出：按鍵前顯示佔位符=%s、已送出 %d 則；模型收到 %d 則「%s」" % (nm, shown, n, len(g), " ／ ".join(one(i.split("STUB-DONE")[-1], 110) for i in g))))
    return out
def a5():
    t = T("a5"); x = lines("line", 5); os.write(t.m, (x + "\n").encode()); t.pump(8, b"STUB-DONE"); t.pump(3); t.end(); g = t.got()
    return [("5", len(g) == 1 and x in g[0], "無標記貼上 5 行 → 模型請求 %d 次，內容「%s」" % (len(g), one(" / ".join(g), 200)))]
def a6():
    out = []
    c = Case("a6"); sid = "11111111-2222-4333-8444-555555555555"; t = T("a6", "--session-id", sid, case=c); x = lines("cached", 10); t.w(PS + x + PE, 1); t.enter(); t.end(); fs = cachefiles(c)
    for f in fs: os.rename(f, c.home + "/moved-" + os.path.basename(f)[:8])
    u = T("a6", "--resume", sid, case=c); u.w("[Pasted text #1 +10 lines] tail-words"); u.enter(); g = u.got(); n = len(u.got())
    out.append(("6-text", len(fs) == 1 and len(g) == 1 and g[0].rstrip().endswith("tail-words") and "[Pasted text" not in g[0].split("STUB-DONE")[-1] and "paste cache lost" in u.scr(), "刪除 %d 個快取檔後送「佔位符＋文字」→ 模型收到「%s」；通知「%s」" % (len(fs), one(g[0].split("STUB-DONE")[-1] if g else "", 120), one("".join(re.findall(r"ommd: notice: paste cache[^\n]*", u.scr())), 160))))
    a = len(u.raw); u.w("/copy [Pasted text #1 +10 lines]"); u.enter(3); s = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", bytes(u.raw[a:]).decode("utf-8", "replace")).replace("\r", ""); m = len(u.got())
    after = s.split("/copy [Pasted text #1 +10 lines]", 1)[-1]
    # REQ-201 FR-201-06：`/` 命令 → 取消提交、保留輸入框原文。訊息自 SA-303 起為「命令未執行，原文保留在輸入列」。
    # 保留與否以行為判定：不打字再按 Enter 仍是同一個命令（再次出現訊息）；對照：Ctrl-U 清掉輸入列後按 Enter 不得再出現。
    MSG = "命令未執行，原文保留在輸入列"
    def press(keys=""):
        if keys: u.w(keys, .6)
        b = len(u.raw); u.enter(3)
        return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]", "", bytes(u.raw[b:]).decode("utf-8", "replace")).count(MSG)
    again = press(); cleared = press("\x15"); m2 = len(u.got())
    out.append(("6-slash", m == n and m2 == n and MSG in s and "[Pasted text #1 +10 lines]" in after and again >= 1 and cleared == 0, "`/` 命令含遺失的佔位符 → 模型請求增加 %d 次；不打字再按 Enter 訊息 %d 次（須 ≥1）、Ctrl-U 清空後按 Enter 訊息 %d 次（須 0）；畫面「%s」" % (m2 - n, again, cleared, one(s, 300)))); u.end()
    return out
def a7():
    t = T("a7"); t.w(PS + "ze\u200bro\u200b wid\u200bth" + PE, .8); t.enter(); t.end(); g = t.got()
    v = T("a7b"); x = "\n".join("z\u200bw %d" % i for i in range(1, 7)); v.w(PS + x + PE, 1); v.enter(); v.end(); h = v.got()
    return [("7", len(g) == 1 and g[0].strip() == "zero width" and len(h) == 1 and "\u200b" not in h[0] and "zw 6" in h[0], "含 U+200B 的貼上：短 → 模型收到 %s；6 行 → 含 U+200B=%s" % (ascii(g), "\\u200b" in ascii(h)))]
def a8():
    c = Case("a8"); t = T("a8", "--session-id", "99999999-2222-4333-8444-555555555555", case=c); x = lines("TRANSCRIPT-BODY", 10); t.w(PS + x + PE, 1); t.enter(); t.end(); fs = cachefiles(c); d = c.home + "/.moda/paste-cache"
    dm = "%o" % stat.S_IMODE(os.stat(d).st_mode) if os.path.isdir(d) else "無"; fm = ["%o" % stat.S_IMODE(os.stat(f).st_mode) for f in fs]
    leak = []; tr = lambda x: x.endswith(".messages.jsonl")
    for r, _, names in os.walk(c.home):
        for f in names:
            p = os.path.join(r, f)
            if p in fs: continue
            b = get(p)
            if "TRANSCRIPT-BODY 7" in b: leak.append(os.path.relpath(p, c.home))
    return [("8-mode", dm == "700" and fm == ["600"], "paste-cache 目錄 %s、檔案 %s" % (dm, fm)), ("8-transcript", any(tr(x) for x in leak) and not [x for x in leak if not tr(x)], "transcript 保留貼上全文=%s；transcript 與快取以外（log、遙測等）含貼上內容的檔案 %s" % ([x for x in leak if tr(x)] or "無", [x for x in leak if not tr(x)] or "無"))]
def a9():
    c = Case("a9"); c.run("-p", "plain text line"); o = c.out; d = Case("a9b"); x = lines("pipe", 10)
    p = subprocess.run(["timeout", "40", BIN, "-p"], cwd=d.proj, env=d.env, input=x.encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE); po = p.stdout.decode("utf-8", "replace"); g = [r["last"] for r in d.reqs]
    return [("9", c.rc == 0 and o.strip() == "STUB-DONE" and p.returncode == 0 and po.strip() == "STUB-DONE" and len(g) == 1 and x in g[0] and not re.search("[●⎿\x1b]", o + po), "-p：stdout「%s」；stdin 送 10 行：模型請求 %d 次、含全部內容=%s、stdout「%s」" % (one(o), len(g), bool(g) and x in g[0], one(po)))]
# ---- 2027-01-01 補：整行模式快取遺失、續接與 debug、門檻、編號、1 MiB ----
def plain(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b[=>78]", "", bytes(b).decode("utf-8", "replace")).replace("\r", "")
def seeded(tag, sid):
    """第一個會話貼上 10 行送出，之後移走快取檔。"""
    c = Case(tag); t = T(tag, "--session-id", sid, case=c); t.w(PS + lines("cached", 10) + PE, 1); t.enter(); t.end(); fs = cachefiles(c)
    for i, f in enumerate(fs): os.rename(f, "%s/moved-%d" % (c.home, i))
    return c, len(fs)
def b1():
    out = []
    for tag, term, cmd in (("b1-dumb-slash", "dumb", "/help"), ("b1-noterm-slash", None, "/help"), ("b1-dumb-bang", "dumb", "!touch"), ("b1-xterm-bang", "xterm-256color", "!touch")):
        sid = "22222222-2222-4333-8444-%012d" % (len(tag) * 7 + sum(map(ord, tag)))
        c, n = seeded(tag, sid); mark = c.proj + "/RAN"; line = (cmd + " " + mark if cmd == "!touch" else cmd) + " [Pasted text #1 +10 lines]"
        u = T(tag, "--resume", sid, case=c, term=term); before = len(u.got()); a = len(u.raw); u.w(line, .5); os.write(u.m, b"\r"); u.pump(5); s = plain(u.raw[a:])
        ran = os.path.exists(mark); added = len(u.got()) - before
        bar = term == "xterm-256color"
        msg = "命令未執行，原文保留在輸入列" if bar else "命令未執行"
        count = s.count("命令未執行"); lost = s.count("paste cache lost")
        if bar: u.w("\x15", .5)
        u.w("/exit", .5); os.write(u.m, b"\r"); end = time.time() + 8
        while u.p.poll() is None and time.time() < end: u.pump(.2)
        exited = u.p.poll(); put("%s/%s.screen" % (ROOT, tag), u.scr())
        if exited is None: u.p.terminate()
        kept = "[Pasted text #1 +10 lines]" in s
        cond = n == 1 and not ran and added == 0 and msg in s and kept and exited == 0 and (bar or (count == 1 and lost <= 1))
        out.append(("10-" + tag[3:], cond, "TERM=%s 送 %s＋遺失佔位符：已執行=%s 請求增加 %d、「命令未執行」%d 次、paste cache lost %d 次、含原文=%s、/exit 結束碼=%s；畫面「%s」" % (term, cmd, ran, added, count, lost, kept, exited, one(s, 260))))
    c = Case("b1c"); u = T("b1c", case=c, term="dumb"); mark = c.proj + "/RAN"; u.w("!touch " + mark, .5); os.write(u.m, b"\r"); u.pump(5); u.end()
    out.append(("10-對照", len(u.got()) == 1 and "!touch " + mark in u.got()[0], "TERM=dumb 不含佔位符的同一行 → 會送出（請求 %d 次；! 行是交給模型，未在本機直接執行=%s）" % (len(u.got()), not os.path.exists(mark))))
    return out
def b2():
    c = Case("b2"); sid = "33333333-2222-4333-8444-555555555555"; x = lines("notice", 10)
    s = c.tui("--session-id", sid); s.wait(PROMPT, 30); s.tm("set-buffer", PS + x + PE); s.tm("send-keys", "-t", s.tag, "-l", PS + x + PE); time.sleep(1); s.tm("send-keys", "-t", s.tag, "Enter"); s.wait("STUB-DONE"); time.sleep(1)
    h = s.hist(); shown = "[Pasted text #1 +10 lines]" in h and "notice 7" not in h
    before = len(c.reqs); s.tm("send-keys", "-t", s.tag, "Up"); time.sleep(1); rows = [l for l in s.tm("capture-pane", "-p", "-J", "-t", s.tag).split("\n") if re.match(PROMPT, l)]
    s.key("/exit"); time.sleep(2)
    fs = cachefiles(c)
    for i, f in enumerate(fs): os.rename(f, "%s/moved-%d" % (c.home, i))
    u = T("b2", "--resume", sid, case=c); u.w("next message"); u.enter(); u.end()
    last = c.reqs[-1]["raw"]; full = "notice 7" in last
    return [("8-screen", shown, "送出後畫面顯示佔位符且不顯示全文=%s" % shown),
            ("8-resume", len(fs) == 1 and full and "paste cache lost" not in u.scr(), "刪除快取後 --resume 送下一則：請求歷史含貼上全文=%s、快取遺失通知=%s；續接畫面顯示全文=%s" % (full, "paste cache lost" in u.scr(), "notice 7" in u.scr())),
            ("INFO-history", True, "送出後按 Up 鍵的輸入列=%s（請求數變化 %d）" % (rows[-1:], len(c.reqs) - before))]
def b3():
    out = []
    for tag, extra in (("b3f", ("--debug-file",)), ("b3e", ("--debug",))):
        c = Case(tag, env={"CLAUDE_CODE_ENABLE_TELEMETRY": "1", "OTEL_LOGS_EXPORTER": "otlp", "OTEL_METRICS_EXPORTER": "otlp", "OTEL_EXPORTER_OTLP_PROTOCOL": "http/json", "OTEL_EXPORTER_OTLP_ENDPOINT": URL + "/otel" + tag, "OTEL_LOG_USER_PROMPTS": "1"}); REQS["otel" + tag] = []
        dbg = c.home + "/dbg.log"; t = T(tag, *(extra + ((dbg,) if extra[0] == "--debug-file" else ())), case=c); t.w(PS + lines("DEBUGMARK-BODY", 10) + PE, 1); t.enter(); t.end()
        logtext = get(dbg) if extra[0] == "--debug-file" else t.scr()
        trans = "".join(get(os.path.join(r, f)) for r, _, fs in os.walk(c.home) for f in fs if f.endswith(".messages.jsonl"))
        out.append(("8-" + extra[0][2:], "[DEBUG]" in logtext and "DEBUGMARK-BODY" not in logtext and "DEBUGMARK-BODY 7" in trans, "%s：除錯輸出 %d 行、含標記=%s；對照 transcript 含標記=%s" % (extra[0], logtext.count("[DEBUG]"), "DEBUGMARK-BODY" in logtext, "DEBUGMARK-BODY 7" in trans)))
        out.append(("INFO-otel-" + tag, True, "設定 OTEL 匯出到本機 stub 後收到 %d 個請求" % len(REQS["otel" + tag])))
    return out
def b4():
    out = []
    for tag, x, want in (("b4l3", lines("l", 3), False), ("b4l4", lines("l", 4), True), ("b4c800", "c" * 800, False), ("b4c801", "c" * 801, True)):
        t = T(tag); t.w(PS + x + PE, 1.2); shown = hold(t.scr()); t.enter(); t.end(); g = t.got()
        out.append(("1t-" + tag[2:], bool(shown) == want and len(g) == 1 and x in g[0], "佔位符=%s（預期折疊=%s）、送出全文=%s" % (shown[:1], want, len(g) == 1 and x in g[0])))
    t = T("b4n"); x, y = lines("first", 5), lines("second", 6); t.w(PS + x + PE, 1); t.w(" and ", .4); t.w(PS + y + PE, 1); h = hold(t.scr()); t.enter(); t.end(); g = t.got()
    out.append(("1n", "[Pasted text #1 +5 lines]" in h and "[Pasted text #2 +6 lines]" in h and len(g) == 1 and (x + " and " + y) in g[0], "兩次貼上的佔位符=%s；請求 %d 次、含兩段全文=%s" % (sorted(set(h)), len(g), bool(g) and (x + " and " + y) in g[0])))
    t = T("b4mark"); x = lines("marked", 10); t.w("typed-part " + PS + x + PE, 1); t.enter(); t.end(); raw = t.c.reqs[0]["req"]["messages"][-1]["content"]
    out.append(("INFO-mark", True, "送給模型的使用者內容（查貼上標記）=%s" % ascii(raw)[:400]))
    return out
def b5():
    out = []
    t = T("b5", term="dumb"); x = lines("dumbline", 5); os.write(t.m, (x + "\n").encode()); t.pump(8, b"STUB-DONE"); t.pump(3); t.end(); g = t.got()
    out.append(("5-dumb", len(g) == 1 and x in g[0], "TERM=dumb 無標記貼上 5 行 → 模型請求 %d 次" % len(g)))
    return out
def big():
    c = Case("big"); t = T("big", case=c); body = ("z" * 1023 + "\n") * 1024; data = (PS + body + PE).encode(); os.set_blocking(t.m, False); off = 0; end = time.time() + 40
    while off < len(data) and time.time() < end:
        _, wr, _ = select.select([], [t.m], [], .05)
        if wr:
            try: off += os.write(t.m, data[off:off + 4096])
            except BlockingIOError: pass
        t.pump(.001)
    os.set_blocking(t.m, True); t.pump(3); shown = hold(t.scr()); t0 = time.time(); t.w("TAILTYPED", 1.0); echo = "TAILTYPED" in t.scr(); t1 = time.time(); os.write(t.m, b"\r")
    r = c.reqs
    while not c.reqs and time.time() < t1 + 20: t.pump(.02)
    lat = (c.reqs[0]["t"] - t1) * 1000 if c.reqs else -1; t.pump(2); t.end()
    full = bool(c.reqs) and c.reqs[0]["last"].count("z" * 1023) == 1024 and "TAILTYPED" in c.reqs[0]["last"]
    return [("NFR-02", off == len(data) and bool(shown) and echo and full and 0 <= lat < 200, "貼上 1 MiB：佔位符=%s、之後可打字=%s、送出全文=%s、Enter 到 stub 收到請求 %.0f ms（上限 200）；螢幕末段「%s」" % (shown[:1], echo, full, lat, one(t.scr()[-200:], 200)))]
def b6():
    """tmux：一般文字快取遺失的通知行數；送出後按 Up 能否回取。"""
    sid = "44444444-2222-4333-8444-555555555555"; c, n = seeded("b6", sid)
    s = c.tui("--resume", sid); s.wait(PROMPT, 30); time.sleep(1); b = len(c.reqs); s.key("[Pasted text #1 +10 lines] tail-b6"); s.wreq(lambda r: "tail-b6" in r["last"]); time.sleep(2)
    h = s.hist(); lost = [l for l in h.split("\n") if "paste cache lost" in l]; s.key("/exit"); put(ROOT + "/b6.screen", h)
    c2 = Case("b6h"); v = c2.tui(); v.wait(PROMPT, 30); v.tm("send-keys", "-t", v.tag, "-l", PS + lines("hist", 10) + PE); time.sleep(1); v.tm("send-keys", "-t", v.tag, "Enter"); v.wait("STUB-DONE"); time.sleep(2)
    v.tm("send-keys", "-t", v.tag, "Up"); time.sleep(1.5); row = [l for l in v.tm("capture-pane", "-p", "-J", "-t", v.tag).split("\n") if re.match(PROMPT, l)]
    m = len(c2.reqs); v.tm("send-keys", "-t", v.tag, "Enter"); time.sleep(3); k = len(c2.reqs) - m; v.key("/exit")
    return [("6-once", n == 1 and len(lost) == 1 and len(c.reqs) - b == 1, "一般終端、按一次 Enter：「paste cache lost」通知 %d 行、請求 %d 次" % (len(lost), len(c.reqs) - b)),
            ("INFO-recall", True, "送出後按 Up：輸入列=%s；再按 Enter 請求 %d 次" % (row[-1:], k))]
def size(tag, n):
    """貼上 n 位元組後打字、送出；回傳 (佔位符, 模型收到的使用者文字)。"""
    c = Case(tag); t = T(tag, case=c); body = ("y" * 99 + "\n") * (n // 100); data = (PS + body + PE).encode(); os.set_blocking(t.m, False); off = 0; end = time.time() + 30
    while off < len(data) and time.time() < end:
        if select.select([], [t.m], [], .05)[1]:
            try: off += os.write(t.m, data[off:off + 4096])
            except BlockingIOError: pass
        t.pump(.001)
    os.set_blocking(t.m, True); t.pump(2); shown = hold(t.scr()); t.w("TAILTYPED", .8); os.write(t.m, b"\r")
    e = time.time() + 15
    while not c.reqs and time.time() < e: t.pump(.1)
    t.pump(1); t.end(); last = c.reqs[0]["last"] if c.reqs else ""
    return shown, last, body
def sizes():
    out = []
    for tag, n in (("sz60k", 60000), ("sz70k", 70000), ("sz200k", 200000)):
        shown, last, body = size(tag, n)
        out.append(("NFR-02-" + tag[2:], body.strip() in last and "TAILTYPED" in last, "貼上 %d 位元組＋打字：佔位符=%s、模型收到 %d 字元、含全文=%s、含後打的字=%s" % (len(body), shown[:1], len(last), body.strip() in last, "TAILTYPED" in last)))
    return out
jobs = [a1, a2, a3, a3t, a4, a5, a6, a7, a8, a9, b1, b2, b3, b4, b5, b6]
for r in par(jobs, 6) + [sizes(), big()]:
    for i, cond, msg in r: info(i[5:], msg) if i.startswith("INFO-") else check(i, cond, msg)
finish()
PY
timeout 280 python3 -I "$ROOT/t.py" "$ROOT" "$BIN" </dev/null; rc=$?
tmux -S "$ROOT/t.sock" kill-server 2>/dev/null
exit $rc
