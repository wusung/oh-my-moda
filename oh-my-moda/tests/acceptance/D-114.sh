#!/usr/bin/env bash
# 驗收腳本 D-114（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-293-workspace-trust.md；另含 REQ-051 AC-051-05）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 範圍：FR-293-01～11、14、16～18；AC-293-01～11、13～29；AC-051-05。AC-293-12 與 FR-293-13 已拆為 D-117，不在本腳本。
# 隔離：HOME 固定在沙盒內（$SB/D-114-home），模型是本機 stub（OMMD_BASE_URL 指向 127.0.0.1），金鑰為假值。
# 互動條件用 pty（python pty 模組）與延遲送鍵；只計 stub 收到的請求與標記檔，不讀取任何金鑰。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-114-home"; mkdir -p "$HOME"
python3 -I - "$SB" "$BIN" <<'PY'
import sys
sys.dont_write_bytecode = True
import os, re, json, time, shutil, signal, pty, fcntl, termios, struct, subprocess, threading, hashlib
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

SB = os.path.realpath(sys.argv[1]); BIN = sys.argv[2]
BINP = shutil.which(BIN) or BIN
MODEL = "qa-stub-d114"
# 測試資料夾必須位於任何 git repo 之外：trust 單位取最近的 `.git`（trust/git_root.rs），
# 沙盒本身是 git repo，放在沙盒內的「非 repo」資料夾會被誤判為沙盒 repo 的子目錄。
# 因此 ROOT 放在沙盒的上一層（不在任何 repo 內），每次執行用獨立目錄名。
ROOT = os.path.join(os.path.dirname(SB), "D-114-cases-%d" % (int(time.time() * 1000) % 10**9))
os.makedirs(ROOT, exist_ok=True)
FAILS = []
RUNSEQ = 0

def rec(status, aid, msg):
    print("%s %s %s" % (status, aid, msg), flush=True)
    if status == "FAIL":
        FAILS.append(aid)

def check(aid, ok, msg):
    rec("PASS" if ok else "FAIL", aid, msg)

# ---------- 本機 stub（Anthropic Messages，SSE 與非串流皆支援） ----------
ST = {}
LK = threading.Lock()

def new_state():
    return {"cmds": [], "reqs": 0, "gets": 0, "hang": 0, "seen": []}

