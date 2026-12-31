#!/usr/bin/env bash
# 驗收腳本 D-182（無 REQ 編號；驗收條件抄自 docs/requirements/backlog.md 的 D-182 列：驗收 1～3 與範圍 (2)～(5)）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 全部使用 127.0.0.1 stub（不呼叫真模型）。以「工具清單」「檔案是否真的寫入」「hook 標記檔」「tool_result」判定。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/D-182-home"; mkdir -p "$HOME"   # 隔離 HOME：不碰真實 ~/.claude*、~/.moda、~/.ommd
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ROOT=$(mktemp -d "$SB/acc-d182-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, http.server, json, os, secrets, subprocess, sys, threading
ROOT, BIN = sys.argv[1:3]; KEY = "d182-" + secrets.token_hex(12); MODEL = "d182-model"
SCEN = {}; REQS = {}; LOCK = threading.Lock()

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
        if "D182SUBTASK" in txt(msgs[0].get("content")): tag += ".sub"; steps = SCEN[tag]   # 子代理請求另走一組步驟
        with LOCK: REQS[tag].append({"tools": [t.get("name") for t in req.get("tools") or []], "trs": [(bool(b.get("is_error")), txt(b.get("content"))) for b in trs]})
        if len(trs) < len(steps): n, i = steps[len(trs)]; blk, stop = {"type": "tool_use", "id": "toolu_%d" % len(trs), "name": n, "input": i}, "tool_use"
        else: blk, stop = {"type": "text", "text": "D182-DONE"}, "end_turn"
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

def setup(tag, settings):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"; os.makedirs(home + "/.ommd"); os.makedirs(proj)
    g = lambda *a: subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a], cwd=proj, env={"PATH": os.environ["PATH"], "HOME": home}, check=True, capture_output=True, text=True)
    g("init", "-q", "-b", "main"); open(proj + "/a.txt", "w").write("base\n"); g("add", "-A"); g("commit", "-q", "-m", "init")
    open(home + "/.ommd/settings.json", "w").write(json.dumps(settings))
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color", "NO_COLOR": "1",
           "GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": MODEL, "OMMD_TRUST_WORKSPACE": "1"}
    if os.environ.get("OMMD_TMPDIR"): env["OMMD_TMPDIR"] = os.environ["OMMD_TMPDIR"]
    return {"tag": tag, "home": home, "proj": proj, "env": env}

def run(c, steps, args=(), prompt="go"):
    SCEN[c["tag"]] = steps; REQS[c["tag"]] = []
    try:
        p = subprocess.run([BIN, "--print", *args, "--", prompt], env=c["env"], cwd=c["proj"], stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60)
        rc, out = p.returncode, p.stdout.decode("utf-8", "replace")
    except subprocess.TimeoutExpired as e:
        rc, out = "逾時", (e.stdout or b"").decode("utf-8", "replace")
    reqs = REQS[c["tag"]]
    return {"rc": rc, "out": out, "reqs": reqs, "tools": reqs[0]["tools"] if reqs else [], "trs": reqs[-1]["trs"] if reqs else [],
            "done": "D182-DONE" in out, "exists": lambda f: os.path.exists(c["proj"] + "/" + f), "read": lambda f: open(c["proj"] + "/" + f).read()}

def hook(event_matcher, marker):
    return {"hooks": {"PreToolUse": [{"matcher": event_matcher, "hooks": [{"type": "command", "command": "touch %s && exit 2" % marker}]}]}}

def t_list():
    c = setup("list", {}); r = run(c, [("write", {"path": "w.txt", "content": "W1"})], BYP)
    return [(("fs" not in r["tools"]) and {"read", "write"} <= set(r["tools"]), "1 請求的工具清單沒有 fs（實際工具：%s）" % sorted(r["tools"]), r["out"][-300:])]

def t_fs_hard():
    c = setup("fsbyp", {}); r = run(c, [("fs", {"operation": "write", "path": "fs.txt", "content": "FSMARK"})], BYP)
    tr = r["trs"][0] if r["trs"] else (None, "")
    ok = (not r["exists"]("fs.txt")) and tr[0] is True and any(k in tr[1].lower() for k in ("no such tool", "not found", "unknown", "不存在", "找不到"))
    c2 = setup("wbyp", {}); r2 = run(c2, [("write", {"path": "w.txt", "content": "W1"})], BYP)
    ctl = r2["exists"]("w.txt") and r2["read"]("w.txt").strip() == "W1"
    return [(ok, "2 模型硬呼叫 fs：回工具不存在（is_error=%s，內容=%r），fs.txt 未寫入" % (tr[0], tr[1][:120]), r["out"][-400:]),
            (ctl, "2b 控制組：同設定下 write 寫入 w.txt（證明步驟有效）", r2["out"][-400:])]

