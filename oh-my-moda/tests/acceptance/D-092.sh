#!/usr/bin/env bash
# 驗收腳本 D-092（defect，無 REQ；依據 /home/ubuntu/Workspace/oh-my-moda/handoff/D-092-swe-20262051.md 修法 1～4 與「lead 裁決」、backlog D-092 列 PM 調整驗收）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。依 PM 裁決以 OMMD_DEBUG=1 的載入訊息驗收（技能本來就不寫進請求）。不連外網；模型＝127.0.0.1 stub；HOME＝沙盒假 HOME。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for c in python3 git tmux; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset TMUX SSL_CERT_FILE SSL_CERT_DIR HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
export HOME="$SB/D-092-home"; mkdir -p "$HOME"
ROOT="$SB/acc-D-092-$$"; mkdir -p "$ROOT" || exit 2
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
        t = {"text": "allow"} if "permission classifier" in rec["raw"] else ANSWER.get(tag, lambda r: {"text": "STUB-DONE"})(rec)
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
def plug(name, skill=None):
    d = "%s/src/%s" % (ROOT, name); put(d + "/SKILL.md", "---\nname: %s\ndescription: QA skill %s\n---\nReply QA-%s.\n" % (skill or name, name, name)); return d
A, B = plug("qaplug"), plug("qagit"); C2 = plug("qaother", "qaplug")
W = ROOT + "/src/qagit"; git(W, "init", "-q", "-b", "main"); git(W, "add", "."); git(W, "commit", "-qm", "v1")
os.makedirs(ROOT + "/fix/qaowner"); subprocess.run(["git", "clone", "-q", "--bare", W, ROOT + "/fix/qaowner/qagit.git"], check=True)
def mk(tag): return Case(tag, {}, env={"OMMD_DEBUG": "1"})
reg = lambda c: c.home + "/.ommd/plugins/registry.json"
def loaded(s, n="qaplug"): return re.search(r"已自動載入 '[^']*%s'" % n, s)
def dbg(s): return " | ".join(l for l in s.splitlines() if "plugin" in l.lower() or "外掛" in l or l.startswith("Warning"))[:400] or "（無外掛訊息）"
T = {k: mk(k) for k in "none on tui git off reon uninst safe bare broken gone nopath conf".split()}
def inst(c, src=A): c.run("plugin", "install", src); c.irc, c.iout = c.rc, c.out + c.err; return c
def name(c): r = jget(reg(c)); return r["plugins"][0]["name"] if r and r.get("plugins") else "?"
def sess(c, *a): c.run(*a, "-p", "hello"); return c
def s_tui():
    c = inst(T["tui"]); c.tui(); c.wait(PROMPT); time.sleep(1); c.key("hello"); c.wait("STUB-DONE", 20); c.scr = c.hist()
def s_git():
    c = T["git"]; put(c.home + "/.gitconfig", '[url "file://%s/fix/"]\n\tinsteadOf = https://github.com/\n' % ROOT); inst(c, "qaowner/qagit"); sess(c)
def s_off(): c = inst(T["off"]); c.run("plugin", "disable", name(c)); c.drc = c.rc; sess(c)
def s_reon(): c = inst(T["reon"]); c.run("plugin", "disable", name(c)); c.run("plugin", "enable", name(c)); sess(c)
def s_un(): c = inst(T["uninst"]); c.run("plugin", "uninstall", name(c)); sess(c)
def s_broken(): c = inst(T["broken"]); put(reg(c), "{not json"); sess(c)
def s_gone():
    c = T["gone"]; d = plug("qagone"); inst(c, d); os.rename(d, d + ".moved"); inst(c, A); sess(c)
def s_nopath(): c = inst(T["nopath"]); r = jget(reg(c)); r["plugins"][0].pop("path", None); put(reg(c), r); sess(c)
def s_conf():
    c = inst(T["conf"]); c.tui("--plugin-dir", C2); c.wait(PROMPT); time.sleep(1); c.key("hello"); c.wait("STUB-DONE", 20); c.scr = c.hist()
