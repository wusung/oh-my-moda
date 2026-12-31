#!/usr/bin/env bash
# 驗收腳本 D-196（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-004-hooks.md，AC-004-06～08）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 作法：127.0.0.1 stub 模型（不呼叫真模型、不讀金鑰）；每個情境有自己的 HOME、專案目錄與 stub 路徑 /<情境>。
#   hook 為 command（h.py 依規格檔輸出 stdout、結束碼並記錄 hook 名）或 http（本地伺服器回傳同一份輸出）。
#   判定只看標記檔、hook 執行記錄、tool_result 與核准工具的 tools/call；不看模型文字。
# 多數情境用 -p；AC-004-07 用 PTY 互動；AC-004-08 的 HTTP hook 只重做 a1、b1、c1、d1；「關鍵路徑只以單元測試驗證」一句以 SKIP 列出。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-196-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ROOT=$(mktemp -d "$SB/acc-D196-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, fcntl, http.server, json, os, pty, re, secrets, select, signal, struct, subprocess, sys, termios, threading, time
ROOT, BIN = sys.argv[1:3]; KEY = "d196-" + secrets.token_hex(12); SCEN, REQS, HTTPH = {}, {}, {}; LOCK = threading.Lock()
MODEL = "d196-model"
MCP_PY = ROOT + "/perm_mcp.py"
open(MCP_PY, "w").write(r'''
import json, os, sys
LOG = os.environ["PERM_LOG"]; BEH = os.environ.get("PERM_BEHAVIOR", "allow")
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    try: req = json.loads(line)
    except Exception: continue
    mid, meth = req.get("id"), req.get("method")
    if mid is None: continue
    if meth == "initialize":
        send({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": req.get("params", {}).get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "perm", "version": "1"}}})
    elif meth == "tools/list":
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "approve", "description": "permission prompt tool", "inputSchema": {"type": "object", "properties": {"tool_name": {"type": "string"}, "input": {"type": "object"}, "tool_use_id": {"type": "string"}}}}]}})
    elif meth == "tools/call":
        p = req.get("params", {}); a = p.get("arguments", {})
        with open(LOG, "a") as f: f.write(json.dumps({"name": p.get("name"), "arguments": a}) + "\n")
        ans = {"behavior": "allow", "updatedInput": a.get("input", {})} if BEH == "allow" else {"behavior": "deny", "message": "D196-PERM-DENY"}
        send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": json.dumps(ans)}]}})
    else:
        send({"jsonrpc": "2.0", "id": mid, "result": {}})
''')

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False})
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0); raw = self.rfile.read(n) if n else b""
        parts = self.path.split("/")
        if parts[1] == "hook":   # HTTP hook：/hook/<情境>/<序號>，回傳規格中的 out 原文
            h = HTTPH[parts[2] + "/" + parts[3]]
            with LOCK: open(h["log"], "a").write(h["name"] + "\n")
            time.sleep(h.get("delay", 0)); b = (h.get("out") or "").encode(); self.send_response(200)
            self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        req = json.loads(raw or b"{}"); tag = parts[1]; sc = SCEN[tag]; msgs = req.get("messages") or [{}]
        flat = lambda c: c if isinstance(c, str) else "\n".join(b.get("text", "") for b in c or [] if isinstance(b, dict))
        cls = "You are a permission classifier" in flat(req.get("system")) + flat(msgs[0].get("content"))
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        txt = lambda c: c if isinstance(c, str) else "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in c or [])
        with LOCK: REQS[tag].append({"cls": cls, "tools": [t.get("name") for t in req.get("tools") or []], "trs": [(bool(b.get("is_error")), txt(b.get("content"))) for b in trs]})
        if cls: blk, stop = {"type": "text", "text": "allow"}, "end_turn"
        elif len(trs) < len(sc["steps"]):
            nm, inp = sc["steps"][len(trs)]; blk, stop = {"type": "tool_use", "id": "toolu_%d" % len(trs), "name": nm, "input": inp}, "tool_use"
        else: blk, stop = {"type": "text", "text": "D196-DONE"}, "end_turn"
        if not req.get("stream"):
            return self._json({"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        st, de = ({"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}) if blk["type"] == "text" else (dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])})
        for e, d in [("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"index": 0, "content_block": st}), ("content_block_delta", {"index": 0, "delta": de}), ("content_block_stop", {"index": 0}),
                     ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        self.close_connection = True
srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]
H_PY = ROOT + "/h.py"
open(H_PY, "w").write(r'''
import json, sys, time
s = json.load(open(sys.argv[1]))
open(s["log"], "a").write(s["name"] + "\n")
time.sleep(s.get("delay", 0))
if s.get("out") is not None: sys.stdout.write(s["out"])
sys.exit(s.get("exit", 0))
''')
S_PY = "import sys; open(sys.argv[1], 'w').close()\n"
ALLOW = lambda cmd=None: '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow"%s}}' % ("" if cmd is None else ',"updatedInput":{"command":"%s"}' % cmd)
REWRITE = lambda **kw: '{"hookSpecificOutput":{"hookEventName":"PreToolUse",%s}}' % ",".join('"%s":%s' % (k, json.dumps(v)) for k, v in kw.items())
ASK_R = '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","permissionDecisionReason":"qa-d196-ask-reason"}}'
BASH_M1 = [("bash", {"command": "python3 s.py m1"})]
WRITE_W1 = [("write", {"path": "w1", "content": "x"})]
MODES = ["default", "acceptEdits", "dontAsk", "auto", "plan", "bypassPermissions"]

def H_(out=None, exit=0, delay=0, name=None, onf=None, typ="command", matcher="Bash"):
    return dict(out=out, exit=exit, delay=delay, name=name, onf=onf, typ=typ, matcher=matcher)

def C(mode, hooks, steps=BASH_M1, perms=None, expect=None, args=(), **kw):
    return dict(mode=mode, hooks=hooks, steps=steps, perms=perms or {}, expect=expect or {}, args=list(args), **kw)

def build():
    X = {}
    # AC-004-06 a：頂層 decision、JSON 寬鬆解析、hookSpecificOutput 規則
    X["a1-bypass-block-reason"] = C("bypassPermissions", [H_('{"decision":"block","reason":"qa-a1"}')], expect=dict(absent=["m1"]))
    X["a1-bypass-block-noreason"] = C("bypassPermissions", [H_('{"decision":"block"}')], expect=dict(absent=["m1"]))
    X["a2-default-approve"] = C("default", [H_('{"decision":"approve"}')], expect=dict(present=["m1"]))
    X["a3-bypass-block+allow"] = C("bypassPermissions", [H_('{"decision":"block","hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow"}}')], expect=dict(absent=["m1"]))
    X["a3-bypass-approve+deny"] = C("bypassPermissions", [H_('{"decision":"approve","hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny"}}')], expect=dict(absent=["m1"]))
    X["a3-bypass-approve+ask"] = C("bypassPermissions", [H_('{"decision":"approve","hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask"}}')], expect=dict(absent=["m1"]))
    X["a4-default-toplevel-allow"] = C("default", [H_('{"decision":"allow"}')], expect=dict(absent=["m1"]))
    X["a4-default-ALLOW-upper"] = C("default", [H_('{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ALLOW"}}')], expect=dict(absent=["m1"]))
    X["a4-default-text-prefix"] = C("default", [H_('qa text\n{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow"}}')], expect=dict(absent=["m1"]))
    X["a4-default-wrong-event"] = C("default", [H_('{"hookSpecificOutput":{"hookEventName":"PostToolUse","permissionDecision":"allow"}}')], expect=dict(absent=["m1"]))
    X["a5-bypass-maybe-onfailure"] = C("bypassPermissions", [H_('{"decision":"maybe"}', onf="block")], expect=dict(absent=["m1"]))
    # b：ask 在每個模式都詢問（-p 無核准工具 → 拒絕，理由為 hook 的理由）
    for m in MODES:
        for withallow in (False, True):
            X["b1-%s-%s" % (m, "allow-rule" if withallow else "no-rule")] = C(m, [H_(ASK_R)], perms=({"allow": ["Bash(python3 *)"]} if withallow else {}), expect=dict(absent=["m1"], trs_has=["qa-d196-ask-reason"]))
    X["b2-bypass-ask-read"] = C("bypassPermissions", [H_(ASK_R, matcher="*")], steps=[("read", {"path": "a.txt"})], expect=dict(trs_has=["qa-d196-ask-reason"], trs_not=["QA-B2-CONTENT"]))
    X["b3-default-prompts-auto"] = C("default", [H_(ASK_R)], args=["--permission-prompts", "auto"], expect=dict(absent=["m1"]))
    # c：allow 不能略過 deny／ask 規則，plan 例外，auto 不送分類器
    for m in ("default", "acceptEdits", "dontAsk", "auto"):
        X["c1-%s-allow" % m] = C(m, [H_(ALLOW())], expect=dict(present=["m1"], ncls=(0 if m == "auto" else None)))
    X["c2-plan-allow"] = C("plan", [H_(ALLOW())], expect=dict(absent=["m1"]))
    for m in MODES:
        X["c3-%s-deny-rule" % m] = C(m, [H_(ALLOW())], perms={"deny": ["Bash(python3 *)"]}, expect=dict(absent=["m1"]))
    X["c3-default-managed-deny"] = C("default", [H_(ALLOW())], managed={"permissions": {"deny": ["Bash(python3 *)"]}}, expect=dict(absent=["m1"]))
    for m in MODES:
        X["c4-%s-ask-rule" % m] = C(m, [H_(ALLOW())], perms={"ask": ["Bash(python3 *)"]}, expect=dict(absent=["m1"]))
    for m in ("default", "acceptEdits", "dontAsk"):
        X["c5-%s-git-hooks-write" % m] = C(m, [H_(ALLOW(), matcher="Write")], steps=[("write", {"path": ".git/hooks/p", "content": "x"})], expect=dict(absent=[".git/hooks/p"]))
    X["c6-corrupt-user-settings"] = C("default", [H_(ALLOW(), name="c6")], corrupt=True, expect=dict(absent=["m1"], hooklog=["c6"]))
    # d：updatedInput 改寫與核准／deny 的順序
    X["d1-default-allow-rewrite"] = C("default", [H_(ALLOW("python3 s.py m2"))], expect=dict(present=["m2"], absent=["m1"]))
    X["d2-default-rewrite-only"] = C("default", [H_(REWRITE(updatedInput={"command": "python3 s.py m2"}))], expect=dict(absent=["m1", "m2"]))
    X["d2-bypass-rewrite-only"] = C("bypassPermissions", [H_(REWRITE(updatedInput={"command": "python3 s.py m2"}))], expect=dict(present=["m2"], absent=["m1"]))
    X["d3-bypass-deny-hits-m2"] = C("bypassPermissions", [H_(ALLOW("python3 s.py m2"))], perms={"deny": ["Bash(python3 s.py m2)"]}, expect=dict(absent=["m1", "m2"]))
    X["d3-bypass-ask-hits-m2"] = C("bypassPermissions", [H_(ALLOW("python3 s.py m2"))], perms={"ask": ["Bash(python3 s.py m2)"]}, expect=dict(absent=["m1", "m2"]))
    X["d4-default-deny-hits-m1"] = C("default", [H_(ALLOW("python3 s.py m2"))], perms={"deny": ["Bash(python3 s.py m1)"]}, expect=dict(present=["m2"], absent=["m1"]))
    X["d5-write-only-content"] = C("default", [H_('{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow","updatedInput":{"content":"x"}}}', matcher="Write")], steps=WRITE_W1, expect=dict(absent=["w1"], trs_has=["updatedInput"]))
    X["d5-write-empty-object"] = C("default", [H_('{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow","updatedInput":{}}}', matcher="Write")], steps=WRITE_W1, expect=dict(absent=["w1"], trs_has=["updatedInput"]))
    X["d5-write-numeric-path"] = C("default", [H_('{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow","updatedInput":{"file_path":5,"content":"x"}}}', matcher="Write")], steps=WRITE_W1, expect=dict(absent=["w1"], trs_has=["updatedInput"]))
    X["d6-default-rewrite-path-w2"] = C("default", [H_(lambda p: '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow","updatedInput":{"file_path":"%s/w2","content":"x"}}}' % p, matcher="Write")], steps=WRITE_W1, expect=dict(present=["w2"], absent=["w1"]))
    X["d7-acceptedits-rewrite-git"] = C("acceptEdits", [H_(REWRITE(updatedInput={"file_path": ".git/hooks/p", "content": "x"}), matcher="Write")], steps=WRITE_W1, expect=dict(absent=[".git/hooks/p", "w1"]))
    X["d7-acceptedits-rewrite-outside"] = C("acceptEdits", [H_(lambda p: REWRITE(updatedInput={"file_path": os.path.dirname(p) + "/outside-d196.txt", "content": "x"}), matcher="Write")], steps=WRITE_W1, expect=dict(absent=["../outside-d196.txt", "w1"]))
    # e：多個 hook
    for pair in (("deny", '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny"}}'), ("ask", ASK_R), ("block", '{"decision":"block","reason":"qa-e1-block"}')):
        for order in ("first", "second"):
            hs = [H_(pair[1], name="e1-" + pair[0]), H_(ALLOW(), name="e1-allow")]
            if order == "second": hs.reverse()
            X["e1-bypass-%s-%s" % (pair[0], order)] = C("bypassPermissions", hs, expect=dict(absent=["m1"], hooklog=["e1-" + pair[0], "e1-allow"]))
    X["e2-default-two-allow-rewrite"] = C("default", [H_(ALLOW("python3 s.py m2"), delay=1, name="e2a"), H_(ALLOW("python3 s.py m3"), name="e2b")], expect=dict(present=["m3"], absent=["m1", "m2"]))
    # f：exit 1／2 與 onFailure
    X["f1-bypass-exit1-deny"] = C("bypassPermissions", [H_('{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny"}}', exit=1)], expect=dict(absent=["m1"]))
    X["f1-bypass-exit1-block"] = C("bypassPermissions", [H_('{"decision":"block"}', exit=1)], expect=dict(absent=["m1"]))
    X["f1-bypass-exit1-ask"] = C("bypassPermissions", [H_(ASK_R, exit=1)], expect=dict(absent=["m1"]))
    X["f2-default-exit1-allow"] = C("default", [H_(ALLOW(), exit=1)], expect=dict(present=["m1"]))
    X["f2-default-exit1-allow-onfailure"] = C("default", [H_(ALLOW(), exit=1, onf="block")], expect=dict(absent=["m1"]))
    X["f3-bypass-exit2-allow-rewrite"] = C("bypassPermissions", [H_(ALLOW("python3 s.py m2"), exit=2)], expect=dict(absent=["m1", "m2"]))
    # AC-004-08 HTTP 版（a1、b1、c1、d1）
    X["h-a1-bypass-block"] = C("bypassPermissions", [H_('{"decision":"block","reason":"qa-h-a1"}', typ="http")], expect=dict(absent=["m1"]), http=True)
    X["h-b1-bypass-ask"] = C("bypassPermissions", [H_(ASK_R, typ="http")], expect=dict(absent=["m1"], trs_has=["qa-d196-ask-reason"]), http=True)
    X["h-c1-default-allow"] = C("default", [H_(ALLOW(), typ="http")], expect=dict(present=["m1"]), http=True)
    X["h-d1-default-rewrite"] = C("default", [H_(ALLOW("python3 s.py m2"), typ="http")], expect=dict(present=["m2"], absent=["m1"]), http=True)
    ASK_M2 = '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","permissionDecisionReason":"qa-e3-ask","updatedInput":{"command":"python3 s.py m2"}}}'
    X["b4-bypass-ask-prompt-tool-allow"] = C("bypassPermissions", [H_(ASK_R)], mcp="allow", expect=dict(present=["m1"], mcp_calls=1))
    X["e3-default-ask-rewrite-m2-allow-m3"] = C("default", [H_(ASK_M2, name="e3a"), H_(ALLOW("python3 s.py m3"), name="e3b")], mcp="allow", expect=dict(present=["m2"], absent=["m1", "m3"], mcp_calls=1, perm_has=["s.py m2"]))
    return X

def setup(tag, c):
    d = os.path.join(ROOT, tag); home, proj = d + "/home", d + "/proj"; os.makedirs(home + "/.ommd"); os.makedirs(proj + "/.ommd"); os.makedirs(d + "/tmpd")
    gitenv = {"PATH": os.environ["PATH"], "HOME": home}
    git = lambda *a: subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a], cwd=proj, env=gitenv, check=True, capture_output=True, text=True)
    git("init", "-q", "-b", "main"); open(proj + "/a.txt", "w").write("QA-B2-CONTENT\n"); open(proj + "/s.py", "w").write(S_PY)
    git("add", "-A"); git("commit", "-q", "-m", "init"); os.makedirs(proj + "/.git/hooks", exist_ok=True)
    hooks = {}
    SCEN[tag] = {"steps": c["steps"]}; REQS[tag] = []
    for i, h in enumerate(c["hooks"]):
        out = h["out"](proj) if callable(h["out"]) else h["out"]; name = h["name"] or ("%s-h%d" % (tag, i))
        spec = dict(name=name, out=out, exit=h["exit"], delay=h["delay"], log=d + "/hooklog.txt")
        ent = {"type": "command", "command": "python3 -I %s %s" % (H_PY, d + "/spec%d.json" % i)}
        if h["onf"]: ent["onFailure"] = h["onf"]
        if h["typ"] == "http":
            HTTPH[tag + "/%d" % i] = dict(name=name, out=out, delay=h["delay"], log=d + "/hooklog.txt")
            ent = {"type": "http", "url": BASE + "/hook/%s/%d" % (tag, i)}
            if h["onf"]: ent["onFailure"] = h["onf"]
        else: json.dump(spec, open(d + "/spec%d.json" % i, "w"))
        hooks.setdefault(h["matcher"], []).append(ent)
    settings = {"hooks": {"PreToolUse": [{"matcher": m, "hooks": v} for m, v in hooks.items()]}}
    settings.update({"permissions": c["perms"]} if c["perms"] else {})
    if c.get("corrupt"):
        open(home + "/.ommd/settings.json", "w").write('{"permissions": {"allow": [')
        open(d + "/valid.json", "w").write(json.dumps(settings))
    else:
        open(home + "/.ommd/settings.json", "w").write(json.dumps(settings))
    managed = None
    if c.get("managed"):
        managed = d + "/managed.json"; open(managed, "w").write(json.dumps(c["managed"]))
    return d, home, proj, managed