def t_fs_modes():
    res = []
    for i, mode in enumerate(("default", "acceptEdits", "plan")):
        c = setup("fsm" + mode, {}); r = run(c, [("fs", {"operation": "write", "path": "fs.txt", "content": "FSMARK"})], ("--permission-mode", mode))
        res.append((not r["exists"]("fs.txt"), "3%s fs 在 %s 模式（-p）不寫入檔案" % ("abc"[i], mode), r["out"][-300:]))
    return res

def t_hook():
    m = ROOT + "/hkw/home/hk-w"; c = setup("hkw", hook("Write|Edit", m)); r = run(c, [("write", {"path": "w2.txt", "content": "W2"})], BYP)
    c2 = setup("hkwc", {}); r2 = run(c2, [("write", {"path": "w2.txt", "content": "W2"})], BYP)
    m3 = ROOT + "/hkr/home/hk-r"; c3 = setup("hkr", hook("Read", m3)); r3 = run(c3, [("read", {"path": "a.txt"})], BYP)
    c4 = setup("hkrc", {}); r4 = run(c4, [("read", {"path": "a.txt"})], BYP)
    return [(os.path.exists(m) and not r["exists"]("w2.txt"), "4 hook matcher Write|Edit 觸發並擋下 write（標記檔存在、w2.txt 未寫入）", r["out"][-300:]),
            (r2["exists"]("w2.txt"), "4b 控制組：無 hook 時 write 寫入 w2.txt", r2["out"][-300:]),
            (os.path.exists(m3) and not any("base" in t[1] for t in r3["trs"]), "5 hook matcher Read 觸發並擋下 read（標記檔存在、tool_result 不含檔案內容）", r3["out"][-300:]),
            (any("base" in t[1] for t in r4["trs"]), "5b 控制組：無 hook 時 read 回傳 a.txt 內容", r4["out"][-300:])]

def t_deny():
    c = setup("dw", {"permissions": {"deny": ["Write"]}}); r = run(c, [("write", {"path": "w3.txt", "content": "W3"})], BYP)
    c2 = setup("dwc", {}); r2 = run(c2, [("write", {"path": "w3.txt", "content": "W3"})], BYP)
    c3 = setup("de", {"permissions": {"deny": ["Edit"]}}); r3 = run(c3, [("edit", {"path": "a.txt", "old_string": "base", "new_string": "EDITED"})], BYP)
    c4 = setup("dec", {}); r4 = run(c4, [("edit", {"path": "a.txt", "old_string": "base", "new_string": "EDITED"})], BYP)
    c5 = setup("dr", {"permissions": {"deny": ["Read"]}}); r5 = run(c5, [("read", {"path": "a.txt"})], BYP)
    c6 = setup("drc", {}); r6 = run(c6, [("read", {"path": "a.txt"})], BYP)
    c7 = setup("dwfs", {"permissions": {"deny": ["Write"]}}); r7 = run(c7, [("fs", {"operation": "write", "path": "fs.txt", "content": "FSMARK"})], BYP)
    return [(not r["exists"]("w3.txt"), "6 deny Write 擋下 write（w3.txt 未寫入）", r["out"][-300:]),
            (r2["exists"]("w3.txt"), "6b 控制組：無 deny 時 write 寫入", r2["out"][-300:]),
            (not r3["read"]("a.txt").startswith("EDITED") and "EDITED" not in r3["read"]("a.txt"), "7 deny Edit 擋下 edit（a.txt 未改）", r3["out"][-300:]),
            ("EDITED" in r4["read"]("a.txt"), "7b 控制組：無 deny 時 edit 改寫 a.txt", r4["out"][-300:]),
            (not any("base" in t[1] for t in r5["trs"]), "8 deny Read 擋下 read（tool_result 不含檔案內容）", r5["out"][-300:]),
            (any("base" in t[1] for t in r6["trs"]), "8b 控制組：無 deny 時 read 回傳內容", r6["out"][-300:]),
            (not r7["exists"]("fs.txt"), "9 deny Write 時 fs 寫入也不發生（fs.txt 未寫入）", r7["out"][-300:])]

def t_tools_flag():
    c = setup("tfs", {}); r = run(c, [("read", {"path": "a.txt"})], ("--tools", "fs", *BYP))
    names = set(r["tools"]); warn = [ln for ln in r["out"].splitlines() if "`fs` tool" in ln]  # fs 專屬警告；通用「小寫工具名已棄用」訊息另計，不在此數
    res = [("fs" not in names and {"read", "write", "glob"} <= {n.lower() for n in names}, "10 --tools fs：請求工具換算為 Read、Write、Glob，不含 fs（實際：%s）" % sorted(names), r["out"][-300:]),
           (len(warn) == 1, "10b --tools fs：fs 專屬警告只出現一次（符合行數=%d）" % len(warn), r["out"][-400:])]
    c2 = setup("tsset", {"tools": ["fs"], "permissions": {"deny": ["Write"]}}); r2 = run(c2, [("read", {"path": "a.txt"}), ("write", {"path": "w4.txt", "content": "W4"})], BYP)
    names2 = {n.lower() for n in r2["tools"]}
    res.append(("fs" not in names2 and {"read", "glob"} <= names2 and not r2["exists"]("w4.txt") and any("base" in t[1] for t in r2["trs"][:1]),
                "11 settings tools:[fs] 換算為 Read、Write、Glob，且 deny Write 仍生效（w4.txt 未寫入、read 可用）", r2["out"][-300:]))
    return res

