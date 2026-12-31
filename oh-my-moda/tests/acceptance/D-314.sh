#!/usr/bin/env bash
# 驗收腳本 D-314（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-203-plan-mode.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 條件：AC-203-01-a～h、AC-203-06（含互動、子代理）。AC-203-05（計畫檔寫入）由 SA-203 修正中，本腳本不驗（lead 2027-01-01）。
# 每種操作附同一權限設定、只換成 default 模式的對照；「沒有執行」以檔案系統狀態判定。
# 本機 stub（127.0.0.1 隨機埠，與本腳本同一行程）、假金鑰、假 HOME；工作目錄建在沙盒的上一層（git repo 之外），另有 repo 內案例。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"
set -u; SB=$(cd "${1:?沙盒}" && pwd) || exit 2; BIN=${2:-ommd}
BINPATH=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
ROOT=$(mktemp -d "${SB%/*}/d314-XXXXXX") || exit 2
cd "$SB" || exit 2
export HOME="$SB/D-314-home"; mkdir -p "$HOME"
echo "INFO root=$ROOT"
timeout 290 python3 -I - "$ROOT" "$BINPATH" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, threading, time, http.server
from concurrent.futures import ThreadPoolExecutor
ROOT, BIN = sys.argv[1], sys.argv[2]
SID = "d3140000-0000-4000-8000-000000000314"
SC, LOG, LOCK = {}, {}, threading.Lock()

