"""qa 驗收腳本共用：127.0.0.1 stub 模型、非互動執行、tmux 120x40 互動。D-094／D-095／D-096／D-100 使用。

用法（在 <ID>.sh 內）：python3 -I - "$SB" "$BIN" "$HERE" <ID> <<'PY' … sys.path.insert(0, sys.argv[3]); from qa_lib import *
匯入時就清掉 OMMD_／OMD_／MODA_／ANTHROPIC_／CLAUDE_CODE_ 環境變數並建立沙盒目錄；每個情境（Case）有自己的假 HOME 與專案目錄。
stub 以 base URL 的第一段路徑分情境：http://127.0.0.1:<port>/<tag>/v1/messages。
"""
import atexit
import http.server
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

SB, BIN, HERE, ID = sys.argv[1:5]
for _k in list(os.environ):
    if re.match(r"(OMMD|OMD|MODA|ANTHROPIC|CLAUDE_CODE)_", _k) or _k.lower() in ("https_proxy", "http_proxy", "all_proxy") or _k == "TMUX":
        del os.environ[_k]
ROOT = "%s/acc-%s-%d" % (os.path.abspath(SB), ID, os.getpid())
os.makedirs(ROOT)
OMMD_TMP = ROOT + "/.ommd-tmp"
if ID not in ("SA-197", "D-164"):      # 這兩支驗證預設位置，自行設定；其餘的 scratchpad 放在本次沙盒，結束時刪除，不留在 /tmp/ommd-<uid>
    os.makedirs(OMMD_TMP)
    os.environ["OMMD_TMPDIR"] = OMMD_TMP
atexit.register(shutil.rmtree, OMMD_TMP, True)
# 例外／中斷／逾時也關掉本次私有 socket 的 tmux server（remain-on-exit 會讓它永久存活）
import atexit, signal
_QA_PID = os.getpid()
def _qa_kill_tmux():
    if os.getpid() == _QA_PID:
        subprocess.run(["tmux", "-S", ROOT + "/t.sock", "kill-server"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
atexit.register(_qa_kill_tmux)
def _qa_on_signal(num, frame):
    _qa_kill_tmux()
    os._exit(128 + num)
for _s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
    if signal.getsignal(_s) != signal.SIG_IGN:
        signal.signal(_s, _qa_on_signal)
FAIL, REQS, ANSWER, LOCK = [], {}, {}, threading.Lock()


def one(s, n=300):
    return re.sub(r"\s+", " ", str(s)).strip()[:n]


def check(i, cond, msg):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(msg, 700)), flush=True)
    if not cond:
        FAIL.append(i)


def info(i, msg):
    print("INFO %s %s" % (i, one(msg, 900)), flush=True)


def text_of(c):
    if isinstance(c, str):
        return c
    if isinstance(c, dict):
        return c.get("text") or text_of(c.get("content") or "")
    return "\n".join(text_of(x) for x in c or [])