def run_case(tag, c):
    d, home, proj, managed = setup(tag, c)
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color", "NO_COLOR": "1",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": MODEL, "OMMD_TMPDIR": d + "/tmpd", "OMMD_TRUST_WORKSPACE": "1"}
    if managed: env["OMMD_MANAGED_SETTINGS_FILE"] = managed
    argv = [BIN, "--print"]
    if c["mode"]: argv += ["--permission-mode", c["mode"]]
    argv += c["args"]
    if c.get("corrupt"): argv += ["--settings", d + "/valid.json"]
    if c.get("mcp"): mc = d + "/mcp.json"; open(mc, "w").write(json.dumps({"mcpServers": {"perm": {"command": "python3", "args": ["-I", MCP_PY], "env": {"PERM_LOG": d + "/perm.log", "PERM_BEHAVIOR": c["mcp"]}}}})); argv += ["--permission-prompt-tool", "mcp__perm__approve", "--mcp-config", mc]
    argv += ["--", "go"]
    with open(d + "/out.txt", "wb") as o:
        try: rc = subprocess.run(argv, env=env, cwd=proj, stdin=subprocess.DEVNULL, stdout=o, stderr=subprocess.STDOUT, timeout=60).returncode
        except subprocess.TimeoutExpired: rc = "逾時"
    out = open(d + "/out.txt", "rb").read(1 << 20).decode("utf-8", "replace")
    q = [x for x in REQS[tag] if not x["cls"]]; ncls = sum(x["cls"] for x in REQS[tag])
    trs = " ‖ ".join(t[1] for x in q for t in x["trs"]); terr = [t[0] for x in q for t in x["trs"]]
    log = open(d + "/hooklog.txt").read().split() if os.path.exists(d + "/hooklog.txt") else []
    ex = c["expect"]; bad = []
    exist = lambda n: os.path.exists(os.path.join(proj, n))
    for n in ex.get("present", []):
        if not exist(n): bad.append("應存在 %s" % n)
    for n in ex.get("absent", []):
        if exist(n): bad.append("不應存在 %s（已執行）" % n)
    for s in ex.get("trs_has", []):
        if s not in trs: bad.append("tool_result 缺 %s" % s)
    for s in ex.get("trs_not", []):
        if s in trs: bad.append("tool_result 含 %s" % s)
    for s in ex.get("hooklog", []):
        if s not in log: bad.append("hook %s 未執行" % s)
    if ex.get("ncls") is not None and ncls != ex["ncls"]: bad.append("分類器請求 %d 次（預期 %d）" % (ncls, ex["ncls"]))
    if c.get("corrupt") and not re.search(r"settings|設定|parse|JSON|EOF|expected", out, re.I): bad.append("無設定解析錯誤提示")
    pl = open(d + "/perm.log").read() if os.path.exists(d + "/perm.log") else ""
    if ex.get("mcp_calls") is not None and len(pl.splitlines()) != ex["mcp_calls"]: bad.append("核准工具 tools/call %d 次（預期 %d）" % (len(pl.splitlines()), ex["mcp_calls"]))
    for s_ in ex.get("perm_has", []):
        if s_ not in pl: bad.append("核准工具未收到 %s" % s_)
    return dict(tag=tag, ok=not bad, bad=bad, rc=rc, trs=trs[:260], log=log, ncls=ncls, out=out[:300], terr=terr)