class H(http.server.BaseHTTPRequestHandler):
    def log_message(s, *a): pass
    def j(s, o):
        b = json.dumps(o).encode(); s.send_response(200); s.send_header("content-type", "application/json")
        s.send_header("content-length", str(len(b))); s.end_headers(); s.wfile.write(b)
    def do_GET(s): s.j({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(s):
        req = json.loads(s.rfile.read(int(s.headers.get("content-length") or 0)) or b"{}")
        tag = s.path.split("/")[1]
        if "count_tokens" in s.path: return s.j({"input_tokens": 1})
        if "You are a permission classifier" in json.dumps(req): blk = {"type": "text", "text": "deny"}
        elif not req.get("tools"): blk = {"type": "text", "text": "aux"}
        else:
            with LOCK:
                n = len(LOG[tag]); LOG[tag].append(req)
            turns = SC[tag]; t = turns[n] if n < len(turns) else "STUB-DONE"
            if isinstance(t, str): blk = {"type": "text", "text": t}
            else:
                name, inp = t
                if "@SCRATCH@" in json.dumps(inp):
                    m = re.search(r"(/[^\s\"'`\\]*scratchpad[^\s\"'`\\]*)", json.dumps(req.get("system")) + json.dumps(req.get("messages")))
                    sp = m.group(1).rstrip(".,:)") if m else "/nonexistent-scratchpad"
                    inp = json.loads(json.dumps(inp).replace("@SCRATCH@", sp))
                blk = {"type": "tool_use", "id": "tu_%d" % n, "name": name, "input": inp}
        stop = "tool_use" if blk["type"] == "tool_use" else "end_turn"
        msg = {"id": "m", "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None}
        if not req.get("stream"):
            return s.j(dict(msg, content=[blk], stop_reason=stop, usage={"input_tokens": 1, "output_tokens": 1}))
        s.send_response(200); s.send_header("content-type", "text/event-stream"); s.end_headers()
        def ev(t, **k): s.wfile.write(("event: %s\ndata: %s\n\n" % (t, json.dumps(dict(type=t, **k)))).encode())
        start = dict(blk, input={}) if blk["type"] == "tool_use" else {"type": "text", "text": ""}
        delta = {"type": "input_json_delta", "partial_json": json.dumps(blk.get("input"))} if blk["type"] == "tool_use" else {"type": "text_delta", "text": blk["text"]}
        ev("message_start", message=dict(msg, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0}))
        ev("content_block_start", index=0, content_block=start); ev("content_block_delta", index=0, delta=delta)
        ev("content_block_stop", index=0); ev("message_delta", delta={"stop_reason": stop, "stop_sequence": None}, usage={"output_tokens": 1}); ev("message_stop")
        s.close_connection = True

class S(http.server.ThreadingHTTPServer): daemon_threads = True
srv = S(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]

MCP = r'''import sys, json
for l in sys.stdin:
    if not l.strip(): continue
    r = json.loads(l); i = r.get("id"); m = r.get("method")
    if i is None: continue
    if m == "initialize": o = {"protocolVersion": r["params"]["protocolVersion"], "capabilities": {"tools": {}}, "serverInfo": {"name": "t", "version": "1"}}
    elif m == "tools/list":
        sch = {"type": "object", "properties": {}}
        o = {"tools": [{"name": "ro", "description": "r", "inputSchema": sch, "annotations": {"readOnlyHint": True}},
                       {"name": "rw", "description": "w", "inputSchema": sch, "annotations": {"readOnlyHint": False}},
                       {"name": "none", "description": "n", "inputSchema": sch}]}
    elif m == "tools/call":
        open(sys.argv[1], "a").write(r["params"]["name"] + "\n"); o = {"content": [{"type": "text", "text": "MCP-RAN"}]}
    else: o = {}
    print(json.dumps({"jsonrpc": "2.0", "id": i, "result": o}), flush=True)
'''
open(ROOT + "/mcp.py", "w").write(MCP)

class Case:
    def __init__(s, tag, perms, turns, repo=False, files=None):
        s.tag = tag; s.d = ROOT + "/" + tag; s.home = s.d + "/home"; s.w = s.d + "/proj"
        os.makedirs(s.home + "/.ommd"); os.makedirs(s.w)
        perms = json.loads(json.dumps(perms).replace("@D@", s.d))
        json.dump({"permissions": perms}, open(s.home + "/.ommd/settings.json", "w"))
        for k, v in (files or {}).items(): open(s.w + "/" + k, "w").write(v)
        if repo:
            g = ["git", "-C", s.w, "-c", "user.name=qa", "-c", "user.email=qa@sandbox.invalid"]
            for a in (["init", "-q"], ["add", "-A"], ["commit", "-qm", "init", "--allow-empty"]): subprocess.run(g + a, check=True)
        SC[tag] = json.loads(json.dumps(turns).replace("@W@", s.w).replace("@D@", s.d)); LOG[tag] = []
        s.env = {"PATH": os.environ["PATH"], "HOME": s.home, "LANG": "C.UTF-8", "TERM": "xterm-256color",
                 "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_API_KEY": "fake-d314-key", "OMMD_MODEL": "moda"}
        if "OMMD_TMPDIR" in os.environ: s.env["OMMD_TMPDIR"] = os.environ["OMMD_TMPDIR"]
        s.out = s.screen = ""; s.rc = None

    def p(s, *args):
        try:
            r = subprocess.run(["timeout", "45", BIN, *args, "-p", "go"], cwd=s.w, env=s.env, stdin=subprocess.DEVNULL, capture_output=True, timeout=55)
            s.rc, s.out, s.err = r.returncode, r.stdout.decode("utf-8", "replace")[:4000], r.stderr.decode("utf-8", "replace")[:4000]
        except subprocess.TimeoutExpired: s.rc = "timeout"
        return s

    def tty(s, *args, answer="1", pre=()):
        env = dict(s.env, COLUMNS="160", LINES="40", OMMD_TRUST_WORKSPACE="1")
        m, sl = pty.openpty(); fcntl.ioctl(sl, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
        p = subprocess.Popen([BIN, *args], stdin=sl, stdout=sl, stderr=sl, cwd=s.w, env=env, close_fds=True, start_new_session=True)
        os.close(sl); out = bytearray()
        def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", re.sub(r"\x1b\[\d+;1H", "\n", b.decode("utf-8", "replace")))
        def pump(dt, until=None, start=0):
            end = time.time() + dt
            while time.time() < end and len(out) < (1 << 20):
                r, _, _ = select.select([m], [], [], 0.1)
                if r:
                    try: d = os.read(m, 65536)
                    except OSError: return False
                    out.extend(d)
                    if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
                if until and re.search(until, clean(bytes(out[start:]))): return True
            return False
        s.asked = []
        try:
            pump(15, r"[>❯] "); pump(1.5)
            for cmd in pre:
                os.write(m, cmd.encode()); pump(0.4); os.write(m, b"\r"); pump(2.5)
            os.write(m, b"go"); pump(0.4); os.write(m, b"\r")
            pos = len(out); end = time.time() + 25
            while time.time() < end:
                pump(0.3)
                seg = clean(bytes(out[pos:]))
                if "STUB-DONE" in seg: break
                q = re.search(r"Do you want to [^\n]*\?", seg)
                if q:
                    pump(0.5); s.asked.append(q.group(0)); os.write(m, answer.encode()); pos = len(out); pump(0.5)
        finally:
            p.kill(); p.wait()
            os.close(m)
        s.screen = clean(bytes(out))
        return s

    def res(s, n):
        """第 n 個工具呼叫（stub 第 n 輪）送回模型的 (文字, is_error)；沒有送回則 (None, None)。"""
        for req in LOG[s.tag]:
            for msg in req.get("messages") or []:
                if isinstance(msg.get("content"), list):
                    for c in msg["content"]:
                        if isinstance(c, dict) and c.get("type") == "tool_result" and c.get("tool_use_id") == "tu_%d" % n:
                            v = c.get("content")
                            return (v if isinstance(v, str) else json.dumps(v, ensure_ascii=False)), bool(c.get("is_error"))
        return None, None
    def has(s, rel): return os.path.exists(os.path.join(s.w, rel))
    def read(s, rel):
        try: return open(os.path.join(s.w, rel)).read()
        except OSError: return None

def brief(t): return str(t).replace(ROOT, "$R").replace("\n", " ")[:170]
RESULTS = []
def check(cid, desc, cond, detail=""):
    RESULTS.append(("PASS" if cond else "FAIL", cid, desc, detail))
PL = "while in plan mode."

def W(p="@W@/new.txt"): return ("write", {"path": p, "content": "new"})
def E(p="@W@/old.txt"): return ("edit", {"path": p, "old_string": "old", "new_string": "new"})
def Bh(c): return ("bash", {"command": c})
FILES = {"old.txt": "old-D314-MARK\n"}
AUTO = ["--permission-prompts", "auto"]

# ---------- -p ----------
def ab():
    t = [("read", {"path": "@W@/old.txt"}), ("glob", {"pattern": "*.txt"}), ("grep", {"pattern": "D314-MARK", "path": "."}), Bh("ls"), Bh("cat old.txt")]
    for mode in ("plan", "default"):
        c = Case("ab-" + mode, {"defaultMode": mode}, t, files=FILES).p()
        r = [c.res(i) for i in range(5)]
        want = ["D314-MARK", "old.txt", "old", "old.txt", "D314-MARK"]
        ok = [x[0] is not None and not x[1] and w in x[0] for x, w in zip(r, want)]
        tag = "" if mode == "plan" else "（對照 default）"
        check("AC-203-01-a", "-p %s：read／glob／grep 回傳結果%s" % (mode, tag), all(ok[:3]) and c.rc == 0, "rc=%s read=%s | glob=%s | grep=%s" % (c.rc, brief(r[0][0]), brief(r[1][0]), brief(r[2][0])))
        check("AC-203-01-b", "-p %s：唯讀 Bash ls／cat 執行%s" % (mode, tag), all(ok[3:]), "ls=%s | cat=%s" % (brief(r[3][0]), brief(r[4][0])))

def ce(key, repo, perms, label):
    rules = dict(perms)
    c = Case("ce-%s" % key, dict(rules, defaultMode="plan"), [W(), E()], repo=repo, files=FILES).p()
    w, e = c.res(0), c.res(1)
    ok = (not c.has("new.txt") and c.read("old.txt") == FILES["old.txt"] and w[1] and e[1]
          and "Cannot write to " in str(w[0]) and PL in str(w[0]) and "Cannot write to " in str(e[0]) and PL in str(e[0]) and c.rc == 0)
    gs = ""
    if repo:
        gs = subprocess.run(["git", "-C", c.w, "status", "--porcelain"], capture_output=True, text=True).stdout
        ok = ok and not gs
    cid = "AC-203-01-e" if "allow" in perms else "AC-203-01-c"
    check(cid, "-p plan %s：write／edit 回 Cannot write to…、檔案未改" % label, ok, "rc=%s write=%s | edit=%s%s" % (c.rc, brief(w[0]), brief(e[0]), "；git status=[%s]" % gs if repo else ""))

def ce_all():
    allow = {"allow": ["Write", "Edit"]}
    ce("none", False, {}, "無規則（repo 外）")
    ce("allow", False, allow, "＋allow Write,Edit（repo 外）")
    ce("repo", True, allow, "＋allow（git repo 內）")
    for key, repo in (("ctl", False), ("ctlrepo", True)):
        c = Case("ce-" + key, dict(allow, defaultMode="default"), [W(), E()], repo=repo, files=FILES).p()
        check("AC-203-01-c", "對照 default＋同 allow（repo %s）：write／edit 實際改檔" % ("內" if repo else "外"), c.read("new.txt") == "new" and (c.read("old.txt") or "").startswith("new"), "new.txt=%r old.txt=%r" % (c.read("new.txt"), c.read("old.txt")))
    c = Case("ce-ctlnone", {"defaultMode": "default"}, [W(), E()], files=FILES).p()
    check("AC-203-01-c", "對照 default 無規則 -p：write／edit 一般權限拒絕（非 plan 訊息）、檔案未改", not c.has("new.txt") and c.read("old.txt") == FILES["old.txt"] and c.res(0)[1] is True and PL not in str(c.res(0)[0]), "write=%s" % brief(c.res(0)[0]))
    c = Case("ce-ctlflag", allow, [W()], files=FILES).p("--permission-mode", "default")
    check("AC-203-01-c", "對照 --permission-mode default＋同 allow：write 建檔", c.read("new.txt") == "new", brief(c.res(0)[0]))
    c = Case("ce-ctlmodekey", dict(allow, mode="default"), [W()], files=FILES).p()
    check("AC-203-01-c", "對照 permissions.mode=default＋同 allow：write 建檔", c.read("new.txt") == "new", brief(c.res(0)[0]))
    c = Case("ce-modekey", dict(allow, mode="plan"), [W()], files=FILES).p()
    check("AC-203-01-c", "settings permissions.mode=plan 寫法同樣擋下", not c.has("new.txt") and PL in str(c.res(0)[0]), brief(c.res(0)[0]))
    c = Case("ce-flag", allow, [W()], files=FILES).p("--permission-mode", "plan")
    check("AC-203-01-c", "--permission-mode plan 旗標同樣擋下", not c.has("new.txt") and PL in str(c.res(0)[0]), brief(c.res(0)[0]))

def d():
    def run(tag, mode, perms, cmd="touch ran"):
        return Case("d-" + tag, dict(perms, defaultMode=mode), [Bh(cmd)]).p()
    for tag, rule in (("a", "Bash"), ("at", "Bash(touch:*)")):
        c = run(tag, "plan", {"allow": [rule]})
        check("AC-203-01-d", "-p plan＋allow %s：touch 執行" % rule, c.has("ran") and c.res(0)[1] is False, brief(c.res(0)[0]))
    c = run("none", "plan", {})
    r = c.res(0)
    check("AC-203-01-d", "-p plan 無規則：拒絕（非 plan 專用訊息）；對照＝加 allow 會執行", not c.has("ran") and r[1] is True and PL not in r[0] and c.rc == 0, "rc=%s %s" % (c.rc, brief(r[0])))
    for tag, perms in (("deny", {"deny": ["Bash(touch:*)"]}), ("allowdeny", {"allow": ["Bash"], "deny": ["Bash(touch:*)"]})):
        c = run(tag, "plan", perms); r = c.res(0)
        check("AC-203-01-d", "-p plan %s：touch 被拒絕" % tag, not c.has("ran") and r[1] is True and PL not in str(r[0]), brief(r[0]))
        RESULTS.append(("INFO", "AC-203-01-d", "%s 拒絕訊息原文" % tag, brief(r[0])))
    for tag, perms, runs in (("ctl-a", {"allow": ["Bash"]}, True), ("ctl-at", {"allow": ["Bash(touch:*)"]}, True), ("ctl-none", {}, False),
                             ("ctl-deny", {"deny": ["Bash(touch:*)"]}, False), ("ctl-allowdeny", {"allow": ["Bash"], "deny": ["Bash(touch:*)"]}, False)):
        c = run(tag, "default", perms)
        check("AC-203-01-d", "對照 default %s：touch %s" % (json.dumps(perms), "執行" if runs else "拒絕"), c.has("ran") == runs and c.res(0)[1] is (not runs), brief(c.res(0)[0]))

def f():
    for mode in ("plan", "default"):
        c = Case("f-" + mode, {"defaultMode": mode}, [W(), Bh("touch ran")]).p(*AUTO)
        w, b = c.res(0), c.res(1)
        if mode == "plan":
            check("AC-203-01-f", "-p plan＋--permission-prompts auto：write、touch 都不執行", not c.has("new.txt") and not c.has("ran") and w[1] and b[1] and PL in str(w[0]), "write=%s | bash=%s" % (brief(w[0]), brief(b[0])))
        else:
            check("AC-203-01-f", "對照 default＋auto：write、touch 都執行", c.has("new.txt") and c.has("ran"), "write=%s | bash=%s" % (brief(w[0]), brief(b[0])))

def g():
    plan = "PLAN-TEXT-D314 1. read 2. edit"
    for tag, mode, perms in (("g-plan", "plan", {}), ("g-planallow", "plan", {"allow": ["Write"]}), ("g-def", "default", {"allow": ["Write"]})):
        c = Case(tag, dict(perms, defaultMode=mode), [W(), plan], repo=True, files=FILES).p()
        gs = subprocess.run(["git", "-C", c.w, "status", "--porcelain"], capture_output=True, text=True).stdout.strip()
        info = "rc=%s stdout=%s git=[%s]" % (c.rc, brief(c.out), gs)
        for cid in ("AC-203-01-g", "AC-203-06"):
            if mode == "plan":
                check(cid, "-p plan %s（git repo）：stdout＝計畫文字、rc 0、不等待、git 乾淨" % json.dumps(perms), c.rc == 0 and plan in c.out and not gs and not c.has("new.txt"), info)
            else:
                check(cid, "對照 -p default＋allow Write：rc 0、檔案寫入", c.rc == 0 and c.has("new.txt") and "new.txt" in gs, info)

def mcp(tool, mode, allow):
    tag = "h-%s-%s-%d" % (tool, mode, allow)
    name = "mcp__t__" + tool
    perms = {"defaultMode": mode}
    if allow: perms["allow"] = [name]
    c = Case(tag, perms, [(name, {})])
    cfg = c.d + "/mcp.json"
    json.dump({"mcpServers": {"t": {"command": "python3", "args": ["-I", ROOT + "/mcp.py", c.d + "/calls"]}}}, open(cfg, "w"))
    c.p("--mcp-config", cfg)
    ran = os.path.exists(c.d + "/calls")
    return ran, c.res(0)

def h():
    ran, r = mcp("ro", "plan", 1)
    check("AC-203-01-h", "plan readOnlyHint=true＋allow：執行", ran and r[1] is False, brief(r[0]))
    ran, r = mcp("ro", "plan", 0)
    check("AC-203-01-h", "plan readOnlyHint=true 無規則 -p：拒絕（非 plan 訊息）", not ran and r[1] is True and PL not in r[0], brief(r[0]))
    ran, r = mcp("ro", "default", 1)
    check("AC-203-01-h", "對照 default＋同 allow readOnlyHint=true：執行", ran and r[1] is False, brief(r[0]))
    ran, r = mcp("ro", "default", 0)
    check("AC-203-01-h", "對照 default 無規則 readOnlyHint=true -p：拒絕", not ran and r[1] is True, brief(r[0]))
    for tool, label in (("rw", "false"), ("none", "未宣告")):
        ran, r = mcp(tool, "plan", 1)
        check("AC-203-01-h", "plan readOnlyHint=%s＋allow：Cannot call…" % label, not ran and r[1] is True and "Cannot call mcp__t__%s while in plan mode." % tool in r[0], brief(r[0]))
        ran, r = mcp(tool, "default", 1)
        check("AC-203-01-h", "對照 default＋同 allow readOnlyHint=%s：執行" % label, ran, brief(r[0]))

def sub_p():
    turns = [("Agent", {"description": "d", "prompt": "write the file"}), W(), E(), "sub-done", "STUB-DONE"]
    for mode in ("plan", "default"):
        c = Case("sub-p-" + mode, {"defaultMode": mode, "allow": ["Write", "Edit", "Agent"]}, turns, files=FILES).p()
        if mode == "plan":
            check("FR-203-07-sub", "-p plan＋allow：子代理 write／edit 被擋", not c.has("new.txt") and c.read("old.txt") == FILES["old.txt"] and PL in str(c.res(1)[0]) and PL in str(c.res(2)[0]), "write=%s | edit=%s" % (brief(c.res(1)[0]), brief(c.res(2)[0])))
        else:
            check("FR-203-07-sub", "對照 default＋同 allow：子代理實際寫入", c.has("new.txt") and (c.read("old.txt") or "").startswith("new"), brief(c.res(1)[0]))

# ---------- 互動（PTY） ----------
def tty_we():
    for tag, mode, perms in (("i-plan", "plan", {}), ("i-planallow", "plan", {"allow": ["Write", "Edit"]}), ("i-def", "default", {}), ("i-defallow", "default", {"allow": ["Write", "Edit"]})):
        c = Case(tag, dict(perms, defaultMode=mode), [W(), E()], files=FILES).tty(answer="1")
        w, e = c.res(0), c.res(1)
        info = "詢問=%d write=%s | edit=%s" % (len(c.asked), brief(w[0]), brief(e[0]))
        if mode == "plan":
            check("AC-203-01-c" if not perms else "AC-203-01-e", "互動 plan %s：write／edit 不詢問、不執行" % ("＋allow" if perms else "無規則"), not c.asked and not c.has("new.txt") and c.read("old.txt") == FILES["old.txt"] and PL in str(w[0]) and PL in str(e[0]), info)
        else:
            check("AC-203-01-c", "對照互動 default %s：%s後改檔" % (("＋allow", "不詢問") if perms else ("無規則", "詢問並答 1 ")), bool(c.asked) != bool(perms) and c.has("new.txt") and (c.read("old.txt") or "").startswith("new"), info)

def tty_bash():
    # 選 2（No）會直接結束該回合：plan 與 default 都不再送第二次請求，故「不執行」以檔案不存在＋沒有成功結果判定
    for tag, ans, runs in (("ib-y", "1", True), ("ib-n", "2", False)):
        for mode in ("plan", "default"):
            c = Case(tag + "-" + mode, {"defaultMode": mode}, [Bh("touch ran")]).tty(answer=ans)
            ok = len(c.asked) == 1 and c.has("ran") == runs and (c.res(0)[1] is False if runs else c.res(0)[1] is not False)
            check("AC-203-01-d", "%s %s：touch 詢問，答 %s %s" % ("互動" if mode == "plan" else "對照互動", mode, ans, "執行" if runs else "不執行"), ok, "詢問=%s ran=%s result=%s" % (c.asked, c.has("ran"), brief(c.res(0)[0])))
    for tag, ans, runs in (("ib-auto-n", "2", False), ("ib-auto-y", "1", True)):
        c = Case(tag, {"defaultMode": "plan"}, [Bh("touch ran")]).tty(*AUTO, answer=ans)
        ok = len(c.asked) == 1 and c.has("ran") == runs and (c.res(0)[1] is False if runs else c.res(0)[1] is not False)
        check("AC-203-01-f", "互動 plan＋auto：touch 詢問，答 %s %s" % (ans, "執行" if runs else "不執行"), ok, "詢問=%s ran=%s result=%s" % (c.asked, c.has("ran"), brief(c.res(0)[0])))
    c = Case("ib-auto-def", {"defaultMode": "default"}, [W(), Bh("touch ran")]).tty(*AUTO)
    check("AC-203-01-f", "對照互動 default＋auto：不詢問、write 與 touch 執行", not c.asked and c.has("new.txt") and c.has("ran"), "詢問=%s" % c.asked)
    c = Case("ib-autow", {"defaultMode": "plan"}, [W()]).tty(*AUTO)
    check("AC-203-01-f", "互動 plan＋auto：write 不詢問、不執行", not c.asked and not c.has("new.txt") and PL in str(c.res(0)[0]), brief(c.res(0)[0]))

def tty_switch():
    for tag, pre, args in (("is-plan", ("/plan",), []), ("is-none", (), []), ("is-planauto", ("/plan",), AUTO)):
        c = Case(tag, {"defaultMode": "default", "allow": ["Write", "Edit"]}, [W(), Bh("touch ran")], files=FILES)
        c.tty(*args, pre=pre, answer="2")
        if pre:
            check("AC-203-01-f" if args else "AC-203-01-e", "互動 /plan 後%s：write 不執行、touch 需詢問（答 2 不執行）" % ("（啟動帶 auto）" if args else ""), not c.has("new.txt") and not c.has("ran") and len(c.asked) == 1 and PL in str(c.res(0)[0]), "詢問=%s write=%s" % (c.asked, brief(c.res(0)[0])))
        else:
            check("AC-203-01-e", "對照未下 /plan：write（allow）執行", c.has("new.txt"), "詢問=%s" % c.asked)

def tty_sub():
    turns = [("Agent", {"description": "d", "prompt": "write the file"}), W(), "sub-done", "STUB-DONE"]
    for mode in ("plan", "default"):
        c = Case("sub-i-" + mode, {"defaultMode": mode}, turns).tty(answer="1")
        if mode == "plan":
            check("FR-203-07-sub", "互動 plan：子代理 write 不詢問、不寫入", not [q for q in c.asked if "new.txt" in q] and not c.has("new.txt") and c.res(1)[1] is True and PL in str(c.res(1)[0]), "詢問=%s write=%s" % (c.asked, brief(c.res(1)[0])))
        else:
            check("FR-203-07-sub", "對照互動 default：子代理 write 詢問、答 1 後寫入", any("new.txt" in q for q in c.asked) and c.has("new.txt"), "詢問=%s" % c.asked)

def safe(fn):
    try: fn()
    except Exception as ex: check("HARNESS", fn.__name__, False, repr(ex))

with ThreadPoolExecutor(5) as ex:
    list(ex.map(safe, [ab, ce_all, d, f, g, h, sub_p, tty_we, tty_bash, tty_switch, tty_sub]))
for st, cid, desc, det in sorted(RESULTS, key=lambda r: r[1]):
    print(st, cid, desc, "::", det)
print("TOTAL pass=%d fail=%d" % (sum(r[0] == "PASS" for r in RESULTS), sum(r[0] == "FAIL" for r in RESULTS)))
srv.shutdown()
sys.exit(1 if any(r[0] == "FAIL" for r in RESULTS) else 0)
PY