par([lambda: sess(T["none"]), lambda: sess(inst(T["on"])), s_tui, s_git, s_off, s_reon, s_un, lambda: sess(inst(T["safe"]), "--safe-mode"), lambda: sess(inst(T["bare"]), "--bare"), s_broken, s_gone, s_nopath, s_conf])
def alive(c): return c.rc == 0 and "STUB-DONE" in c.out
def st(c): return "rc=%s stdout=%s stderr：%s" % (c.rc, one(c.out, 40), dbg(c.err))
c = T["on"]; r = jget(reg(c)) or {}; info("reg", "install rc=%s；registry：%s" % (c.irc, json.dumps(r, ensure_ascii=False)))
check("1a", c.irc == 0 and alive(c) and loaded(c.err), "plugin install <本機目錄> 後新會話 -p 自動載入：" + st(c))
c = T["tui"]; check("1b", loaded(c.scr) and "STUB-DONE" in c.scr, "互動新會話（tmux）自動載入：" + dbg(c.scr), "互動畫面：" + one(c.scr))
c = T["git"]; check("1c", c.irc == 0 and alive(c) and loaded(c.err, "qagit"), "git 來源（owner/repo）安裝後新會話自動載入：" + st(c), "install rc=%s %s｜%s" % (c.irc, one(c.iout), st(c)))
c = T["none"]; check("1d", alive(c) and "外掛" not in c.err and not os.path.exists(reg(c)), "registry 不存在視為空：無警告、未建立 registry；" + st(c))
c = T["off"]; check("2a", c.drc == 0 and alive(c) and "已自動載入" not in c.err, "disable 後不載入：" + st(c))
c = T["reon"]; check("2b", alive(c) and loaded(c.err), "disable 再 enable 後恢復載入：" + st(c))
c = T["uninst"]; check("2c", alive(c) and "已自動載入" not in c.err, "uninstall 後不載入：" + st(c))
for k, f in (("safe", "--safe-mode"), ("bare", "--bare")): c = T[k]; check("3-" + k, alive(c) and "已自動載入" not in c.err, f + " 不載入：" + st(c))
c = T["broken"]; check("4a", alive(c) and re.search(r"^Warning: .*外掛", c.err, re.M), "registry 壞檔只警告、會話照常：" + st(c))
c = T["gone"]; check("4b", alive(c) and re.search(r"^Warning: .*qagone", c.err, re.M) and loaded(c.err), "外掛目錄不見只警告，其餘外掛仍載入：" + st(c))
c = T["nopath"]; check("4c", alive(c) and re.search(r"^Warning: .*未記錄安裝路徑", c.err, re.M) and "已自動載入" not in c.err, "舊 registry 無 path：警告並提示重新 install：" + st(c))
# REQ-311 FR-311-03（AC-311-04）：技能同名只略過衝突的技能，不得略過整個外掛（SA-348 起）；故 registry 外掛仍列為已載入但技能元件數為 0。
# 明確指定者（--plugin-dir）優先沿用 D-092 lead 裁決。
SKIPW = r"Warning: plugin \"qaplug\": skill 'qaplug' is already loaded, skipped"
c = T["conf"]; w = c.scr.replace("\n", ""); put(ROOT + "/conf.screen", c.scr); check("5", re.search(SKIPW, w) and re.search(r"已自動載入 '[^']*qaplug'（0 個元件", w) and not re.search(r"已自動載入 '[^']*qaplug'（[1-9]", w) and "STUB-DONE" in w, "--plugin-dir 與 registry 技能撞名：明確指定者優先、registry 者的同名技能略過並警告：" + dbg(c.scr), "畫面：" + one(c.scr, 600))
# 對照：同一個 registry 外掛、不帶 --plugin-dir（1b 會話）→ 不得有略過警告，元件數為 1
w = T["tui"].scr.replace("\n", ""); check("5-ctl", not re.search(SKIPW, w) and re.search(r"已自動載入 '[^']*qaplug'（1 個元件", w), "對照（無 --plugin-dir）：無撞名警告、技能載入 1 個元件：" + dbg(T["tui"].scr), "畫面：" + one(T["tui"].scr, 600))
finish()
PY
timeout 200 python3 -I "$ROOT/t.py" "$ROOT" "$BIN" </dev/null; rc=$?
tmux -S "$ROOT/t.sock" kill-server 2>/dev/null
exit $rc
