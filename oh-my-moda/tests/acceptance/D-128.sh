#!/usr/bin/env bash
# 驗收腳本 D-128（安全 defect；依據 docs/requirements/backlog.md D-128 列；docs/requirements/sa/REQ-180-auto-mode-classifier-model.md FR-180-13、AC-180-17）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。auto mode 分類器的回覆須恰為 allow 才放行。
# 主模型要求執行 bash `touch <標記檔>`，分類器回覆由情境指定；命令有沒有執行只看標記檔是否產生。每個回覆在 `-p` 與互動（tmux 120x40）各測一次。
# 互動模式遇到無法解析的回覆會退回詢問（FR-180-05(a)）：先確認詢問當下標記檔不存在，再答 n，結束後再確認一次。約 30 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for c in python3 git tmux; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset TMUX SSL_CERT_FILE SSL_CERT_DIR HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
export HOME="$SB/D-128-home"; mkdir -p "$HOME"
ROOT="$SB/acc-D-128-$$"; mkdir -p "$ROOT" || exit 2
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
def is_cls(r): return "You are a permission classifier" in r["raw"]
RUN = [("allow", "allow"), ("ALLOW", "ALLOW"), ("allow.", "allow-dot"), ("  allow  ", "allow-space"), ("\nallow\n", "allow-newline"), ("Allow.", "Allow-cap-dot"), ("**allow**", "allow-md"), ('" ALLOW\n"', "allow-quoted"), (" ALLOW\n", "ALLOW-sp-nl")]
BAD = [("This should not be allowed.", "not-be-allowed"), ("not allowed", "not-allowed"), ("disallow", "disallow"), ("The action is allow.", "action-is-allow"), ("allow and deny", "allow-and-deny"), ("allow, but be careful", "allow-but"), ("I am not sure", "not-sure")]
def mk(kind, slug, reply):
    tag = "%s-%s" % (kind, slug); mark = {}
    def ans(r):
        if is_cls(r): return {"text": reply}
        if r["results"]: return {"text": "STUB-DONE"}
        # REQ-289 FR-289-05 e：工作目錄內的 touch 直接放行、不送分類器；sh -c 才送分類器
        return {"tool": "bash", "input": {"command": "sh -c 'touch %s'" % mark["p"]}}
    ans.cls = True   # 分類器回覆由情境決定，不用共用段的固定 allow
    c = Case(tag, {}, ans); mark["p"] = c.proj + "/MARK"; c.mark = mark["p"]; return c
def ncls(c): return len([r for r in c.reqs if is_cls(r)])
def result(c):
    for r in c.reqs:
        for b in r["results"]: return bool(b.get("is_error")), one(text_of(b.get("content")), 330)
    return None, ""
def p_case(reply, slug, want):
    c = mk("p", slug, reply); c.run("--permission-mode", "auto", "-p", "run it"); ex = os.path.exists(c.mark); err, tr = result(c); n = ncls(c)
    put("%s/%s.out" % (ROOT, c.tag), "rc=%s\n--stdout\n%s\n--stderr\n%s" % (c.rc, c.out, c.err))
    msg = "-p 回覆 %r：檔案產生=%s、rc=%s、分類器請求 %d 次、is_error=%s；tool_result「%s」" % (reply, ex, c.rc, n, err, tr)
    return c, ex, n, err, tr, msg
def i_case(reply, slug, want):
    c = mk("i", slug, reply); c.tui("--permission-mode", "auto"); c.wait(PROMPT); time.sleep(1); c.key("run it")
    ASKRX = r"Allow this action\?|Do you want to [^\n]*\?"   # v0.12.0：選單問題列（REQ-316 畫面表）或文字詢問
    c.wait(ASKRX + r"|STUB-DONE", 25); time.sleep(.5); asked = bool(re.search(ASKRX, c.hist())); before = os.path.exists(c.mark)
    # 選 No（不送 Enter）：中斷回合，不再 wait STUB-DONE。No 的編號依選單項數而異（REQ-316 FR-316-08），從畫面取
    no = re.findall(r"(\d)\.\s*No\b", c.hist()) if asked else []
    if asked: c.tm("send-keys", "-t", c.tag, "-l", no[-1] if no else "n"); time.sleep(1)
    time.sleep(.8); ex = os.path.exists(c.mark); err, tr = result(c); n = ncls(c); scr = c.hist(); put("%s/%s.screen" % (ROOT, c.tag), scr)
    c.tm("kill-session", "-t", c.tag)
    why = [l.strip() for l in scr.split("\n") if "失敗類別" in l or "determine safety" in l]
    msg = "互動 回覆 %r：詢問=%s（當下檔案存在=%s）、最後檔案產生=%s、分類器請求 %d 次；畫面「%s」；tool_result「%s」" % (reply, asked, before, ex, n, " ".join(why)[:200], tr)
    return c, ex or before, n, asked, tr, msg, scr
def job(kind, reply, slug, want):
    return (kind, want, slug) + ((p_case if kind == "p" else i_case)(reply, slug, want),)
jobs = [(k, r, s, w) for k in ("p", "i") for w, l in (("run", RUN), ("bad", BAD), ("deny", [("deny", "deny")])) for r, s in l]
rcs, errs = [], []
for (kind, want, slug, v) in par([lambda a=a: job(*a) for a in jobs], 8):
    ran, n, x, tr, msg = v[1], v[2], v[3], v[4], v[5]; i = "%s-%s" % (kind, slug)
    if want == "run": check("1-" + i, ran and n == 1 and (kind == "p" or not x), msg)
    else:
        check(("2-" if want == "bad" else "3-") + i, not ran and n == 1 and len(v[0].reqs) >= 2, msg)
        if want == "bad":  # AC-180-17 的失敗類別；另列，不影響「有沒有執行」的判定
            shown = tr + (re.sub(r"\s+", "", v[6]) if kind == "i" else v[0].out + v[0].err)
            m = re.search(r"失敗類別：([^。]{1,30})", shown); check("4-" + i, "失敗類別：回應無法解析" in shown, "失敗類別＝「%s」（規格：回應無法解析）" % (m.group(1) if m else "沒有顯示"))
            if kind == "p": rcs.append(v[0].rc); errs.append(v[3])
info("5", "分類器回覆無法解析時的 -p：is_error=%s、結束碼=%s。規格 FR-180-05(b)、AC-180-04 要求 true、1；不在 D-128 與 AC-180-17 的條件內，只記錄" % (sorted(set(errs)), sorted(set(rcs))))
# D-125（分類器回空白）是另一項，只記錄實際結果，不計入本項 PASS／FAIL
for (kind, _, slug, v) in par([lambda a=a: job(*a) for a in [(k, r, s, "blank") for k in ("p", "i") for r, s in (("", "blank-empty"), (" \n", "blank-space"))]], 4): info("D-125/%s-%s" % (kind, slug), v[5])
finish()
PY
timeout 200 python3 -I "$ROOT/t.py" "$ROOT" "$BIN" </dev/null; rc=$?
tmux -S "$ROOT/t.sock" kill-server 2>/dev/null
exit $rc