class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b)))
        self.end_headers()
        self.wfile.write(b)

    def do_GET(self):
        self._json({"data": [{"id": m, "type": "model", "display_name": m} for m in MODELS], "has_more": False})

    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw)
        tag = self.path.split("/")[1]
        msgs = req.get("messages") or [{}]
        last = msgs[-1].get("content")
        rec = {"req": req, "model": req.get("model"), "last": text_of(last), "tools": [t.get("name") for t in req.get("tools") or []],
               "key": self.headers.get("x-api-key") or (self.headers.get("authorization") or "").replace("Bearer ", ""),
               "results": [b for b in last if isinstance(b, dict) and b.get("type") == "tool_result"] if isinstance(last, list) else []}
        with LOCK:
            REQS.setdefault(tag, []).append(rec)
        t = ANSWER.get(tag, lambda r: {"text": "STUB-DONE"})(rec)
        blk = {"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": t["tool"], "input": t["input"]} if "tool" in t else {"type": "text", "text": t["text"]}
        pre = [{"type": "text", "text": t["text"]}] if "tool" in t and t.get("text") else []   # 同一則回應先說明文字、再工具呼叫
        stop = "tool_use" if "tool" in t else "end_turn"
        base = {"id": "msg_%d" % time.time_ns(), "type": "message", "role": "assistant", "model": req.get("model") or "", "stop_sequence": None}
        try:
            if not req.get("stream"):
                return self._json(dict(base, content=pre + [blk], stop_reason=stop, usage={"input_tokens": 1, "output_tokens": 1}))
            if "tool" in t:
                start, delta = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
            else:
                start, delta = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
            self.send_response(200)
            self.send_header("content-type", "text/event-stream")
            self.end_headers()
            self.close_connection = True
            for e, d in [("message_start", {"message": dict(base, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})}),
                         *[x for i, b in enumerate(pre) for x in (("content_block_start", {"index": i, "content_block": {"type": "text", "text": ""}}),
                                                                  ("content_block_delta", {"index": i, "delta": {"type": "text_delta", "text": b["text"]}}), ("content_block_stop", {"index": i}))],
                         ("content_block_start", {"index": len(pre), "content_block": start}), ("content_block_delta", {"index": len(pre), "delta": delta}),
                         ("content_block_stop", {"index": len(pre)}), ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                         ("message_stop", {})]:
                self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode())
        except (BrokenPipeError, ConnectionResetError):
            pass


MODELS = ["moda"]
SERVER = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
SERVER.daemon_threads = True
threading.Thread(target=SERVER.serve_forever, daemon=True).start()
PORT = SERVER.server_address[1]
URL = "http://127.0.0.1:%d" % PORT