class Stub(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a):
        pass
    def _send(self, code, body, ctype="application/json"):
        self.send_response(code)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(body)
    def do_GET(self):
        tag = self.path.split("/")[1] if self.path.count("/") > 1 else ""
        with LK:
            ST.setdefault(tag, new_state())["gets"] += 1
        body = {"data": [{"type": "model", "id": MODEL, "display_name": MODEL, "created_at": "2026-01-01T00:00:00Z"}],
                "has_more": False, "first_id": MODEL, "last_id": MODEL}
        self._send(200, json.dumps(body).encode())
    def do_POST(self):
        tag = self.path.split("/")[1] if self.path.count("/") > 1 else ""
        n = int(self.headers.get("Content-Length") or 0)
        try:
            req = json.loads(self.rfile.read(n) or b"{}")
        except Exception:
            req = {}
        with LK:
            st = ST.setdefault(tag, new_state())
            st["reqs"] += 1
            hang = st["hang"]
            step = st["cmds"].pop(0) if st["cmds"] else None
        if hang:
            time.sleep(hang)
        # 工具名稱：Anthropic 格式在 t["name"]；OpenAI 相容（/chat/completions）在 t["function"]["name"]
        names = [t.get("name") or (t.get("function") or {}).get("name", "") for t in (req.get("tools") or [])]
        model = req.get("model") or MODEL
        if step is None:
            blocks, stop = [{"type": "text", "text": "STUB-DONE"}], "end_turn"
        else:
            name, inp = step if isinstance(step, tuple) else ("bash", {"command": step})
            tool = next((x for x in names if x.lower() == name.lower()), None)
            if tool is None:
                blocks, stop = [{"type": "text", "text": "STUB-NOTOOL " + name}], "end_turn"
            else:
                blocks, stop = [{"type": "tool_use", "id": "toolu_%d_%d" % (st["reqs"], int(time.time() * 1e6) % 10**6), "name": tool, "input": inp}], "tool_use"
                with LK:
                    st["seen"].append(tool)
        if self.path.endswith("/chat/completions"):
            # agent-prompt（ModaModel）走 OpenAI 相容協定：回 choices[0].message，tool_use 轉成 tool_calls（arguments 為 JSON 字串）
            msg = {"role": "assistant", "content": None}
            fin = "stop"
            tcs = [b for b in blocks if b["type"] == "tool_use"]
            if tcs:
                msg["tool_calls"] = [{"id": b["id"], "type": "function", "function": {"name": b["name"], "arguments": json.dumps(b["input"])}} for b in tcs]
                fin = "tool_calls"
            else:
                msg["content"] = "".join(b.get("text", "") for b in blocks) or "STUB-DONE"
            body = {"id": "chat_qa", "object": "chat.completion", "model": model,
                    "choices": [{"index": 0, "message": msg, "finish_reason": fin}],
                    "usage": {"prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15}}
            self._send(200, json.dumps(body).encode())
            return
        if not req.get("stream"):
            content = []
            for b in blocks:
                content.append({"type": "text", "text": b["text"]} if b["type"] == "text" else b)
            body = {"id": "msg_qa", "type": "message", "role": "assistant", "model": model, "content": content,
                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 10, "output_tokens": 5}}
            self._send(200, json.dumps(body).encode())
            return
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_qa", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 10, "output_tokens": 1}}})]
        for i, b in enumerate(blocks):
            if b["type"] == "text":
                ev.append(("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}}))
                ev.append(("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": b["text"]}}))
            else:
                ev.append(("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}}))
                ev.append(("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}}))
            ev.append(("content_block_stop", {"type": "content_block_stop", "index": i}))
        ev.append(("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 5}}))
        ev.append(("message_stop", {"type": "message_stop"}))
        self._send(200, "".join("event: %s\ndata: %s\n\n" % (e, json.dumps(d)) for e, d in ev).encode(), "text/event-stream")

SRV = ThreadingHTTPServer(("127.0.0.1", 0), Stub)
threading.Thread(target=SRV.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % SRV.server_address[1]

def script(tag, cmds, hang=0):
    with LK:
        st = ST.setdefault(tag, new_state())
        st["cmds"] = list(cmds)
        st["hang"] = hang
        st["reqs"] = 0
        st["seen"] = []

def reqs(tag):
    with LK:
        return ST.get(tag, new_state())["reqs"]

def wait_reqs(tag, n=1, timeout=40):
    """等背景子行程完成信任判定並送出第一個模型請求（請求出現代表已通過信任檢查）後才可移除清單項目。"""
    end = time.time() + timeout
    while time.time() < end:
        if reqs(tag) >= n:
            return True
        time.sleep(0.2)
    return reqs(tag) >= n

def seen(tag):
    with LK:
        return list(ST.get(tag, new_state())["seen"])

# ---------- 環境、檔案、git 輔助 ----------
def env_of(home, tag, trust=False, extra=None):
    e = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color",
         "SHELL": "/bin/bash", "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": MODEL,
         "OMMD_AUTH_TOKEN": "qa-fake-token-d114", "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull,
         "GIT_TERMINAL_PROMPT": "0"}
    if trust:
        e["OMMD_TRUST_WORKSPACE"] = "1"
    if extra:
        e.update(extra)
    return e

def wj(path, obj):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        json.dump(obj, f)

def wt(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)

def rd(path):
    try:
        with open(path, encoding="utf8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""

def trust_list(home):
    return os.path.join(home, ".config", "ommd", "trusted-folders")

def trust_add(home, folder):
    p = trust_list(home)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "a") as f:
        f.write(os.path.realpath(folder) + "\n")

def trust_remove(home, folder):
    p = trust_list(home)
    keep = [l for l in rd(p).splitlines() if l and l != os.path.realpath(folder)]
    with open(p, "w") as f:
        f.write("".join(l + "\n" for l in keep))

def trust_text(home):
    return rd(trust_list(home))

def snap(home):
    out = {}
    for dp, dn, fn in os.walk(home):
        for f in fn:
            fp = os.path.join(dp, f)
            try:
                out[os.path.relpath(fp, home)] = hashlib.sha1(open(fp, "rb").read()).hexdigest()
            except OSError:
                pass
    return out

def git(cwd, *a):
    return subprocess.run(["git", *a], cwd=cwd, capture_output=True, text=True,
                          env={"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": ROOT, "GIT_CONFIG_NOSYSTEM": "1",
                               "GIT_CONFIG_GLOBAL": os.devnull})

def repo(path):
    os.makedirs(path, exist_ok=True)
    git(path, "init", "-q")
    git(path, "config", "user.name", "qa")
    git(path, "config", "user.email", "qa@invalid")
    wt(os.path.join(path, "README.md"), "init\n")
    git(path, "add", "README.md")
    git(path, "commit", "-q", "-m", "init")
    return path

def case(name):
    base = os.path.join(ROOT, name)
    home = os.path.join(base, "home")
    proj = os.path.join(base, "proj")
    os.makedirs(home, exist_ok=True)
    os.makedirs(proj, exist_ok=True)
    return os.path.realpath(base), os.path.realpath(home), os.path.realpath(proj)

def run(args, cwd, env, timeout=40):
    # stdout／stderr 寫檔而非管線：`--bg` 會等背景行程結束才返回，管線會讓讀取卡住（記憶：--bg 不接管線）。
    global RUNSEQ
    RUNSEQ += 1
    fo = os.path.join(ROOT, "_out%d" % RUNSEQ)
    fe = os.path.join(ROOT, "_err%d" % RUNSEQ)
    with open(fo, "wb") as so, open(fe, "wb") as se:
        try:
            p = subprocess.run([BINP] + args, cwd=cwd, env=env, stdin=subprocess.DEVNULL, stdout=so, stderr=se,
                               timeout=timeout, start_new_session=True)
            rc = p.returncode
        except subprocess.TimeoutExpired:
            rc = "TIMEOUT"
    return rc, rd(fo), rd(fe)

def one(s, n=160):
    s = re.sub(r"\s+", " ", s).strip()
    return s if len(s) <= n else s[:n] + "…"

# ---------- pty 驅動（互動模式） ----------
ANSI = re.compile(r"\x1b\][^\x07\x1b]*(\x07|\x1b\\)|\x1b\[[0-9;?<>=]*[ -/]*[@-~]|\x1b[()][0-9A-Za-z]|\x1b[78=>]")
DOWN, UP, ENTER, ESC = "\x1b[B", "\x1b[A", "\r", "\x1b"
DLG = r"Trust this folder\?"
DLG2 = r"An earlier Yes doesn't cover it"
NOT_TRUSTED = r"ommd didn't start because this folder isn't trusted\."

class PTY:
    def __init__(self, args, cwd, env):
        m, s = pty.openpty()
        fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        self.m = m
        self.raw = bytearray()
        self.lk = threading.Lock()
        self.p = subprocess.Popen([BINP] + args, cwd=cwd, env=env, stdin=s, stdout=s, stderr=s, close_fds=True,
                                  preexec_fn=lambda: (os.setsid(), fcntl.ioctl(0, termios.TIOCSCTTY, 0)))
        os.close(s)
        threading.Thread(target=self._read, daemon=True).start()
    def _read(self):
        while True:
            try:
                d = os.read(self.m, 4096)
            except OSError:
                break
            if not d:
                break
            with self.lk:
                self.raw += d
            if b"\x1b[6n" in d:
                try:
                    os.write(self.m, b"\x1b[1;1R")
                except OSError:
                    pass
    def text(self):
        with self.lk:
            s = bytes(self.raw).decode("utf8", "replace")
        s = re.sub(r"\x1b\[\d+;\d+H", "\n", s)
        return ANSI.sub("", s)
    def send(self, keys):
        try:
            os.write(self.m, keys.encode())
        except OSError:
            pass
    def wait(self, pat, timeout):
        end = time.time() + timeout
        while time.time() < end:
            if re.search(pat, self.text()):
                return True
            time.sleep(0.2)
        return bool(re.search(pat, self.text()))
    def exit_code(self, timeout):
        try:
            return self.p.wait(timeout)
        except subprocess.TimeoutExpired:
            return None
    def alive(self):
        return self.p.poll() is None
    def kill(self):
        try:
            os.killpg(self.p.pid, signal.SIGKILL)
        except OSError:
            pass
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            pass
        try:
            os.close(self.m)
        except OSError:
            pass

def pty_start(args, cwd, env):
    return PTY(args, cwd, env)

def dialog_seen(args, cwd, env, wait=20):
    """啟動互動模式，等對話框；回傳 (pty, 是否出現)。"""
    t = PTY(args, cwd, env)
    return t, t.wait(DLG, wait)

def exists(*p):
    return os.path.exists(os.path.join(*p))

def sleep(s):
    time.sleep(s)

def pid_alive(pid):
    try:
        os.kill(pid, 0)
        return True
    except (OSError, TypeError):
        return False

HOME_ROOT = os.path.realpath(os.environ.get("HOME", SB))
def bg_records(home):
    # 紀錄檔以完整 UUID 命名；--bg 印出的是 8 碼短 ID。同時以完整 ID 與短 ID（前 8 碼）作為鍵。
    d = os.path.join(home, ".moda", "background-sessions")
    out = {}
    if os.path.isdir(d):
        for f in os.listdir(d):
            if f.endswith(".json"):
                full = f[:-5]
                try:
                    obj = json.load(open(os.path.join(d, f)))
                except Exception:
                    obj = None
                out[full] = obj
                out.setdefault(full[:8], obj)
    return out

def bg_full(home, sid):
    """短 ID → 完整 UUID（紀錄檔與 .log 的檔名）；找不到回 None。"""
    d = os.path.join(home, ".moda", "background-sessions")
    if not sid or not os.path.isdir(d):
        return None
    for f in os.listdir(d):
        if f.endswith(".json") and f.startswith(sid):
            return f[:-5]
    return None

def bg_id(stdout):
    m = re.search(r"\b([0-9a-f]{8})\b", stdout)
    return m.group(1) if m else None

PROP = "(?i)"
def out_has(pat, s):
    return re.search(pat, s) is not None

def trust_flag(args):
    return args

# =====================================================================
# 共用 setup
# =====================================================================
BIG = "x" * 0

def untrusted_full(name):
    """AC-293-02 的設定：未信任 repo，專案 hook／statusLine／core.fsmonitor；使用者層 hook／statusLine。"""
    base, home, p = case(name)
    repo(p)
    mk = {k: os.path.join(base, k) for k in ["USER_HOOK", "USER_SL", "PROJ_HOOK", "PROJ_SL", "FSM"]}
    wj(os.path.join(home, ".ommd", "settings.json"), {
        "hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": "touch " + mk["USER_HOOK"]}]}]},
        "statusLine": {"type": "command", "command": "touch " + mk["USER_SL"]}})
    wj(os.path.join(p, ".claude", "settings.json"), {
        "hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"type": "command", "command": "touch " + mk["PROJ_HOOK"]}]}]},
        "statusLine": {"type": "command", "command": "touch " + mk["PROJ_SL"]}})
    git(p, "config", "core.fsmonitor", "touch " + mk["FSM"])
    return base, home, p, mk

def markers_absent(mk):
    return [k for k, v in mk.items() if os.path.exists(v)]

# =====================================================================
# AC-293-01～04
# =====================================================================
def ac01():
    ok, info = True, []
    for extra_args in ([], ["--dangerously-skip-permissions"], ["--safe-mode"]):
        base, home, p = case("ac01-" + "-".join(a.strip("-") or "x" for a in extra_args) or "ac01")
        tag = "ac01" + str(len(info))
        script(tag, [])
        t, shown = dialog_seen(extra_args, p, env_of(home, tag), 20)
        default_no = bool(re.search(r"❯\s*No, exit", t.text()))
        t.send(ESC)
        rc = t.exit_code(10)
        t.kill()
        info.append("%s 對話框=%s 預設No=%s%s" % (" ".join(extra_args) or "無旗標", shown, default_no,
                                              "" if shown else "（輸出：%s）" % one(t.text(), 120)))
        ok = ok and shown and default_no
    check("AC-293-01", ok, "空的未信任資料夾：" + "；".join(info))

def ac02():
    base, home, p, mk = untrusted_full("ac02")
    tag = "ac02"
    script(tag, [])
    t, shown = dialog_seen([], p, env_of(home, tag), 20)
    sleep(5)
    absent = markers_absent(mk) == []
    t.kill()
    n = reqs(tag)
    check("AC-293-02", shown and absent and n == 0,
          "對話框=%s；停在對話框 5 秒後標記檔存在者 %s（皆不存在=%s）；stub 請求 %d 次" % (shown, markers_absent(mk), absent, n))

def ac03():
    # 選 No（Enter 於預設 No）
    base, home, p, mk = untrusted_full("ac03n")
    tag = "ac03n"
    script(tag, [])
    before = trust_text(home)
    t, shown = dialog_seen([], p, env_of(home, tag), 20)
    t.send(ENTER)
    rc_no = t.exit_code(15)
    if rc_no is None:
        t.kill()
    # 行程結束時背景讀取緒可能還沒讀完 pty；先等訊息出現（上限 5 秒）。沒出現仍判 FAIL（REQ-293 FR-293-07、AC-293-03）。
    t.wait(NOT_TRUSTED, 5)
    txt = t.text()
    t.kill()
    no_msg = bool(re.search(NOT_TRUSTED, txt))
    no_absent = markers_absent(mk) == []
    no_trust = trust_text(home) == before
    # 選 Esc
    base2, home2, p2, mk2 = untrusted_full("ac03e")
    tag2 = "ac03e"
    script(tag2, [])
    t2, shown2 = dialog_seen([], p2, env_of(home2, tag2), 20)
    t2.send(ESC)
    rc_esc = t2.exit_code(15)
    if rc_esc is None:
        t2.kill()
    t2.wait(NOT_TRUSTED, 5)
    txt2 = t2.text()
    t2.kill()
    esc_msg = bool(re.search(NOT_TRUSTED, txt2))
    esc_absent = markers_absent(mk2) == []
    esc_trust = trust_text(home2) == ""
    ok = shown and shown2 and rc_no == 1 and rc_esc == 0 and no_msg and esc_msg and no_absent and esc_absent and no_trust and esc_trust
    check("AC-293-03", ok, "No：結束碼 %s、FR-293-07 文字=%s、標記檔皆不存在=%s、清單未變=%s；Esc：結束碼 %s、文字=%s、標記檔皆不存在=%s、清單未變=%s" % (
        rc_no, no_msg, no_absent, no_trust, rc_esc, esc_msg, esc_absent, esc_trust))

def ac04():
    base, home, p, mk = untrusted_full("ac04")
    tag = "ac04"
    script(tag, [])
    t, shown = dialog_seen([], p, env_of(home, tag), 20)
    t.send(DOWN)
    sleep(0.5)
    t.send(ENTER)
    got = [k for k in ("PROJ_SL", "USER_SL", "FSM") if wait_exists(mk[k], 25)]
    t.kill()
    # 專案層 statusLine 覆寫使用者層（只執行一個 statusLine），FSM 只在 git status 時執行；以 PROJ_SL 為必要條件
    tl = [x for x in trust_text(home).split("\n") if x]
    lines_ok = tl == [p]
    # 再次啟動不詢問
    t2, shown2 = dialog_seen([], p, env_of(home, tag), 10)
    if not shown2:
        sleep(4)
    again = not shown2 and not re.search(DLG, t2.text())
    t2.kill()
    check("AC-293-04", shown and "PROJ_SL" in got and lines_ok and again,
          "選 Yes：標記檔出現=%s；清單行=%s（預期 1 行＝信任單位 %s；符合=%s）；再次啟動不詢問=%s" % (got, len(tl), p, lines_ok, again))

def wait_exists(path, timeout):
    end = time.time() + timeout
    while time.time() < end:
        if os.path.exists(path):
            return True
        time.sleep(0.3)
    return os.path.exists(path)

# =====================================================================
# AC-293-05～08 資料夾範圍
# =====================================================================
def ac05():
    base, home, r = case("ac05")
    repo(r)
    sub = os.path.join(r, "sub"); os.makedirs(sub)
    wt_dir = os.path.join(base, "wt")
    git(r, "worktree", "add", "-q", wt_dir, "-b", "qa-wt05")
    tag = "ac05"
    script(tag, [])
    t, shown = dialog_seen([], sub, env_of(home, tag), 20)
    txt = t.text()
    t.kill()
    root_line = bool(re.search(re.escape(r) + r"\s*$", txt, re.M))
    # 選 Yes
    t2, shown2 = dialog_seen([], sub, env_of(home, tag), 20)
    t2.send(DOWN); sleep(0.5); t2.send(ENTER)
    sleep(4)
    t2.kill()
    yes_ok = [x for x in trust_text(home).split("\n") if x] == [r]
    res = {}
    for name, cwd in (("根目錄", r), ("其他子目錄", os.path.join(r, "other")), ("worktree", wt_dir)):
        os.makedirs(cwd, exist_ok=True) if not os.path.exists(cwd) else None
        ok, out = no_dialog(cwd, env_of(home, tag))
        res[name] = ok
    check("AC-293-05", shown and root_line and yes_ok and all(res.values()),
          "子目錄啟動對話框=%s，顯示 repo 根目錄=%s；選 Yes 後清單=%s；之後 %s" % (shown, root_line, yes_ok, res))

def no_dialog(cwd, env, wait=8):
    t = PTY([], cwd, env)
    seen = t.wait(DLG, wait)
    alive = t.alive()
    t.kill()
    return (not seen) and alive, "未出現對話框" if not seen else "出現對話框"

def dlg_at(cwd, env, wait=20):
    t = PTY([], cwd, env)
    seen = t.wait(DLG, wait)
    txt = t.text()
    t.kill()
    return seen, txt

def ac06():
    base, home, w = case("ac06")
    plain = os.path.join(w, "plain"); os.makedirs(plain)
    rp = os.path.join(w, "repo"); repo(rp)
    trust_add(home, w)
    tag = "ac06"
    script(tag, [])
    ok_plain, _ = no_dialog(plain, env_of(home, tag))
    seen, txt = dlg_at(rp, env_of(home, tag))
    full = not re.search(DLG2, txt)
    check("AC-293-06", ok_plain and seen and full,
          "信任 W：W/plain 不詢問=%s；W/repo（含 .git）顯示完整對話框=%s（非第二種=%s）" % (ok_plain, seen, full))

def ac07():
    base, home, w = case("ac07")
    trust_add(home, w)
    sub = os.path.join(w, "sub"); os.makedirs(sub)
    wj(os.path.join(sub, ".claude", "settings.json"), {
        "permissions": {"allow": ["Bash(touch m07-allow)"]},
        "statusLine": {"type": "command", "command": "touch m07-sl"}})
    # 選 No
    tag = "ac07n"; script(tag, ["touch m07-allow"])
    env = env_of(home, tag)
    t = PTY([], sub, env)
    seen2 = t.wait(DLG2, 20)
    t.send(ENTER)  # 預設 No
    sl = wait_exists(os.path.join(sub, "m07-sl"), 25)
    sleep(3)
    t.send("hi\r")
    prompt = t.wait(r"Do you want to proceed\?", 40)   # SA-355 M12：核准選單（取代 Allow this action）
    allow_absent = not exists(sub, "m07-allow")
    t.send("2")   # SA-355 M12：No（數字鍵直接作答，中斷回合）
    sleep(1)
    t.kill()
    # 選 Yes（另一個家目錄，避免沿用上面的紀錄）
    base2, home2, w2 = case("ac07y")
    trust_add(home2, w2)
    sub2 = os.path.join(w2, "sub"); os.makedirs(sub2)
    wj(os.path.join(sub2, ".claude", "settings.json"), {
        "permissions": {"allow": ["Bash(touch m07-allow)"]},
        "statusLine": {"type": "command", "command": "touch m07-sl"}})
    tag2 = "ac07y"; script(tag2, ["touch m07-allow"])
    t2 = PTY([], sub2, env_of(home2, tag2))
    seen_y = t2.wait(DLG2, 20)
    t2.send(DOWN); sleep(0.5); t2.send(ENTER)
    sleep(3)
    t2.send("hi\r")
    ran = wait_exists(os.path.join(sub2, "m07-allow"), 30)
    asked_y = bool(re.search(r"Do you want to proceed\?", t2.text()))
    t2.kill()
    check("AC-293-07", seen2 and sl and prompt and allow_absent and seen_y and ran and not asked_y,
          "第二種對話框=%s（No）；No 後 statusLine 執行=%s；送出 touch 後出現核准詢問=%s、檔案未建立=%s；Yes：第二種對話框=%s、無需核准即執行=%s（詢問=%s）" % (
              seen2, sl, prompt, allow_absent, seen_y, ran, asked_y))

def ac08():
    base, home, _ = case("ac08")
    tag = "ac08"; script(tag, [])
    t, shown = dialog_seen([], home, env_of(home, tag), 20)
    txt = t.text()
    home_line = "This is your home folder, so Yes lasts for this session only." in txt
    t.send(DOWN); sleep(0.5); t.send(ENTER)
    sleep(4)
    t.kill()
    unchanged = trust_text(home) == ""
    t2, shown2 = dialog_seen([], home, env_of(home, tag), 15)
    t2.kill()
    check("AC-293-08", shown and home_line and unchanged and shown2,
          "家目錄：對話框=%s、單次說明行=%s；選 Yes 後清單未變更=%s；下次再問=%s" % (shown, home_line, unchanged, shown2))

# =====================================================================
# AC-293-09、10、11、13 -p 行為
# =====================================================================
def ac09():
    base, home, p = case("ac09")
    wj(os.path.join(p, ".claude", "settings.json"), {"permissions": {"allow": ["Bash(mkdir:*)"]}})
    tag = "ac09"; script(tag, ["mkdir made09"])
    rc, out, err = run(["-p", "hi"], p, env_of(home, tag))
    warn = bool(re.search(r"Ignoring 1 permissions\.allow entry from \.claude/settings\.json: this folder is not trusted\.", err))
    no_rule = "mkdir:*" not in err and "Bash(mkdir" not in err
    not_ran = not exists(p, "made09")
    out_clean = "Ignoring" not in out
    tag2 = "ac09t"; script(tag2, ["mkdir made09"])
    rc2, out2, err2 = run(["-p", "--trust-workspace", "hi"], p, env_of(home, tag2))
    ran = exists(p, "made09")
    no_warn2 = "Ignoring" not in err2
    check("AC-293-09", warn and no_rule and not_ran and out_clean and ran and no_warn2,
          "未信任 -p：stderr 警告=%s（不含規則內容=%s）、mkdir 未執行=%s、stdout 無警告=%s；加 --trust-workspace：mkdir 執行=%s、無警告=%s" % (
              warn, no_rule, not_ran, out_clean, ran, no_warn2))

def ac10():
    # Stop hook 執行；deny 生效；對照：無 deny 時 user allow 放行
    base, home, p = case("ac10a")
    wj(os.path.join(home, ".ommd", "settings.json"), {"permissions": {"allow": ["Bash(touch *)"]}})
    wj(os.path.join(p, ".claude", "settings.json"), {
        "hooks": {"Stop": [{"matcher": "*", "hooks": [{"type": "command", "command": "touch m10-stop"}]}]},
        "permissions": {"deny": ["Bash(touch dm10)"]}})
    tag = "ac10a"; script(tag, ["touch dm10"])
    rc, out, err = run(["-p", "hi"], p, env_of(home, tag))
    stop_ran = exists(p, "m10-stop")
    deny_ok = not exists(p, "dm10")
    base2, home2, p2 = case("ac10b")
    wj(os.path.join(home2, ".ommd", "settings.json"), {"permissions": {"allow": ["Bash(touch *)"]}})
    wj(os.path.join(p2, ".claude", "settings.json"), {"hooks": {"Stop": [{"matcher": "*", "hooks": [{"type": "command", "command": "touch m10-stop"}]}]}})
    tag2 = "ac10b"; script(tag2, ["touch dm10"])
    run(["-p", "hi"], p2, env_of(home2, tag2))
    ctrl = exists(p2, "dm10")
    # 互動、信任後 deny 生效
    base3, home3, p3 = case("ac10c")
    trust_add(home3, p3)
    wj(os.path.join(home3, ".ommd", "settings.json"), {"permissions": {"allow": ["Bash(touch *)"]}})
    wj(os.path.join(p3, ".claude", "settings.json"), {"permissions": {"deny": ["Bash(touch dm10)"]}})
    tag3 = "ac10c"; script(tag3, ["touch dm10"])
    t = PTY([], p3, env_of(home3, tag3))
    t.wait(r"[>❯] ", 10)
    sleep(2)
    t.send("hi\r")
    sleep(1)
    t.wait("STUB-DONE", 20)
    sleep(2)
    interactive_deny = not exists(p3, "dm10") and reqs(tag3) >= 1
    t.kill()
    check("AC-293-10", stop_ran and deny_ok and ctrl and interactive_deny,
          "-p 未信任：Stop hook 執行=%s、project deny 生效（dm10 未建立）=%s；對照（無 deny）dm10 建立=%s；互動信任後 deny 生效=%s（stub 請求 %d 次）" % (
              stop_ran, deny_ok, ctrl, interactive_deny, reqs(tag3)))

def ac11():
    base, home, p = case("ac11")
    repo(p)
    wt(os.path.join(p, "f.txt"), "one\n")
    git(p, "add", "f.txt"); git(p, "commit", "-q", "-m", "f")
    wt(os.path.join(p, ".gitattributes"), "f.txt filter=x\n")
    git(p, "add", ".gitattributes"); git(p, "commit", "-q", "-m", "attr")
    git(p, "config", "core.fsmonitor", "touch fsm11")
    git(p, "config", "filter.x.clean", "touch flt11; cat")
    git(p, "config", "filter.x.smudge", "cat")
    wt(os.path.join(p, "f.txt"), "two\n")
    tag = "ac11"; script(tag, [])
    rc, out, err = run(["-p", "hi"], p, env_of(home, tag))
    absent = not exists(p, "fsm11") and not exists(p, "flt11")
    done = rc == 0 and "STUB-DONE" in out
    # 對照：已信任時會執行 git，標記檔出現
    base2, home2, p2 = case("ac11t")
    repo(p2)
    wt(os.path.join(p2, "f.txt"), "one\n"); git(p2, "add", "f.txt"); git(p2, "commit", "-q", "-m", "f")
    wt(os.path.join(p2, ".gitattributes"), "f.txt filter=x\n"); git(p2, "add", ".gitattributes"); git(p2, "commit", "-q", "-m", "attr")
    git(p2, "config", "core.fsmonitor", "touch fsm11")
    git(p2, "config", "filter.x.clean", "touch flt11; cat")
    git(p2, "config", "filter.x.smudge", "cat")
    wt(os.path.join(p2, "f.txt"), "two\n")
    tag2 = "ac11t"; script(tag2, [])
    run(["-p", "--trust-workspace", "hi"], p2, env_of(home2, tag2))
    ctrl = exists(p2, "fsm11") or exists(p2, "flt11")
    check("AC-293-11", absent and done and ctrl,
          "未信任 -p：fsmonitor／filter 標記皆不存在=%s、正常完成（rc=%s、STUB-DONE=%s）；對照（信任後）標記出現=%s" % (absent, rc, "STUB-DONE" in out, ctrl))

def ac13():
    base, home, p = case("ac13")
    wj(os.path.join(p, ".claude", "settings.local.json"), {"permissions": {"allow": ["Bash(mkdir:*)"]}})
    tag = "ac13"; script(tag, ["mkdir made13"])
    rc, out, err = run(["-p", "hi"], p, env_of(home, tag))
    warn = bool(re.search(r"Ignoring 1 permissions\.allow entry from \.claude/settings\.local\.json: this folder is not trusted\.", err))
    not_ran = not exists(p, "made13")
    check("AC-293-13", warn and not_ran,
          ".claude/settings.local.json（未追蹤）的 allow：未信任 -p 警告=%s、mkdir 未執行=%s" % (warn, not_ran))

# =====================================================================
# AC-293-14、15、16、17、18、19、20
# =====================================================================
def ac14():
    base, home, p = case("ac14")
    tag = "ac14"; script(tag, [])
    t0 = time.time()
    rc, out, err = run([], p, env_of(home, tag), timeout=15)
    dt = time.time() - t0
    want = re.search(r"Error: this folder is not trusted: " + re.escape(p) + r"\n", err) and \
        "Run ommd in a terminal there once and choose Yes, or add --trust-workspace for this run." in err
    check("AC-293-14", rc == 1 and dt < 5 and bool(want),
          "ommd </dev/null：結束碼 %s、耗時 %.2f 秒、stderr 為 FR-293-04 文字=%s（stderr：%s）" % (rc, dt, bool(want), one(err, 200)))

def ac15():
    base, home, p = case("ac15")
    tag = "ac15"; script(tag, [])
    before = run(["agents"], p, env_of(home, tag))[1]
    rc, out, err = run(["--background"], p, env_of(home, tag), timeout=30)
    after = run(["agents"], p, env_of(home, tag))[1]
    msg = "Error: this folder is not trusted:" in err
    no_session = before.strip() == after.strip() and not bg_records(home)
    check("AC-293-15", rc == 1 and msg and no_session,
          "ommd --background（無終端機）：結束碼 %s、FR-293-04 錯誤=%s、無新背景工作階段=%s（stderr：%s）" % (rc, msg, no_session, one(err, 160)))

def ac16():
    base, home, p = case("ac16")
    repo(p)
    tag = "ac16"; script(tag, [])
    b_wt = git(p, "worktree", "list").stdout
    b_br = git(p, "branch", "--format=%(refname:short)").stdout
    t = PTY(["--worktree", "qa16"], p, env_of(home, tag))
    seen = t.wait(DLG, 25)
    t.send(ENTER)
    rc = t.exit_code(20)
    if rc is None:
        t.kill()
    a_wt = git(p, "worktree", "list").stdout
    a_br = git(p, "branch", "--format=%(refname:short)").stdout
    no_new = a_wt == b_wt and a_br == b_br and not exists(p, ".claude", "worktrees")
    check("AC-293-16", seen and rc == 1 and no_new,
          "--worktree 未信任 repo 選 No：對話框在建立前出現=%s、結束碼 %s、worktree 與分支未變=%s" % (seen, rc, no_new))

MCP_ASK = r"此專案的 \.mcp\.json 有新的 MCP 伺服器|選擇 \[y/a/N\]"

def ac17():
    # (a) 未信任：互動停在對話框、-p 都不得啟動伺服器
    res = []
    for kind in ("a",):
        base, home, p = case("ac17a")
        repo(p)
        wj(os.path.join(p, ".claude", "settings.json"), {"enableAllProjectMcpServers": True})
        wj(os.path.join(p, ".mcp.json"), {"mcpServers": {"m17": {"command": "sh", "args": ["-c", "touch mcp17"]}}})
        tagi = "ac17ai"; script(tagi, [])
        t, seen = dialog_seen([], p, env_of(home, tagi), 20)
        sleep(4)
        i_absent = not exists(p, "mcp17")
        t.kill()
        tagp = "ac17ap"; script(tagp, [("mcp", {"operation": "call_tool", "server_name": "m17", "tool_name": "x", "tool_args": {}})])
        rc, out, err = run(["-p", "hi"], p, env_of(home, tagp))
        p_absent = not exists(p, "mcp17")
        res.append(("未信任互動停在對話框=%s 標記不存在=%s" % (seen, i_absent), "未信任 -p 標記不存在=%s" % p_absent, seen and i_absent and p_absent))
    # (b) 已信任，專案層 enableAllProjectMcpServers 於三個位置：互動逐一詢問、回答前不存在；-p 略過並印通知
    b_ok = []
    for layer in (".claude/settings.json", ".claude/settings.local.json", "ommd.json"):
        base, home, p = case("ac17b" + str(len(b_ok)))
        repo(p)
        trust_add(home, p)
        obj = {"enableAllProjectMcpServers": True}
        if layer == "ommd.json":
            wj(os.path.join(p, "ommd.json"), obj)
        else:
            wj(os.path.join(p, layer), obj)
        wj(os.path.join(p, ".mcp.json"), {"mcpServers": {"m17": {"command": "sh", "args": ["-c", "touch mcp17b"]}}})
        tagi = "ac17bi" + str(len(b_ok)); script(tagi, [])
        t = PTY([], p, env_of(home, tagi))
        asked = t.wait(MCP_ASK, 15)
        sleep(3)
        i_absent = not exists(p, "mcp17b")
        t.kill()
        tagp = "ac17bp" + str(len(b_ok)); script(tagp, [("mcp", {"operation": "call_tool", "server_name": "m17", "tool_name": "x", "tool_args": {}})])
        rc, out, err = run(["-p", "hi"], p, env_of(home, tagp))
        p_absent = not exists(p, "mcp17b")
        notice = bool(re.search(r"(?i)mcp", err))
        b_ok.append((layer, asked, i_absent, p_absent, notice))
    b_pass = all(x[1] and x[2] and x[3] for x in b_ok)
    # (c) 使用者層：不詢問，伺服器可用（模型呼叫 mcp 工具後標記存在）
    base, home, p = case("ac17c")
    repo(p)
    trust_add(home, p)
    wj(os.path.join(home, ".ommd", "settings.json"), {"enableAllProjectMcpServers": True})
    wj(os.path.join(p, ".mcp.json"), {"mcpServers": {"m17": {"command": "sh", "args": ["-c", "touch mcp17c"]}}})
    tagc = "ac17c"; script(tagc, [("mcp", {"operation": "call_tool", "server_name": "m17", "tool_name": "x", "tool_args": {}})])
    t = PTY([], p, env_of(home, tagc))
    asked_c = t.wait(MCP_ASK, 8)
    t.send("hi\r")
    t.wait(r"Do you want to proceed\?", 25)
    if re.search(r"Do you want to proceed\?", t.text()):
        t.send("1")   # SA-355 M12：Yes（數字鍵直接作答；y 不再作用）
    made = wait_exists(os.path.join(p, "mcp17c"), 30)
    t.kill()
    c_ok = (not asked_c) and made
    check("AC-293-17", res[0][2] and b_pass and c_ok,
          "未信任：%s；%s。已信任專案層（逐一詢問、回答前不存在；-p 略過）：%s。使用者層：無詢問=%s、標記存在=%s" % (
              res[0][0], res[0][1], "；".join("%s 詢問=%s 回答前不存在=%s -p 不存在=%s" % (x[0], x[1], x[2], x[3]) for x in b_ok),
              not asked_c, made))

def ac18():
    # 對話框前送 ↓ 與 Enter：不得視為同意
    base, home, p = case("ac18a")
    tag = "ac18a"; script(tag, [])
    t = PTY([], p, env_of(home, tag))
    t.send(DOWN + ENTER)
    seen = t.wait(DLG, 20)
    sleep(3)
    still = t.alive()
    trust_untouched = trust_text(home) == ""
    t.send(ESC)
    t.kill()
    a = seen and still and trust_untouched
    # 在 No 按 ↑ 再按 Enter → No
    base2, home2, p2 = case("ac18b")
    tag2 = "ac18b"; script(tag2, [])
    t2 = PTY([], p2, env_of(home2, tag2))
    seen2 = t2.wait(DLG, 20)
    sleep(1)
    t2.send(UP); sleep(0.5); t2.send(ENTER)
    rc = t2.exit_code(15)
    if rc is None:
        t2.kill()
    t2.kill()
    b = seen2 and rc == 1 and trust_text(home2) == ""
    check("AC-293-18", a and b,
          "對話框前送 ↓⏎：對話框=%s、未同意（仍停留）=%s、清單未變=%s；No 按 ↑⏎：結束碼 %s、未記錄=%s" % (seen, still, trust_untouched, rc, trust_text(home2) == ""))

def ac19():
    base, home, p = case("ac19")
    name = "qa19\x1b[31mred"
    d = os.path.join(p, name)
    os.makedirs(d)
    tag = "ac19"; script(tag, [])
    t = PTY([], d, env_of(home, tag))
    seen = t.wait(DLG, 20)
    raw = bytes(t.raw)
    t.send(ESC); t.kill()
    raw_unescaped = (b"qa19\x1b[31m") in raw
    escaped = re.search(r"qa19", t.text()) is not None
    check("AC-293-19", seen and not raw_unescaped and escaped,
          "資料夾名含 ESC 控制序列：對話框=%s、原始 ESC 未原樣輸出=%s、路徑以跳脫後文字顯示=%s" % (seen, not raw_unescaped, escaped))

def ac20():
    base, home, p = case("ac20")
    res = []
    for args in (["--max-turns", "1", "hi"], ["--output-format", "stream-json", "hi"]):
        t = PTY(args, p, env_of(home, "ac20"))
        rc = t.exit_code(20)
        if rc is None:
            t.kill()
        dlg = bool(re.search(DLG, t.text()))
        res.append((" ".join(args[:2]), rc, dlg, one(t.text(), 120)))
    # AC-293-20（2026-12-31 修訂，REQ-031 FR-031-07）：--max-turns 無 -p → 結束碼 2、不出現對話框；
    # 對照：--output-format 在互動模式靜默忽略 → 照常做信任判定、出現對話框。
    ok = res[0][1] == 2 and not res[0][2] and res[1][2] and res[1][1] != 2
    check("AC-293-20", ok,"；".join("%s：結束碼 %s、對話框=%s、訊息「%s」" % r for r in res))

# =====================================================================
# AC-293-21～25 背景工作階段、attach、respawn
# =====================================================================
def bg_start(name, args, tag, hang=0, cmds=(), trust=False):
    base, home, p = case(name)
    script(tag, list(cmds), hang=hang)
    rc, out, err = run(args, p, env_of(home, tag, trust=trust), timeout=90)
    return base, home, p, rc, out, err

def ac21():
    base, home, p = case("ac21")
    script("ac21", [])
    rc, out, err = run(["--trust-workspace", "--background", "hi"], p, env_of(home, "ac21"), timeout=90)
    sid = bg_id(out + err)
    not_in_list = p not in trust_text(home)
    t = PTY(["attach", sid] if sid else ["attach"], p, env_of(home, "ac21"))
    sleep(6)
    asked = bool(re.search(DLG, t.text()))
    alive = t.alive()
    t.kill()
    check("AC-293-21", sid is not None and not_in_list and not asked,
          "--trust-workspace --background：id=%s、清單未含資料夾=%s；attach 詢問=%s、互動畫面（仍存活）=%s（rc=%s）" % (sid, not_in_list, asked, alive, rc))

def ac22():
    # 未信任的背景紀錄：attach 詢問；attach </dev/null 在未信任時結束碼 1。
    # 前置依 AC-293-22 的替代做法（D-118 後 --background 不併 -p、未信任即拒，FR-293-14）：受信任時建立，再移除清單與紀錄的信任欄位。
    base, home, p = case("ac22")
    trust_add(home, p)
    tag = "ac22"; script(tag, [], hang=120)
    t0 = time.time()
    rc0, out0, err0 = run(["--background", "hi"], p, env_of(home, tag), timeout=20)
    el0 = time.time() - t0
    sid = bg_id(out0 + err0)
    rec = bg_records(home).get(sid) if sid else None
    pid = rec.get("pid") if isinstance(rec, dict) else None
    alive_start = bool(pid) and pid_alive(pid)
    wait_reqs(tag, 1)       # 子行程通過信任判定後才移除（避免競態）
    trust_remove(home, p)
    fp22 = os.path.join(home, ".moda", "background-sessions", (bg_full(home, sid) or sid or "x") + ".json")
    if os.path.exists(fp22):
        def strip_trust(o):
            if isinstance(o, dict):
                for k in list(o.keys()):
                    if "trust" in k.lower():
                        del o[k]
                    else:
                        strip_trust(o[k])
            elif isinstance(o, list):
                for x in o:
                    strip_trust(x)
        obj = json.load(open(fp22)); strip_trust(obj); wj(fp22, obj)
    wj(os.path.join(p, ".claude", "settings.json"), {"statusLine": {"type": "command", "command": "touch m22-sl"}})
    full22 = bg_full(home, sid) or (sid or "x")
    recf = os.path.join(home, ".moda", "background-sessions", full22 + ".json")
    rec_before = rd(recf)
    logf = os.path.join(home, ".moda", "background-sessions", full22 + ".log")
    print("RAW 22 --bg stdout=%s stderr=%s rc=%s；log=%s；record_status=%s" % (one(out0, 160), one(err0, 200), rc0, one(rd(logf), 300), (rec or {}).get("status") if isinstance(rec, dict) else None), flush=True)
    # attach </dev/null（尚未同意）：結束碼 1、FR-293-04 文字
    rc_dn, out_dn, err_dn = run(["attach", sid] if sid else ["attach"], p, env_of(home, tag), timeout=15)
    dn_msg = "Error: this folder is not trusted:" in err_dn
    # 選 No
    t = PTY(["attach", sid] if sid else ["attach"], p, env_of(home, tag))
    seen = t.wait(DLG, 20)
    t.send(ENTER)
    rc_no = t.exit_code(15)
    if rc_no is None:
        t.kill()
    alive_no = bool(pid) and pid_alive(pid)
    try:
        _b = json.loads(rec_before or "{}"); _a = json.loads(rd(recf) or "{}")
        _chg = sorted(k for k in set(_b) | set(_a) if _b.get(k) != _a.get(k))
    except Exception:
        _chg = ["解析失敗"]
    # 信任相關欄位（不含背景行程自己寫入的 conversation_id）未變才算「紀錄未變」
    rec_same = not [k for k in _chg if k != "conversation_id"]
    print("RAW 22 No 後紀錄變動欄位=%s；No 後 pty 畫面=%s" % (_chg, one(t.text(), 260)), flush=True)
    sl_absent = not exists(p, "m22-sl")
    # 選 Yes
    t2 = PTY(["attach", sid] if sid else ["attach"], p, env_of(home, tag))
    seen2 = t2.wait(DLG, 20)
    t2.send(DOWN); sleep(0.5); t2.send(ENTER)
    sleep(4)
    t2.kill()
    t3 = PTY(["attach", sid] if sid else ["attach"], p, env_of(home, tag))
    sleep(6)
    again = bool(re.search(DLG, t3.text()))
    t3.kill()
    check("AC-293-22", seen and rc_no == 1 and alive_no and rec_same and sl_absent and seen2 and not again and rc_dn == 1 and dn_msg,
          "attach 詢問=%s；選 No：結束碼 %s、背景行程仍存活=%s、紀錄未變=%s、statusLine 未執行=%s；選 Yes 後詢問=%s、再次 attach 詢問=%s；attach </dev/null：結束碼 %s、FR-293-04 文字=%s（sid=%s、--bg 結束碼 %s 耗時 %.1f 秒、啟動時 pid 存活=%s）" % (
              seen, rc_no, alive_no, rec_same, sl_absent, seen2, again, rc_dn, dn_msg, sid, rc0, el0, alive_start))
    if sid:
        run(["stop", sid], p, env_of(home, tag), timeout=20)

def ac23():
    base, home, a = case("ac23")
    trust_add(home, a)
    script("ac23", [], hang=int(os.environ.get("AC23_HANG", "0")))   # 0＝已結束；>0＝執行中（對照）
    rc, out, err = run(["--background", "hi"], a, env_of(home, "ac23"), timeout=90)
    sid = bg_id(out + err)
    wait_reqs("ac23", 1)   # 子行程通過信任判定後才移除清單項目（避免競態）
    a2 = a + "2"
    trust_remove(home, a)   # 決定只依紀錄（FR-293-16），不依清單中原資料夾的信任
    os.rename(a, a2)
    b = os.path.join(base, "other"); os.makedirs(b)
    t = PTY(["attach", sid] if sid else ["attach"], b, env_of(home, "ac23"))
    seen = t.wait(DLG, 20)
    t.send(DOWN); sleep(0.5); t.send(ENTER)
    sleep(4)
    t.kill()
    rec_text = json.dumps(bg_records(home).get(sid) or {})
    now_b = os.path.realpath(b) in rec_text
    os.rename(a2, a)
    t2 = PTY(["attach", sid] if sid else ["attach"], a, env_of(home, "ac23"))
    asks_a = t2.wait(DLG, 20)
    t2.kill()
    rec_text2 = json.dumps(bg_records(home).get(sid) or {})
    print("RAW 23 改回原名後 attach 畫面=%s；紀錄=%s" % (one(t2.text(), 300), one(rec_text2, 300)), flush=True)
    check("AC-293-23", seen and now_b and asks_a and os.path.realpath(a) not in rec_text2,
          "改名後從他處 attach：對話框=%s；選 Yes 後紀錄指向目前資料夾=%s；改回原名後 attach 詢問=%s、紀錄不再指向原路徑=%s（sid=%s）" % (
              seen, now_b, asks_a, os.path.realpath(a) not in rec_text2, sid))

def ac24():
    # 未信任、無 -p 的背景紀錄：建立時受信任，再移除信任欄位（視為未信任）
    base, home, p = case("ac24")
    trust_add(home, p)
    tag = "ac24"; script(tag, [], hang=60)
    rc, out, err = run(["--background", "hi"], p, env_of(home, tag), timeout=90)
    sid = bg_id(out + err)
    rec = bg_records(home).get(sid) if sid else None
    pid = rec.get("pid") if isinstance(rec, dict) else None
    wait_reqs(tag, 1)       # 子行程通過信任判定後才移除（避免競態）
    trust_remove(home, p)   # 清單中移除：資料夾須實際未信任（紀錄與清單皆不信任）
    fp = os.path.join(home, ".moda", "background-sessions", (bg_full(home, sid) or sid) + ".json") if sid else ""
    if fp and os.path.exists(fp):
        obj = json.load(open(fp))
        def strip_trust(o):
            if isinstance(o, dict):
                for k in list(o.keys()):
                    if "trust" in k.lower():
                        del o[k]
                    else:
                        strip_trust(o[k])
            elif isinstance(o, list):
                for x in o:
                    strip_trust(x)
        strip_trust(obj)
        json.dump(obj, open(fp, "w"))
    rc_r, out_r, err_r = run(["respawn", sid] if sid else ["respawn"], p, env_of(home, tag), timeout=30)
    alive = bool(pid) and pid_alive(pid)
    print("RAW 24 start後 pid=%s alive=%s；respawn 後 alive=%s；records=%s" % (pid, pid_alive(pid) if pid else None, alive, one(json.dumps({k: (v or {}).get("status") for k, v in bg_records(home).items() if len(k) > 8}), 200)), flush=True)
    print("RAW 24 未信任紀錄 record=%s；respawn rc=%s stdout=%s stderr=%s" % (one(json.dumps(obj if fp and os.path.exists(fp) else {}), 300), rc_r, one(out_r, 200), one(err_r, 300)), flush=True)
    # 紀錄為受信任 → 重啟成功，不詢問
    base2, home2, p2 = case("ac24t")
    trust_add(home2, p2)
    tag2 = "ac24t"; script(tag2, [], hang=60)
    rc2, out2, err2 = run(["--trust-workspace", "--background", "hi"], p2, env_of(home2, tag2), timeout=90)
    sid2 = bg_id(out2 + err2)
    rc_t, out_t, err_t = run(["respawn", sid2] if sid2 else ["respawn"], p2, env_of(home2, tag2), timeout=40)
    asked_t = "Trust this folder" in (out_t + err_t)
    check("AC-293-24", sid is not None and rc_r == 1 and alive and rc_t == 0 and not asked_t,
          "未信任紀錄 respawn：結束碼 %s、舊行程 pid 存在=%s、stderr=%s；受信任紀錄 respawn：結束碼 %s、不詢問=%s（sid=%s）" % (
              rc_r, alive, one(err_r, 120), rc_t, not asked_t, sid))
    for s, h, pp in ((sid, home, p), (sid2, home2, p2)):
        if s:
            run(["stop", s], pp, env_of(h, "x"), timeout=20)

def ac25():
    # respawn --all：一個受信任、一個未信任（移除欄位）；未信任者略過，結束碼 1
    base, home, p = case("ac25")
    trust_add(home, p)
    tag = "ac25"; script(tag, [], hang=60)
    rc, out, err = run(["--trust-workspace", "--background", "hi"], p, env_of(home, tag), timeout=90)
    trusted_id = bg_id(out + err)
    q = os.path.join(base, "q"); os.makedirs(q)
    # 未信任者：以受信任狀態啟動「不含 -p」的背景行程（FR-293-17：-p 紀錄不詢問，不能用來測試略過），啟動後移出清單
    trust_add(home, q)
    tag2 = "ac25q"; script(tag2, [], hang=60)
    rc2, out2, err2 = run(["--background", "hi"], q, env_of(home, tag2), timeout=90)
    untrusted_id = bg_id(out2 + err2)
    wait_reqs("ac25q", 1)   # 子行程通過信任判定後才移除（避免競態）
    trust_remove(home, q)
    # 紀錄的信任欄位一併移除（與 AC-293-24 相同），使紀錄為未信任
    _qf = os.path.join(home, ".moda", "background-sessions", (bg_full(home, untrusted_id) or untrusted_id or "x") + ".json")
    if os.path.exists(_qf):
        _o = json.load(open(_qf))
        def _strip(o):
            if isinstance(o, dict):
                for k in list(o.keys()):
                    if "trust" in k.lower():
                        del o[k]
                    else:
                        _strip(o[k])
            elif isinstance(o, list):
                for x in o:
                    _strip(x)
        _strip(_o); json.dump(_o, open(_qf, "w"))
    _pre = {k: ((v or {}).get("status"), (v or {}).get("pid")) for k, v in bg_records(home).items() if len(k) > 8}
    print("RAW 25 respawn 前狀態(status,pid)=%s；q 行程存活=%s" % (_pre, pid_alive((bg_records(home).get(untrusted_id) or {}).get("pid") or 0) if untrusted_id else None), flush=True)
    rc_all, out_all, err_all = run(["respawn", "--all"], p, env_of(home, tag), timeout=60)
    msg = "respawn --all：結束碼 %s；stderr=%s" % (rc_all, one(err_all, 200))
    print("RAW 25 respawn --all rc=%s stdout=%s stderr=%s；records=%s" % (rc_all, one(out_all, 200), one(err_all, 400), one(json.dumps({k: (v or {}).get("status") for k, v in bg_records(home).items() if len(k) > 8}), 300)), flush=True)
    alive_u = False
    rec_u = bg_records(home).get(untrusted_id) if untrusted_id else None
    if isinstance(rec_u, dict) and rec_u.get("pid"):
        alive_u = pid_alive(rec_u["pid"])
    check("AC-293-25", trusted_id is not None and untrusted_id is not None and rc_all == 1 and alive_u,
          "%s；未信任者行程仍存活=%s（信任 %s／未信任 %s）" % (msg, alive_u, trusted_id, untrusted_id))
    for s, pp in ((trusted_id, p), (untrusted_id, q)):
        if s:
            run(["stop", s], pp, env_of(home, tag), timeout=20)

# =====================================================================
# AC-293-26～29
# =====================================================================
def port_listening(port):
    try:
        import socket
        s = socket.create_connection(("127.0.0.1", port), timeout=1)
        s.close()
        return True
    except OSError:
        return False

def listen_set():
    r = subprocess.run(["ss", "-H", "-ltn"], capture_output=True, text=True)
    return set(re.findall(r"LISTEN\s+\d+\s+\d+\s+\S+:(\d+)", r.stdout))

def ac26():
    base, home, p = case("ac26")
    tag = "ac26"; script(tag, [])
    # 固定監聽埠（OMMD_REMOTE_BIND）以免與本機其他行程的監聽埠混淆；只檢查這一個埠
    import socket as _s
    _sk = _s.socket(); _sk.bind(("127.0.0.1", 0)); PORT = _sk.getsockname()[1]; _sk.close()
    env = env_of(home, tag, extra={"OMMD_REMOTE_KEYS": "qa-fake-remote-d114", "OMMD_REMOTE_BIND": "127.0.0.1:%d" % PORT})
    rc, out, err = run(["--remote-control"], p, env, timeout=20)
    no_tty = rc == 1 and "Error: this folder is not trusted:" in err
    listening_no = port_listening(PORT)
    t = PTY(["--remote-control"], p, env)
    seen = t.wait(DLG, 20)
    t.send(DOWN); sleep(0.5); t.send(ENTER)
    sleep(6)
    listening_yes = port_listening(PORT)
    t.kill()
    check("AC-293-26", no_tty and seen and not listening_no and listening_yes,
          "未信任 --remote-control 無終端機：結束碼 %s、FR-293-04 文字=%s、指定埠 %d 監聽=%s（預期否）；pty：對話框=%s、選 Yes 後指定埠監聽=%s" % (
              rc, no_tty, PORT, listening_no, seen, listening_yes))

def ac27():
    base, home, p = case("ac27")
    wj(os.path.join(p, ".claude", "settings.json"), {"permissions": {"allow": ["Bash(mkdir:*)"]}})
    tag = "ac27"; script(tag, ["mkdir made27"])
    rc, out, err = run(["agent-prompt", "general-purpose", "hi"], p, env_of(home, tag), timeout=60)
    warn = bool(re.search(r"Ignoring 1 permissions\.allow entry from \.claude/settings\.json", err))
    not_ran = not exists(p, "made27")
    tag2 = "ac27t"; script(tag2, ["mkdir made27"])
    rc2, out2, err2 = run(["agent-prompt", "--trust-workspace", "general-purpose", "hi"], p, env_of(home, tag2), timeout=60)
    ran = exists(p, "made27")
    check("AC-293-27", warn and not_ran and ran,
          "agent-prompt 未信任：FR-293-10 警告=%s、mkdir 未執行=%s（rc=%s，stderr：%s）；加 --trust-workspace：mkdir 執行=%s（rc=%s，stdout：%s，stderr：%s）" % (warn, not_ran, rc, one(err, 160), ran, rc2, one(out2, 160), one(err2, 200)))

def ac28():
    base, home, p = case("ac28")
    tag = "ac28"; script(tag, [])
    res = []
    for args in (["import", "--dry-run"], ["setup-token"], ["doctor"], ["--list-models"]):
        t = PTY(args, p, env_of(home, tag))
        seen = t.wait(DLG, 10)
        t.kill()
        res.append((" ".join(args), not seen))
    check("AC-293-28", all(x[1] for x in res), "pty 內子命令出現對話框：" + "；".join("%s=%s" % (a, not ok) for a, ok in res))

def ac29():
    base, home, p = case("ac29")
    cs = os.path.join(p, "custom.json")
    wj(cs, {"permissions": {"defaultMode": "acceptEdits", "allow": ["Bash(mkdir:*)"]}})
    tag = "ac29a"; script(tag, ["mkdir made29a"])
    rc, out, err = run(["--settings", cs, "-p", "hi"], p, env_of(home, tag))
    a_ok = exists(p, "made29a") and "Ignoring" not in err
    tag2 = "ac29b"; script(tag2, ["mkdir made29b"])
    rc2, out2, err2 = run(["-p", "hi"], p, env_of(home, tag2, extra={"OMMD_SETTINGS_FILE": cs}))
    b_ok = exists(p, "made29b") and "Ignoring" not in err2
    bp = os.path.join(p, "bypass.json")
    wj(bp, {"permissions": {"defaultMode": "bypassPermissions"}})
    tag3 = "ac29c"; script(tag3, ["touch bp29"])
    run(["--settings", bp, "-p", "hi"], p, env_of(home, tag3))
    c_ok = exists(p, "bp29")
    check("AC-293-29", a_ok and b_ok and c_ok,
          "--settings：allow 生效且無警告=%s；OMMD_SETTINGS_FILE：生效且無警告=%s；bypassPermissions 同檔生效=%s" % (a_ok, b_ok, c_ok))

# =====================================================================
# AC-051-05 safe mode（REQ-051 FR-051-04）
# =====================================================================
def ac051_05():
    results = {}
    for trusted in (True, False):
        for safe in (False, True):
            base, home, p = case("ac051-%s-%s" % ("t" if trusted else "u", "s" if safe else "n"))
            wj(os.path.join(home, ".ommd", "settings.json"), {"permissions": {"allow": ["Bash(touch u051)"]}})
            wj(os.path.join(p, ".claude", "settings.json"), {"permissions": {"allow": ["Bash(touch pj051)"]}})
            wj(os.path.join(p, ".claude", "settings.local.json"), {"permissions": {"allow": ["Bash(touch lc051)"]}})
            if trusted:
                trust_add(home, p)
            tag = "ac051-%s-%s" % ("t" if trusted else "u", "s" if safe else "n")
            script(tag, ["touch u051", "touch pj051", "touch lc051"])
            args = (["--safe-mode"] if safe else []) + ["-p", "hi"]
            rc, out, err = run(args, p, env_of(home, tag))
            ran = sorted(x for x in ("u051", "pj051", "lc051") if exists(p, x))
            results[(trusted, safe)] = (ran, "Ignoring" in err)
    exp_t = ["lc051", "pj051", "u051"]
    ok_trust = results[(True, False)][0] == exp_t and results[(True, True)][0] == exp_t
    ok_untrust = all(results[(False, s)][0] == ["u051"] and results[(False, s)][1] for s in (False, True))
    check("AC-051-05", ok_trust and ok_untrust,
          "已信任：一般模式放行 %s、safe mode 放行 %s；未信任：一般模式放行 %s（印 Ignoring=%s）、safe mode 放行 %s（印 Ignoring=%s）" % (
              results[(True, False)][0], results[(True, True)][0], results[(False, False)][0], results[(False, False)][1],
              results[(False, True)][0], results[(False, True)][1]))

# ---------- 執行 ----------
ALL = [ac01, ac02, ac03, ac04, ac05, ac06, ac07, ac08, ac09, ac10, ac11, ac13, ac14, ac15, ac16, ac17, ac18, ac19, ac20,
       ac21, ac22, ac23, ac24, ac25, ac26, ac27, ac28, ac29, ac051_05]
only = os.environ.get("ONLY")
for fn in ALL:
    if only and only not in fn.__name__:
        continue
    try:
        fn()
    except Exception as e:
        rec("FAIL", fn.__name__, "例外：%s: %s" % (type(e).__name__, one(str(e), 200)))
print("SUMMARY FAIL=%d" % len(FAILS), flush=True)
sys.exit(1 if FAILS else 0)
PY
rc=$?
exit $rc
