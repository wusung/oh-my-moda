#!/usr/bin/env bash
# 驗收腳本 D-102（defect，無 REQ；依據 backlog D-102 列與 handoff/D-102-swe-20262186.md 的 Acceptance Criteria）。
# 條件：互動模式下 /<外掛技能> 不回 "Unknown command"，且觸發外掛技能；涵蓋 --plugin-dir、--plugin-url、registry 三種來源。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。模型＝127.0.0.1 stub；HOME＝沙盒假 HOME；互動以 tmux 真 TTY 驅動。
# 判定：(a) 畫面不含 "Unknown command"；(b) stub 收到的請求含外掛技能內文 "Reply QA-<名稱>."（代表技能已被載入並送給模型）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for c in python3 tmux; do command -v "$c" >/dev/null || { echo "需要 $c"; exit 2; }; done
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
unset TMUX SSL_CERT_FILE SSL_CERT_DIR HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
export HOME="$SB/D-102-home"; mkdir -p "$HOME"
ROOT="$SB/acc-D-102-$$"; mkdir -p "$ROOT" || exit 2
# 中斷／逾時／提早結束也關掉本次私有 socket 的 tmux server（remain-on-exit 會讓它永久存活）
trap 'tmux -S "$ROOT/t.sock" kill-server 2>/dev/null' EXIT; trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
cat > "$ROOT/t.py" <<'PY'
# ---- 127.0.0.1 stub（/<tag>/… 為模型端點；/zip/… 為 --plugin-url 下載的 .zip）、tmux 120x40 真 TTY 互動 ----
import http.server, io, json, os, re, subprocess, sys, threading, time, zipfile
ROOT, BIN = sys.argv[1:3]; FAIL = []; REQS = {}; LOCK = threading.Lock()
def one(s, n=300): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, good, bad=None):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(good if cond else (bad or good), 700)), flush=True)
    if not cond: FAIL.append(i)
def info(i, s): print("INFO %s %s" % (i, one(s, 700)), flush=True)
def text_of(c):
    if isinstance(c, str): return c
    if isinstance(c, dict): return c.get("text") or text_of(c.get("content") or "")
    return "\n".join(text_of(x) for x in c or [])
