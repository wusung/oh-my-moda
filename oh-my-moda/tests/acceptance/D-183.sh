#!/usr/bin/env bash
# 驗收腳本 D-183（無 REQ 編號；驗收條件抄自 docs/requirements/backlog.md 的 D-183 列：驗收「各一例」與 2026-12-23 追加驗收）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 全部使用 127.0.0.1 stub（不呼叫真模型）。hook 以 CC 文件寫法的 jq 腳本（.tool_input.file_path）判定；
# 判定依據：檔案是否真的寫入、hook 收到的欄位值、核准工具收到的 input、tool_result。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/D-183-home"; mkdir -p "$HOME"   # 隔離 HOME：不碰真實 ~/.claude*、~/.moda、~/.ommd
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ROOT=$(mktemp -d "$SB/acc-d183-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, http.server, json, os, secrets, subprocess, sys, threading
ROOT, BIN, SB = sys.argv[1:4]; KEY = "d183-" + secrets.token_hex(12); MODEL = "d183-model"
SCEN = {}; REQS = {}; LOCK = threading.Lock(); SCHEMA = {}

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]; steps = SCEN[tag]; msgs = req.get("messages") or [{}]
        txt = lambda c: c if isinstance(c, str) else "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in c or [])
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        with LOCK: REQS[tag].append({"tools": [t.get("name") for t in req.get("tools") or []], "trs": [(bool(b.get("is_error")), txt(b.get("content"))) for b in trs]})
        SCHEMA.update({t.get("name"): sorted((t.get("input_schema") or {}).get("properties") or {}) for t in req.get("tools") or []})
        if "D183-SUBTASK" in txt(msgs[0].get("content")): blk, stop = {"type": "text", "text": "SUB-DONE"}, "end_turn"   # 子代理自己的請求：直接回文字，避免遞迴
        elif len(trs) < len(steps): n, i = steps[len(trs)]; blk, stop = {"type": "tool_use", "id": "toolu_%d" % len(trs), "name": n, "input": i}, "tool_use"
        else: blk, stop = {"type": "text", "text": "D183-DONE"}, "end_turn"
        if not req.get("stream"):
            return self._json({"id": "m", "type": "message", "role": "assistant", "model": MODEL, "content": [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": MODEL, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"index": 0, "content_block": st}), ("content_block_delta", {"index": 0, "delta": de}), ("content_block_stop", {"index": 0}),
                     ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        self.close_connection = True

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]
BYP = ("--permission-mode", "bypassPermissions")

# 核准工具（--permission-prompt-tool）：記錄收到的 input，依 PERM_MODE 回傳 allow 的 updatedInput
PERM_PY = r'''
import json, os, sys
LOG = os.environ["PERM_LOG"]; MODE = os.environ["PERM_MODE"]; R1 = os.environ.get("PERM_R1", ""); R2 = os.environ.get("PERM_R2", "")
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
        a = req.get("params", {}).get("arguments", {}); inp = a.get("input", {})
        with open(LOG, "a") as f: f.write(json.dumps({"tool_name": a.get("tool_name"), "input": inp}, ensure_ascii=False) + "\n")
        upd = dict(inp)
        if MODE == "file": upd["file_path"] = R1
        elif MODE == "path": upd["path"] = R1
        elif MODE == "both": upd["file_path"] = R1; upd["path"] = R2
        send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": json.dumps({"behavior": "allow", "updatedInput": upd})}]}})
    else:
        send({"jsonrpc": "2.0", "id": mid, "result": {}})
'''
os.makedirs(ROOT + "/tools", exist_ok=True); open(ROOT + "/tools/perm.py", "w").write(PERM_PY)

def hook_script(name, body):
    p = "%s/hooks/%s.sh" % (ROOT, name); os.makedirs(os.path.dirname(p), exist_ok=True)
    open(p, "w").write("#!/bin/sh\n" + body + "\n"); return {"type": "command", "command": "sh " + p}

def cc_guard(key, log):
    # CC 文件寫法：jq -r .tool_input.<key>；含 blocked 的路徑以 exit 2 擋下，並記錄收到的值
    return ('IN=$(cat); FP=$(printf \'%%s\' "$IN" | jq -r \'.tool_input.%s // empty\'); printf \'%%s\\n\' "$FP" >> %s\n'
            'case "$FP" in *blocked*) echo blocked-by-hook >&2; exit 2;; esac\nexit 0') % (key, log)

def cc_log(key, log):
    return ('IN=$(cat); FP=$(printf \'%%s\' "$IN" | jq -r \'.tool_input.%s // empty\'); printf \'%%s\\n\' "$FP" >> %s\nexit 0') % (key, log)

def cc_redirect(key, redir):
    # updatedInput 以 CC 欄位名改寫（其餘欄位保留）
    return ('IN=$(cat); UI=$(printf \'%%s\' "$IN" | jq -c --arg p %s \'.tool_input | .%s = $p\')\n'
            'printf \'{"hookSpecificOutput":{"hookEventName":"PreToolUse","updatedInput":%%s}}\\n\' "$UI"\nexit 0') % ("'" + redir + "'", key)

def setup(tag, settings, files=None):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"; os.makedirs(home + "/.ommd"); os.makedirs(proj)
    g = lambda *a: subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a], cwd=proj, env={"PATH": os.environ["PATH"], "HOME": home}, check=True, capture_output=True, text=True)
    g("init", "-q", "-b", "main"); open(proj + "/a.txt", "w").write("base\n")
    for k, v in (files or {}).items(): open(proj + "/" + k, "w").write(v)
    g("add", "-A"); g("commit", "-q", "-m", "init")
    open(home + "/.ommd/settings.json", "w").write(json.dumps(settings))
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color", "NO_COLOR": "1",
           "GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": MODEL, "OMMD_TRUST_WORKSPACE": "1"}
    if os.environ.get("OMMD_TMPDIR"): env["OMMD_TMPDIR"] = os.environ["OMMD_TMPDIR"]
    return {"tag": tag, "home": home, "proj": proj, "env": env, "log": ROOT + "/" + tag + ".log"}