def put(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f:
        f.write(s if isinstance(s, str) else json.dumps(s, ensure_ascii=False))


def script(calls):
    """stub 模型依序呼叫 calls（[(工具, 參數)…]），全部收到結果後回 STUB-DONE。"""
    def f(r):
        n = len([1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"])
        return {"tool": calls[n][0], "input": calls[n][1]} if n < len(calls) else {"text": "STUB-DONE"}
    return f


class Case:
    """一個情境：<ROOT>/<tag>/home 與 <ROOT>/<tag>/proj。layers 的鍵：claude_user、user、project、ommd_json、local、managed、custom。"""
    PATHS = {"claude_user": "home/.claude/settings.json", "user": "home/.ommd/settings.json", "project": "proj/.claude/settings.json",
             "ommd_json": "proj/ommd.json", "local": "proj/.claude/settings.local.json", "managed": "managed.json", "custom": "custom.json"}

    def __init__(self, tag, answer=None, env=None, model="moda", endpoint=True, **layers):
        self.tag, self.d = tag, "%s/%s" % (ROOT, tag)
        self.home, self.proj = self.d + "/home", self.d + "/proj"
        os.makedirs(self.home)
        os.makedirs(self.proj)
        REQS[tag] = []
        if answer:
            ANSWER[tag] = answer
        self.env = dict(os.environ, HOME=self.home, LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1")
        if endpoint:
            self.env.update(OMMD_BASE_URL=URL + "/" + tag, OMMD_API_KEY="qa-fake-" + os.urandom(6).hex())
        if model:
            self.env["OMMD_MODEL"] = model
        self.env.update(env or {})
        for k, v in layers.items():
            put(self.d + "/" + self.PATHS[k], v)
        self.env["OMMD_MANAGED_SETTINGS_FILE"] = self.d + "/managed.json"
        if "managed" not in layers:
            put(self.d + "/managed.json", {})

    @property
    def reqs(self):
        return REQS[self.tag]

    @property
    def results(self):
        return [b for r in self.reqs for b in r["results"]]

    def run(self, *a, t=60, pre=()):
        p = subprocess.run([*pre, "timeout", str(t), BIN, *a], cwd=self.proj, env=self.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.rc, self.out, self.err = p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
        put(self.d + "/run.log", "rc=%s\n--- stdout\n%s\n--- stderr\n%s" % (self.rc, self.out, self.err))
        return self

    def tm(self, *a):
        return subprocess.run(["tmux", "-u", "-S", ROOT + "/t.sock", "-f", "/dev/null", *a], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")

    def tui(self, *a):
        """以 env -i 啟動，環境只含 self.env，不受 tmux 伺服器環境影響。
        不以 timeout 包裝：uutils timeout 會再轉送 SIGINT，一次 Ctrl+C 變成多次。時限改由本函式負責：
        單一會話 TUI_LIMIT 秒後終止 pane 行程（畫面保留）；tmux 伺服器端另排 TUI_TOTAL 秒後 kill-server（驅動器被 SIGKILL 仍有效）。
        輸出量上限為 tmux history-limit。"""
        cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in self.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", BIN, *a])
        with LOCK:
            pid = self.tm("start-server", ";", "set-option", "-g", "history-limit", str(TUI_HISTORY), ";",
                          "new-session", "-d", "-P", "-F", "#{pane_pid}", "-s", self.tag, "-x", "120", "-y", "40", "-c", self.proj, cmd, ";",
                          "set-option", "-g", "remain-on-exit", "on").strip()
            self.tm("run-shell", "-b", "-d", str(TUI_TOTAL), shlex.join(["tmux", "-S", ROOT + "/t.sock", "kill-server"]))
        if pid.isdigit():
            timer = threading.Timer(TUI_LIMIT, self._expire, (int(pid),))
            timer.daemon = True
            timer.start()
        return self

    def _expire(self, pid):
        """只在本會話的 pane 仍是當初啟動的那個行程時終止它。"""
        for sig in (signal.SIGTERM, signal.SIGKILL):
            if self.tm("display-message", "-p", "-t", self.tag, "#{pane_dead} #{pane_pid}").strip() != "0 %d" % pid:
                return
            try:
                os.kill(pid, sig)
            except ProcessLookupError:
                return
            time.sleep(5)

    def screen(self):
        s = self.tm("capture-pane", "-p", "-J", "-S", "-", "-t", self.tag)
        put(self.d + "/screen.txt", s)
        return s

    def key(self, text):
        self.tm("send-keys", "-t", self.tag, "-l", text)
        time.sleep(0.3)
        self.tm("send-keys", "-t", self.tag, "Enter")

    def wait(self, rx, t=20):
        end = time.time() + t
        while time.time() < end:
            if re.search(rx, self.screen(), re.M):
                return True
            time.sleep(0.15)
        return False


PROMPT = r"^\s*[>❯]"
TUI_LIMIT, TUI_TOTAL, TUI_HISTORY = 120, 1800, 2000   # 互動單一會話秒數、整支秒數、保留的捲動列數


def par(fns, n=6):
    with ThreadPoolExecutor(n) as ex:
        return [f.result() for f in [ex.submit(f) for f in fns]]


def finish():
    subprocess.run(["tmux", "-S", ROOT + "/t.sock", "kill-server"], stderr=subprocess.DEVNULL)
    shutil.rmtree(OMMD_TMP, True)      # os._exit 不會執行 atexit
    print("  產物：" + ROOT)
    sys.stdout.flush()
    os._exit(1 if FAIL else 0)


VERSION = one(subprocess.run(["timeout", "30", BIN, "--version"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, env=dict(os.environ, HOME=ROOT)).stdout.decode())
NEW = (lambda m: m is not None and (m[1] == "0" and (m[2] == "1" or int(m[2]) >= 11 or (m[2] == "0" and "-main" in VERSION)) or int(m[1]) > 0))(re.search(r"(\d+)\.(\d+)\.\d+", VERSION))   # v0.11.0 起的行為；0.0.0-main.* 主線建置亦為新版行為
print("  ROOT=%s；%s" % (ROOT, VERSION), flush=True)


def mcp_call(server, tool, args=None):
    """(工具名, 參數)：呼叫 MCP 工具。v0.11.0 起（SA-305）用 mcp__<server>__<tool>；之前用通用的 mcp 工具。"""
    if NEW:
        return "mcp__%s__%s" % (server, tool), args or {}
    return "mcp", {"operation": "call_tool", "server_name": server, "tool_name": tool, "tool_args": args or {}}