def sse(events): return b"".join(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode() for e, d in events)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        if self.path.startswith("/zip/"):
            b = open(ROOT + "/fix/" + self.path.split("/")[-1], "rb").read()
            self.send_response(200); self.send_header("content-type", "application/zip"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"; req = json.loads(raw); tag = self.path.split("/")[1]
        if "count_tokens" in self.path: return self._json({"input_tokens": 1})
        with LOCK: REQS.setdefault(tag, []).append({"raw": raw.decode("utf-8", "replace"), "last": text_of((req.get("messages") or [{}])[-1].get("content"))})
        model = req.get("model") or "moda"; mid = "msg_%d" % time.time_ns(); text = "STUB-DONE"
        try:
            if self.path.endswith("/chat/completions"): return self._json({"id": mid, "object": "chat.completion", "model": model, "choices": [{"index": 0, "message": {"role": "assistant", "content": text}, "finish_reason": "stop"}], "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}})
            if not req.get("stream"): return self._json({"id": mid, "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": text}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
            body = sse([("message_start", {"message": {"id": mid, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                        ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}), ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": text}}), ("content_block_stop", {"index": 0}),
                        ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})])
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError): pass
S = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); S.daemon_threads = True; threading.Thread(target=S.serve_forever, daemon=True).start()
URL = "http://127.0.0.1:%d" % S.server_address[1]
def put(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f: f.write(s)
def plug(d, name):
    # 外掛技能：目錄內 SKILL.md；內文含可辨識標記，供判定技能內文是否送進模型請求
    put(d + "/SKILL.md", "---\nname: %s\ndescription: QA skill %s\n---\nReply QA-%s.\n" % (name, name, name)); return d
class Case:
    def __init__(s, tag):
        s.tag = tag; s.home = "%s/%s/home" % (ROOT, tag); s.proj = "%s/%s/proj" % (ROOT, tag)
        os.makedirs(s.home + "/.ommd"); os.makedirs(s.proj); REQS[tag] = []
        subprocess.run(["git", "-C", s.proj, "init", "-q", "-b", "main"], check=True)
        put(s.proj + "/README", "base\n"); subprocess.run(["git", "-C", s.proj, "add", "README"], check=True)
        subprocess.run(["git", "-C", s.proj, "-c", "user.name=qa", "-c", "user.email=qa@sandbox.invalid", "-c", "commit.gpgsign=false", "commit", "-qm", "init"], check=True)
        s.env = dict(os.environ, HOME=s.home, OMMD_BASE_URL=URL + "/" + tag, OMMD_API_KEY="qa-" + os.urandom(8).hex(), OMMD_MODEL="moda", LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1", GIT_CONFIG_NOSYSTEM="1")
    @property
    def reqs(s): return REQS[s.tag]
    def run(s, *a, t=60):
        p = subprocess.run(["timeout", str(t), BIN, *a], cwd=s.proj, env=s.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        s.rc, s.out, s.err = p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace"); return s
    def tm(s, *a): return subprocess.run(["tmux", "-u", "-S", ROOT + "/t.sock", "-f", "/dev/null", *a], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")
    def tui(s, *a):
        ev = [x for k in s.env if k.startswith(("HOME", "OMMD_", "LANG", "LC_ALL", "PATH", "SSL_CERT", "NO_PROXY", "no_proxy", "GIT_CONFIG")) for x in ("-e", "%s=%s" % (k, s.env[k]))]
        s.tm("new-session", "-d", "-s", s.tag, "-x", "120", "-y", "40", "-c", s.proj, *ev, "timeout", "150", BIN, *a, ";", "set-option", "-g", "remain-on-exit", "on")
        return s
    def hist(s): return s.tm("capture-pane", "-p", "-J", "-S", "-", "-t", s.tag)
    def key(s, text): s.tm("send-keys", "-t", s.tag, "-l", text); time.sleep(0.3); s.tm("send-keys", "-t", s.tag, "Enter")
    def wait(s, rx, t=20):
        end = time.time() + t
        while time.time() < end:
            if re.search(rx, s.hist(), re.M): return True
            time.sleep(0.15)
        return False
    def wreq(s, needle, t=25):
        end = time.time() + t
        while time.time() < end:
            if any(needle in x["raw"] for x in list(s.reqs)): return True
            time.sleep(0.2)
        return False
PROMPT = r"^\s*[>❯]"
def trigger(c, name):
    """互動送出 /<name>，回傳 (技能內文是否進入模型請求, 畫面是否出現 Unknown command, 畫面摘要)"""
    c.wait(PROMPT, 40); time.sleep(1); c.key("/" + name)
    hit = c.wreq("Reply QA-" + name + ".", 25); time.sleep(1); scr = c.hist()
    return hit, "Unknown command" in scr, scr
FIX = ROOT + "/fix"; os.makedirs(FIX)
DIRP = plug(ROOT + "/src/qadir", "qadir")                     # 1：--plugin-dir
URLP = plug(ROOT + "/src/qaurl", "qaurl")                     # 2：--plugin-url（zip）
with zipfile.ZipFile(FIX + "/qaurl.zip", "w") as z:
    for dp, _, fs in os.walk(URLP):
        for f in fs: full = os.path.join(dp, f); z.write(full, os.path.relpath(full, URLP))
REGP = plug(ROOT + "/src/qareg", "qareg")                     # 3：registry（plugin install 後新會話自動載入）

# 1 --plugin-dir
c = Case("dir"); c.tui("--plugin-dir", DIRP)
hit, unk, scr = trigger(c, "qadir")
check("1", hit and not unk, "--plugin-dir 外掛技能 /qadir 觸發，技能內文送進模型請求，無 Unknown command：畫面 " + one(scr, 200),
      "hit=%s unknown=%s 畫面：%s" % (hit, unk, one(scr, 500)))
# 2 --plugin-url
c = Case("url"); c.tui("--plugin-url", URL + "/zip/qaurl.zip")
hit, unk, scr = trigger(c, "qaurl")
check("2", hit and not unk, "--plugin-url 外掛技能 /qaurl 觸發，技能內文送進模型請求，無 Unknown command：畫面 " + one(scr, 200),
      "hit=%s unknown=%s 畫面：%s" % (hit, unk, one(scr, 500)))
# 3 registry（D-092）：先 plugin install 寫入 registry，再開新互動會話（不帶任何 --plugin 旗標）
c = Case("reg"); c.run("plugin", "install", REGP)
info("3-install", "install rc=%s out=%s err=%s" % (c.rc, one(c.out, 120), one(c.err, 200)))
c.tui()
hit, unk, scr = trigger(c, "qareg")
check("3", c.rc == 0 and hit and not unk, "registry 外掛技能 /qareg 觸發，技能內文送進模型請求，無 Unknown command：畫面 " + one(scr, 200),
      "install rc=%s hit=%s unknown=%s 畫面：%s" % (c.rc, hit, unk, one(scr, 500)))
# 3b 探針（不影響判定）：以 REQ-291 S4 的 `外掛:技能` 前綴名稱再試一次，區分「名稱寫法」與「斜線命令找不到外掛技能」
c = Case("pref"); c.tui("--plugin-dir", DIRP)
hit2, unk2, scr2 = trigger(c, "qadir:qadir")
info("3b-prefixed", "/qadir:qadir hit=%s unknown=%s 畫面：%s" % (hit2, unk2, one(scr2, 300)))
# 4 未知名稱仍應回 Unknown command（對照：確認判定能分辨）
c = Case("ctl"); c.tui("--plugin-dir", DIRP)
c.wait(PROMPT, 40); time.sleep(1); c.key("/qanosuch"); time.sleep(3); scr = c.hist()
check("4", "Unknown command" in scr, "對照：不存在的 /qanosuch 仍回 Unknown command（判定有鑑別力）", "對照失敗：畫面 " + one(scr, 500))
print("  產物：" + ROOT); sys.stdout.flush(); os._exit(1 if FAIL else 0)
PY
timeout 300 python3 -I "$ROOT/t.py" "$ROOT" "$BIN" </dev/null; rc=$?
tmux -S "$ROOT/t.sock" kill-server 2>/dev/null
exit $rc