def run(c, steps, args=(), prompt="go", extra_env=None):
    SCEN[c["tag"]] = steps; REQS[c["tag"]] = []
    env = dict(c["env"], **(extra_env or {}))
    try:
        p = subprocess.run([BIN, "--print", *args, "--", prompt], env=env, cwd=c["proj"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60)
        rc, out = p.returncode, p.stdout.decode("utf-8", "replace")
    except subprocess.TimeoutExpired as e:
        rc, out = "逾時", (e.stdout or b"").decode("utf-8", "replace")
    reqs = REQS[c["tag"]]; pj = c["proj"]
    return {"rc": rc, "out": out, "tools": reqs[0]["tools"] if reqs else [], "trs": reqs[-1]["trs"] if reqs else [],
            "done": "D183-DONE" in out, "exists": lambda f: os.path.exists(pj + "/" + f), "read": lambda f: open(pj + "/" + f).read(),
            "log": open(c["log"]).read() if os.path.exists(c["log"]) else ""}

def hooks(event, matcher, script):
    return {"hooks": {event: [{"matcher": matcher, "hooks": [script]}]}}

def ab(c, f): return c["proj"] + "/" + f

def pj(tag): return ROOT + '/' + tag + '/proj'

def scen_write_edit_read():
    res = []
    # 1 Write
    lg = ROOT + "/w1.log"
    settings = hooks("PreToolUse", "Write", hook_script("w1", cc_guard("file_path", lg)))
    c = setup("w1", settings); c["log"] = lg
    r = run(c, [("write", {"path": ab(c, "blocked-w.txt"), "content": "B"}), ("write", {"path": ab(c, "allowed-w.txt"), "content": "A"})], BYP)
    logged = [x for x in r["log"].splitlines() if x.strip()]
    res.append((not r["exists"]("blocked-w.txt") and r["exists"]("allowed-w.txt") and any(x.startswith("/") and x.endswith("blocked-w.txt") for x in logged),
                "1 CC 寫法 jq -r .tool_input.file_path 擋下 Write（blocked-w.txt 未寫入；hook 收到絕對路徑 %s；allowed-w.txt 寫入）" % (logged[:1],), r["out"][-300:]))
    # 2 Edit
    settings = hooks("PreToolUse", "Edit", hook_script("e2", cc_guard("file_path", ROOT + "/e2.log")))
    c = setup("e2", settings, {"blocked-e.txt": "orig\n", "allowed-e.txt": "orig\n"})
    r = run(c, [("edit", {"path": ab(c, "blocked-e.txt"), "old_string": "orig", "new_string": "NEW"}), ("edit", {"path": ab(c, "allowed-e.txt"), "old_string": "orig", "new_string": "NEW"})], BYP)
    res.append((r["read"]("blocked-e.txt") == "orig\n" and "NEW" in r["read"]("allowed-e.txt"), "2 CC 寫法擋下 Edit（blocked-e.txt 未改；allowed-e.txt 改為 NEW）", r["out"][-300:]))
    # 3 Read
    settings = hooks("PreToolUse", "Read", hook_script("r3", cc_guard("file_path", ROOT + "/r3.log")))
    c = setup("r3", settings, {"blocked-r.txt": "SECRET\n"})
    r = run(c, [("read", {"path": ab(c, "blocked-r.txt")}), ("read", {"path": ab(c, "a.txt")})], BYP)
    res.append((len(r["trs"]) == 2 and "SECRET" not in r["trs"][0][1] and r["trs"][0][0] and "base" in r["trs"][1][1],
                "3 CC 寫法擋下 Read（blocked-r.txt 的內容未回給模型；a.txt 仍可讀）", r["out"][-300:]))
    # 4 相容：舊腳本讀 .path 仍看得到原值
    settings = hooks("PreToolUse", "Write", hook_script("p4", cc_guard("path", ROOT + "/p4.log")))
    c = setup("p4", settings)
    r = run(c, [("write", {"path": ab(c, "blocked-p.txt"), "content": "P"}), ("write", {"path": ab(c, "allowed-p.txt"), "content": "P"})], BYP)
    res.append((not r["exists"]("blocked-p.txt") and r["exists"]("allowed-p.txt"), "4 相容：讀 .tool_input.path 的既有腳本仍擋下 blocked-p.txt（路徑保留一版並存）", r["out"][-300:]))
    # 5 模型自帶的 file_path 不能繞過（以 path 推算的值覆寫）
    settings = hooks("PreToolUse", "Write", hook_script("f5", cc_guard("file_path", ROOT + "/f5.log")))
    c = setup("f5", settings)
    r = run(c, [("write", {"path": ab(c, "blocked-f.txt"), "file_path": ab(c, "allowed-f.txt"), "content": "F"})], BYP)
    res.append((not r["exists"]("blocked-f.txt"), "5 模型自帶假 file_path 不能繞過：blocked-f.txt 仍被擋下", r["out"][-300:]))
    # 6 PostToolUse 也帶 CC 欄位名
    settings = hooks("PostToolUse", "Write", hook_script("post6", cc_log("file_path", ROOT + "/post6.log")))
    c = setup("post6", settings)
    r = run(c, [("write", {"path": ab(c, "post.txt"), "content": "PO"})], BYP)
    logged = [x for x in r["log"].splitlines() if x.strip()] if os.path.exists(ROOT + "/post6.log") else []
    res.append((any(x.endswith("post.txt") and x.startswith("/") for x in logged), "6 PostToolUse 的 tool_input 也以 file_path 送出（hook 收到 %s）" % (logged[:1],), r["out"][-300:]))
    # 7 updatedInput 以 file_path 改寫；7b 控制組（path）
    settings = hooks("PreToolUse", "Write", hook_script("rd7", cc_redirect("file_path", pj("rd7") + "/redir-7.txt")))
    c = setup("rd7", settings)
    r = run(c, [("write", {"path": ab(c, "orig-7.txt"), "content": "R7"})], BYP)
    res.append((r["exists"]("redir-7.txt") and not r["exists"]("orig-7.txt"), "7 hook 回傳 updatedInput.file_path 改寫路徑：寫入 redir-7.txt，orig-7.txt 未建立", r["out"][-300:]))
    settings = hooks("PreToolUse", "Write", hook_script("rd7b", cc_redirect("path", pj("rd7b") + "/redir-7b.txt")))
    c = setup("rd7b", settings)
    r = run(c, [("write", {"path": ab(c, "orig-7b.txt"), "content": "R7"})], BYP)
    res.append((r["exists"]("redir-7b.txt") and not r["exists"]("orig-7b.txt"), "7b 控制組：hook 回傳 updatedInput.path 改寫路徑（既有行為）", r["out"][-300:]))
    # 8 Glob／Grep 欄位名：hook 看見的 tool_input 含 pattern
    settings = hooks("PreToolUse", "Glob", hook_script("gl8", "cat >> %s/gl8.log; echo >> %s/gl8.log; exit 0" % (ROOT, ROOT)))
    c = setup("gl8", settings)
    r = run(c, [("glob", {"pattern": "*.txt"}), ("read", {"path": ab(c, "a.txt")})], BYP)
    lg = open(ROOT + "/gl8.log").read() if os.path.exists(ROOT + "/gl8.log") else ""
    res.append(('"pattern"' in lg and '"*.txt"' in lg, "8 Glob 的 hook tool_input 含 CC 欄位 pattern（收到：%s）" % lg.strip()[:120], r["out"][-300:]))
    return res

def scen_approver():
    res = []
    def perm_cfg(tag, mode, r1="", r2=""):
        cfg = ROOT + "/" + tag + ".mcp.json"; lg = ROOT + "/" + tag + ".perm.log"
        json.dump({"mcpServers": {"perm": {"command": "python3", "args": ["-I", ROOT + "/tools/perm.py"], "env": {"PERM_LOG": lg, "PERM_MODE": mode, "PERM_R1": r1, "PERM_R2": r2}}}}, open(cfg, "w"))
        return cfg, lg
    def ptargs(cfg): return ("--permission-prompt-tool", "mcp__perm__approve", "--mcp-config", cfg)
    def log_inputs(lg): return [json.loads(x)["input"] for x in open(lg).read().splitlines() if x.strip()] if os.path.exists(lg) else []

    # 8a 核准工具收到絕對路徑的 file_path（Write、Edit），原樣回傳不變
    cfg, lg = perm_cfg("pa", "echo")
    c = setup("pa", {}, {"pt-e.txt": "orig\n"})
    r = run(c, [("write", {"path": ab(c, "pt-w.txt"), "content": "PW"}), ("edit", {"path": ab(c, "pt-e.txt"), "old_string": "orig", "new_string": "NEW"})], ptargs(cfg))
    ins = log_inputs(lg)
    fp = [i.get("file_path", "") for i in ins]
    res.append((any(f.startswith("/") and f.endswith("pt-w.txt") for f in fp) and any(f.startswith("/") and f.endswith("pt-e.txt") for f in fp)
                and r["exists"]("pt-w.txt") and "NEW" in r["read"]("pt-e.txt"),
                "9 核准工具收到絕對路徑 file_path（Write、Edit）；原樣回傳時寫入正常（收到 file_path=%s）" % fp, r["out"][-300:]))
    # 9b 只改 file_path → 寫到新路徑，原路徑不變
    cfg, lg = perm_cfg("pb", "file", pj("pb") + "/redir-pt.txt")
    c = setup("pb", {})
    r = run(c, [("write", {"path": ab(c, "pt-orig.txt"), "content": "PB"})], ptargs(cfg))
    res.append((r["exists"]("redir-pt.txt") and not r["exists"]("pt-orig.txt"), "9b 核准工具只改 file_path：寫到 redir-pt.txt，原路徑 pt-orig.txt 未建立", r["out"][-300:]))
    # 9c 只改 path → 寫到新路徑（既有行為）
    cfg, lg = perm_cfg("pc", "path", pj("pc") + "/redir-pt2.txt")
    c = setup("pc", {})
    r = run(c, [("write", {"path": ab(c, "pt-orig2.txt"), "content": "PC"})], ptargs(cfg))
    res.append((r["exists"]("redir-pt2.txt") and not r["exists"]("pt-orig2.txt"), "9c 核准工具只改 path：寫到 redir-pt2.txt（既有行為，原路徑未建立）", r["out"][-300:]))
    # 9d 兩欄都改且不同 → 拒絕
    cfg, lg = perm_cfg("pd", "both", pj("pd") + "/red-a.txt", pj("pd") + "/red-b.txt")
    c = setup("pd", {})
    r = run(c, [("write", {"path": ab(c, "pt-conf.txt"), "content": "PD"})], ptargs(cfg))
    tr = r["trs"][0] if r["trs"] else (None, "")
    res.append((tr[0] is True and not r["exists"]("pt-conf.txt") and not r["exists"]("red-a.txt") and not r["exists"]("red-b.txt"),
                "9d file_path 與 path 同時改成不同路徑：拒絕（tool_result is_error=%s，三個路徑都未寫入）" % (tr[0],), r["out"][-300:]))
    return res

def scen_other_fields():
    # 10 Grep／WebFetch／Agent 的 hook tool_input 欄位名稱（PM 2027-01-01 追加補測）。比對依據：REQ-250 5.5.1 的 Grep 列與總表 WebFetch 列；
    # Agent 依 REQ-035（subagent_type）與 CC 工具定義的 description、prompt。WebFetch 指向 127.0.0.1:9，不連外。
    res = []
    calls = [
        ("10a", "Grep", {"pattern": "base", "path": "a.txt", "glob": "*.txt", "type": "txt", "output_mode": "content", "-i": True, "-n": True, "head_limit": 5, "multiline": False}),
        ("10b", "WebFetch", {"url": "http://127.0.0.1:9/d183", "prompt": "summarize"}),
        ("10c", "Agent", {"description": "d183 probe", "prompt": "D183-SUBTASK reply ok", "subagent_type": "general-purpose"}),
    ]
    for lab, tool, inp in calls:
        tag = "of" + lab; lg = ROOT + "/" + tag + ".jsonl"
        c = setup(tag, hooks("PreToolUse", "*", hook_script(tag, "cat >> %s; echo >> %s; exit 0" % (lg, lg))))
        SCEN[tag] = [];
        # 先取一次工具清單，確認實際註冊名稱（大小寫不分）
        run(c, [], (*BYP, "--tools", "default"))
        names = [n for n in SCHEMA if n.replace("_", "").lower() == tool.lower()]
        name = names[0] if names else tool
        run(c, [(name, inp)], (*BYP, "--tools", "default"))
        got = [json.loads(x) for x in open(lg).read().splitlines() if x.strip()] if os.path.exists(lg) else []
        hit = [g for g in got if str(g.get("tool_name", "")).replace("_", "").lower() == tool.lower()]
        keys = sorted(hit[0]["tool_input"]) if hit else []
        print("INFO %s 註冊名=%s schema 屬性=%s" % (lab, name, SCHEMA.get(name)))
        print("INFO %s hook tool_name=%s tool_input=%s" % (lab, hit[0]["tool_name"] if hit else None, json.dumps(hit[0]["tool_input"], ensure_ascii=False) if hit else None))
        missing = [k for k in inp if k not in keys]; unknown_schema = [k for k in inp if k not in (SCHEMA.get(name) or [])]
        # 只判定 hook 鍵名（D-183 範圍）；schema 缺欄位屬工具參數對齊（REQ-250），列出不判定
        res.append((bool(hit) and not missing,
                    "%s %s：hook 鍵名=%s；送入但 hook 沒有=%s（附記：CC 欄位不在 ommd schema=%s）" % (lab, tool, keys, missing, unknown_schema), ""))
    return res

jobs = [scen_write_edit_read, scen_approver, scen_other_fields]
rows = []
with cf.ThreadPoolExecutor(3) as ex:
    futs = [ex.submit(j) for j in jobs]
    for f in futs:
        try: rows.extend(f.result())
        except Exception as e: rows.append((False, "執行例外：%r" % (e,), ""))
fail = 0
for ok, desc, detail in rows:
    lab, text = desc.split(" ", 1)
    if ok: print("PASS", lab, text)
    else:
        fail = 1; print("FAIL", lab, text); print("  證據：", detail.replace("\n", "\n         ")[-600:])
sys.exit(fail)
PY
D183_SB="$SB" python3 -I "$ROOT/drive.py" "$ROOT" "$BIN" "$SB"; rc=$?
exit $rc