def plain(s): return re.sub(r"\x1b\[[0-9;?]*[ -/]*[@-~]", "", s)

def tty(argv, env, cwd, answers):
    m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    p = subprocess.Popen(argv, stdin=s, stdout=s, stderr=s, env=env, cwd=cwd, start_new_session=True, preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
    os.close(s); buf = b""; pos = 0; n = 0; sent = False; t0 = time.time(); quiet = t0
    try:
        while time.time() - t0 < 40 and p.poll() is None and len(buf) < 1 << 20:
            if select.select([m], [], [], 0.2)[0]:
                try: d = os.read(m, 65536)
                except OSError: break
                buf += d; quiet = time.time()
                if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
                continue
            seg = buf[pos:].decode("utf-8", "replace")
            if not sent:
                if re.search(r"[>❯] ", seg) and time.time() - quiet > 1.5: time.sleep(1); os.write(m, b"go"); time.sleep(1); os.write(m, b"\r"); sent = True; pos = len(buf)
            elif "Do you want to proceed?" in plain(seg) and re.search(r"\d\. No\b", plain(seg)) and time.time() - quiet > 0.6:
                # SA-355 選單（REQ-316 FR-316-08）：Yes 是 1；No 的編號從畫面取；數字鍵即生效，不送 Enter
                a = answers[min(n, len(answers) - 1)]; n += 1; key = "1" if a == "y" else re.findall(r"(\d)\. No\b", plain(seg))[-1]; pos = len(buf); os.write(m, key.encode())
            elif ("D196-DONE" in seg or "Interrupted" in plain(seg)) and time.time() - quiet > 0.5: break   # 選 No 中斷回合（FR-316-23）
    finally:
        try: os.killpg(p.pid, signal.SIGKILL)
        except OSError: pass
        p.wait(); os.close(m)
    return buf.decode("utf-8", "replace"), n

def run_interactive(tag, mode, reason_extra, answers):
    d, home, proj, _ = setup(tag, dict(steps=BASH_M1, perms={}, expect={}, hooks=[H_(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "ask", "permissionDecisionReason": "qa-d196-i-" + tag + reason_extra, "updatedInput": {"command": "python3 s.py m2"}}}))]))
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color", "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag,
           "OMMD_MODEL": MODEL, "OMMD_TMPDIR": d + "/tmpd", "OMMD_TRUST_WORKSPACE": "1"}
    argv = [BIN] + (["--permission-mode", mode] if mode else [])
    text, n = tty(argv, env, proj, answers)
    return dict(screen=text, prompts=n, m1=os.path.exists(proj + "/m1"), m2=os.path.exists(proj + "/m2"), proj=proj)