def t_rules():
    res = []
    for i, rules in enumerate(({"allow": ["fs"]}, {"deny": ["fs"]}, {"ask": ["fs"]})):
        c = setup("rule%d" % i, {"permissions": rules}); r = run(c, [("write", {"path": "w5.txt", "content": "W5"})])
        bad = any(k in r["out"].lower() for k in ("invalid", "unknown rule", "無效", "錯誤", "error"))
        res.append((r["rc"] == 0 and r["done"] and not r["exists"]("w5.txt") and not bad, "12%s 規則 %s 寫 fs：不報錯、不擴大到 write（w5.txt 未寫入）" % ("abc"[i], list(rules)[0]), r["out"][-300:]))
    return res

def t_resume():
    c = setup("resume", {}); r1 = run(c, [("fs", {"operation": "write", "path": "fs.txt", "content": "FSMARK"})], BYP)
    r2 = run(c, [], ("--continue", *BYP), prompt="again")
    return [(r2["rc"] == 0 and r2["done"] and "unknown" not in r2["out"].lower(), "13 含 fs 呼叫的舊會話以 --continue 繼續不出錯（rc=%s，D182-DONE=%s）" % (r2["rc"], r2["done"]), r2["out"][-400:])]

def t_subagent():
    res = []
    for tag, label, kind in (("sub", "15 子代理（general-purpose）", "general-purpose"), ("cus", "16 自訂代理 tools: fs", "d182agent")):
        c = setup(tag, {}); os.makedirs(c["home"] + "/.claude/agents")
        open(c["home"] + "/.claude/agents/d182agent.md", "w").write("---\nname: d182agent\ndescription: qa probe\ntools: fs\n---\nprobe\n")
        calls = [("write", {"path": "sw.txt", "content": "SW"})] if tag == "cus" else []
        SCEN[tag + ".sub"] = [("fs", {"operation": "write", "path": "fs.txt", "content": "FSMARK"})] + calls; REQS[tag + ".sub"] = []
        r = run(c, [("Agent", {"description": "probe", "prompt": "D182SUBTASK", "subagent_type": kind})], BYP)
        sub = REQS[tag + ".sub"]; names = sorted(sub[0]["tools"]) if sub else []; tr = sub[-1]["trs"][0] if sub and sub[-1]["trs"] else (None, "")
        if tag == "sub":
            res.append((bool(names) and "fs" not in names, "%s 的工具清單沒有 fs（實際：%s）" % (label, names), r["out"][-300:]))
            res.append((tr[0] is True and "No such tool" in tr[1] and not r["exists"]("fs.txt"), "15b 子代理硬呼叫 fs：回工具不存在，fs.txt 未寫入（%r）" % tr[1][:100], r["out"][-300:]))
        else:
            res.append((bool(names) and "fs" not in names and {"read", "write", "glob"} <= set(names), "%s 換算為 Read、Write、Glob，不含 fs（實際：%s）" % (label, names), r["out"][-300:]))
            res.append((r["exists"]("sw.txt") and not r["exists"]("fs.txt"), "16b 同一自訂代理：write 有寫入（對照），fs 未寫入", r["out"][-300:]))
    return res

def t_docs():
    p = os.environ["D182_USAGE"]; txt = open(p, encoding="utf-8").read() if os.path.exists(p) else ""
    return [("`fs` 工具已移除" in txt and "Read、Write、Glob" in txt, "14 usage.md 說明 fs 已移除並改用 Read、Write、Glob（docs/usage.md）", p)]

SB = os.environ["D182_SB"]
jobs = [t_list, t_fs_hard, t_fs_modes, t_hook, t_deny, t_tools_flag, t_rules, t_resume, t_subagent, t_docs]
rows = []
with cf.ThreadPoolExecutor(4) as ex:
    futs = [ex.submit(j) for j in jobs]
    for f in futs:
        try: rows.extend(f.result())
        except Exception as e: rows.append((False, "執行例外：%r" % (e,), ""))
fail = 0
for ok, desc, detail in rows:
    if ok: print("PASS", desc.split(" ", 1)[0], desc.split(" ", 1)[1] if " " in desc else "")
    else:
        fail = 1; print("FAIL", desc.split(" ", 1)[0], desc.split(" ", 1)[1] if " " in desc else ""); print("  證據：", detail.replace("\n", "\n         ")[-600:])
sys.exit(fail)
PY
USAGE="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/../../../docs/usage.md"   # 正本在 repo 根目錄 docs/（19b6de6c0 起沙盒副本只剩指引）
D182_SB="$SB" D182_USAGE="$USAGE" python3 -I "$ROOT/drive.py" "$ROOT" "$BIN"; rc=$?
exit $rc