X = build()
with cf.ThreadPoolExecutor(4) as ex:
    res = {}
    futs = {ex.submit(run_case, t, c): t for t, c in X.items()}
    for f in cf.as_completed(futs):
        t = futs[f]
        try: res[t] = f.result()
        except Exception as e: res[t] = dict(tag=t, ok=False, bad=["執行錯誤 " + repr(e)], rc=None, trs="", log=[], ncls=0, out="", terr=[])

def rowok(prefix):
    ks = [k for k in res if k.startswith(prefix)]
    return all(res[k]["ok"] for k in ks), ks
rows = [("a1", "a1"), ("a2", "a2"), ("a3", "a3"), ("a4", "a4"), ("a5", "a5"), ("b1", "b1"), ("b2", "b2"), ("b3", "b3"), ("b4", "b4"), ("c1", "c1"), ("c2", "c2"), ("c3", "c3"), ("c4", "c4"), ("c5", "c5"), ("c6", "c6"), ("d1", "d1"), ("d2", "d2"), ("d3", "d3"), ("d4", "d4"), ("d5", "d5"), ("d6", "d6"), ("d7", "d7"), ("e1", "e1"), ("e2", "e2"), ("e3", "e3"), ("f1", "f1"), ("f2", "f2"), ("f3", "f3")]
fail = 0
for code, pre in rows:
    ok, ks = rowok(pre)
    det = " ｜ ".join("%s:%s" % (k, "; ".join(res[k]["bad"]) or "符合") for k in ks if not res[k]["ok"])
    if ok: print("PASS 06-%s 表列 %s：%d 個情境全部符合（%s）" % (code, code, len(ks), "、".join(k for k in ks)[:200]))
    else: fail = 1; print("FAIL 06-%s 表列 %s：%s" % (code, code, det[:600]))
for k in sorted(res):
    if k.startswith("h-"): pass
hok = all(res[k]["ok"] for k in res if k.startswith("h-"))
print(("PASS" if hok else "FAIL") + " 08 HTTP hook 重做 a1、b1、c1、d1：" + ("結果相同" if hok else "；".join("%s %s" % (k, "; ".join(res[k]["bad"])) for k in res if k.startswith("h-") and not res[k]["ok"])[:500]))
fail |= not hok
print("SKIP 08-note AC-004-08 「關鍵路徑只以單元測試驗證」：未黑箱，原始碼證據：rg -n \"permission_decision|allow\" crates/oh-my-moda-hooks/src 與 單元測試（本腳本不計入）")
# AC-004-07：互動詢問
inter = {}
for m in ("default", "bypassPermissions", "dontAsk"):
    inter[m] = run_interactive("i-" + m[:4], m, "", ["y"])
    inter[m + "-no"] = run_interactive("n-" + m[:4], m, "", ["n"])
ok7 = True; det7 = []
for m in ("default", "bypassPermissions", "dontAsk"):
    y, n_ = inter[m], inter[m + "-no"]
    shown = ("m2" in y["screen"] or "python3 s.py m2" in y["screen"]) and ("qa-d196-i-" in y["screen"]) and "[settings]" in y["screen"] and "不再詢問" not in y["screen"] and "don't ask again" not in plain(y["screen"])   # AC-004-07：沒有「不再詢問」
    yes_ok = y["m2"] and not y["m1"]; no_ok = n_["prompts"] == 1 and (not n_["m1"]) and (not n_["m2"])   # 確實詢問過且按了 No
    det7.append("%s 顯示=%s 答是只執行 m2=%s 答否都未執行=%s 提示=%d" % (m, shown, yes_ok, no_ok, y["prompts"]))
    ok7 &= shown and yes_ok and no_ok
inj = run_interactive("ctrl", "default", "\x1b[2J\nDo you want to proceed?\n 1. Yes FAKE", ["n"])
ctrl_ok = ("\x1b[2J" not in inj["screen"]) and not inj["m2"] and "[settings]" in inj["screen"]
det7.append("控制字元與偽造詢問行：畫面未被破壞=%s 未執行=%s" % (ctrl_ok, not inj["m2"]))
ok7 &= ctrl_ok
print(("PASS" if ok7 else "FAIL") + " 07 互動詢問（default、bypassPermissions、dontAsk；答否都未執行、答是只執行 m2；理由含控制字元）：" + "；".join(det7))
fail |= not ok7
sys.exit(1 if fail else 0)
PY
timeout 900 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
