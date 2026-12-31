#!/usr/bin/env bash
# 驗收腳本 D-144（defect：deny／ask 的工具名稱支援 `*`；驗收條件見 backlog 該列與 handoff/D-095-swe-20262381.md 的 L5）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，預設 ommd>。
# 以 127.0.0.1 stub 模型＋（互動）tmux PTY＋（MCP）stdio 伺服器實測；判定看工具清單（送給模型的 tools）、標記檔、伺服器啟動標記、工具結果與 stderr 警告。
# 隔離 HOME：$SB/D-144-home（INCIDENT-claude-json-purge）；假金鑰；不讀 ~/.claude*、~/.moda、~/.ommd。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-144-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
echo "受測執行檔：$BINP；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
python3 -I - "$SB" "$BINP" <<'PY'
import http.server, json, os, re, secrets, shlex, shutil, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
SB, BINP = sys.argv[1:3]
ROOT = os.path.join(os.path.abspath(SB), "d144-" + secrets.token_hex(3)); os.makedirs(ROOT)
SOCK = ROOT + "/t.sock"; MODEL = "d144-m"
# 例外／中斷／逾時也關掉本次私有 socket 的 tmux server（remain-on-exit 會讓它永久存活）
import atexit, signal
_QA_PID = os.getpid()
def _qa_kill_tmux():
    if os.getpid() == _QA_PID:
        subprocess.run(["tmux", "-S", SOCK, "kill-server"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
atexit.register(_qa_kill_tmux)
def _qa_on_signal(num, frame):
    _qa_kill_tmux()
    os._exit(128 + num)
for _s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
    if signal.getsignal(_s) != signal.SIG_IGN:
        signal.signal(_s, _qa_on_signal)
MENU = r"1\. Yes\s*\n\s*(?:❯\s*)?2\. No"    # SA-355 M12：核准改為 Yes／No 選單（舊："Allow this action? [y/n]"）
FAILS = []; SCEN = {}; REQS = {}; LOCK = threading.Lock(); TLOCK = threading.Lock()
def one(s, n=600): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, msg):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(msg)), flush=True)
    if not cond: FAILS.append(i)
def info(i, msg): print("INFO %s %s" % (i, one(msg)), flush=True)

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]; msgs = req.get("messages") or []
        last = msgs[-1].get("content") if msgs else ""
        parts = last if isinstance(last, list) else []
        trs = [str(b.get("content")) for b in parts if isinstance(b, dict) and b.get("type") == "tool_result"]
        with LOCK:
            REQS[tag].append({"tools": [t.get("name") for t in req.get("tools") or []], "trs": trs})
        sc = SCEN[tag]
        if trs: blocks = [("text", "D144-DONE")]
        else: blocks = [("tool", sc["name"], sc["input"])]
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
        base = {"id": "msg_x", "type": "message", "role": "assistant", "model": MODEL, "stop_sequence": None}
        ev = [("message_start", {"message": dict(base, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})})]
        for i, b in enumerate(blocks):
            if b[0] == "tool":
                ev += [("content_block_start", {"index": i, "content_block": {"type": "tool_use", "id": "toolu_%d_%d" % (time.time_ns(), i), "name": b[1], "input": {}}}),
                       ("content_block_delta", {"index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b[2])}}), ("content_block_stop", {"index": i})]
            else:
                ev += [("content_block_start", {"index": i, "content_block": {"type": "text", "text": ""}}),
                       ("content_block_delta", {"index": i, "delta": {"type": "text_delta", "text": b[1]}}), ("content_block_stop", {"index": i})]
        ev += [("message_delta", {"delta": {"stop_reason": "tool_use" if blocks[0][0] == "tool" else "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
        try:
            for e, d in ev: self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        except OSError: pass
SRV = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); SRV.daemon_threads = True
threading.Thread(target=SRV.serve_forever, daemon=True).start(); URL = "http://127.0.0.1:%d" % SRV.server_address[1]

MCPSRV = ROOT + "/mcp_srv.py"
open(MCPSRV, "w").write('''import json, sys
open(sys.argv[1], "a").write("spawned\\\\n")
for l in sys.stdin:
    m = json.loads(l); k = m.get("method")
    if "id" not in m: continue
    r = ({"protocolVersion": m.get("params", {}).get("protocolVersion", "2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "d144", "version": "1"}} if k == "initialize"
         else {"tools": [{"name": "ping", "description": "d", "inputSchema": {"type": "object", "properties": {}}}]} if k == "tools/list"
         else {"content": [{"type": "text", "text": "D144-PONG"}]} if k == "tools/call" else {})
    print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": r}), flush=True)
''')

def tm(*a): return subprocess.run(["tmux", "-u", "-S", SOCK, "-f", "/dev/null", *a], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")
def screen(tag): return tm("capture-pane", "-p", "-J", "-S", "-", "-t", tag)

def setup(tag, settings, mcp=False):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"; tmp = d + "/tmp"
    for p in (home + "/.ommd", proj, tmp): os.makedirs(p, exist_ok=True)
    open(home + "/.ommd/settings.json", "w").write(json.dumps(settings))
    if mcp:
        open(proj + "/.mcp.json", "w").write(json.dumps({"mcpServers": {"d144": {"type": "stdio", "command": "python3", "args": ["-I", MCPSRV, d + "/spawn-marker"]}}}))
    REQS[tag] = []
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TERM": "xterm-256color", "SHELL": "/bin/bash",
           "OMMD_API_KEY": "d144-fake-" + secrets.token_hex(6), "OMMD_BASE_URL": URL + "/" + tag, "OMMD_MODEL": MODEL,
           "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": tmp}
    return d, proj, env

def run_p(tag, settings, args, name, inp, mcp=False):
    SCEN[tag] = {"name": name, "input": inp}
    d, proj, env = setup(tag, settings, mcp)
    p = subprocess.run([BINP, "-p", "go", *args], cwd=proj, env=env, stdin=subprocess.DEVNULL, capture_output=True, timeout=60)
    q = REQS[tag]
    return {"rc": p.returncode, "err": p.stderr.decode("utf-8", "replace"), "out": p.stdout.decode("utf-8", "replace"),
            "tools": q[0]["tools"] if q else None, "trs": q[-1]["trs"] if q else [], "n": len(q), "marker": os.path.exists(proj + "/m1"),
            "spawned": os.path.exists(d + "/spawn-marker"), "done": "D144-DONE" in p.stdout.decode("utf-8", "replace")}

def run_tui(tag, settings, answer, name="bash", inp={"command": "touch m1"}):
    SCEN[tag] = {"name": name, "input": inp}
    d, proj, env = setup(tag, settings)
    cmd = shlex.join(["env", "-i", *["%s=%s" % kv for kv in env.items()], "timeout", "90", BINP])
    with TLOCK:
        tm("new-session", "-d", "-s", tag, "-x", "120", "-y", "40", "-c", proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    end = time.time() + 25
    while time.time() < end and "❯" not in screen(tag): time.sleep(0.2)
    tm("send-keys", "-t", tag, "-l", "go"); tm("send-keys", "-t", tag, "Enter")
    prompted = False; end = time.time() + 20
    while time.time() < end:
        s = screen(tag)
        if re.search(MENU, s): prompted = True; break
        if "D144-DONE" in s: break
        time.sleep(0.2)
    if prompted and answer:
        if answer == "n": tm("send-keys", "-t", tag, "-l", "2")     # 數字 2 = No（不送 Enter）
        else: tm("send-keys", "-t", tag, "Enter")                     # Enter = 游標所在的 Yes
    end = time.time() + 15
    while time.time() < end and "D144-DONE" not in screen(tag): time.sleep(0.2)
    time.sleep(1); s = screen(tag)
    tm("send-keys", "-t", tag, "-l", "/exit"); tm("send-keys", "-t", tag, "Enter")
    return {"prompted": prompted, "marker": os.path.exists(proj + "/m1"), "done": "D144-DONE" in s, "tools": REQS[tag][0]["tools"] if REQS[tag] else None}

BYP = ["--permission-mode", "bypassPermissions"]
def job(name):
    if name == "A":   # deny *：工具不提供、呼叫被拒（-p）
        r = run_p("ta", {"permissions": {"deny": ["*"]}}, BYP, "bash", {"command": "touch m1"})
        check("A", r["tools"] == [] and not r["marker"] and bool(r["trs"]),
              "deny *（-p，bypass）：送給模型的工具清單=%s（應空）；touch 標記=%s（應無）；工具結果=%s" % (r["tools"], r["marker"], one(r["trs"], 160)))
    if name == "B":   # deny Ba*：bash 不提供、其他保留
        r = run_p("tb", {"permissions": {"deny": ["Ba*"]}}, BYP, "bash", {"command": "touch m1"})
        check("B", r["tools"] is not None and "bash" not in r["tools"] and "read" in r["tools"] and not r["marker"],
              "deny Ba*（-p，bypass）：工具清單不含 bash=%s、仍含 read=%s；標記=%s（應無）；工具結果=%s" % ("bash" not in (r["tools"] or []), "read" in (r["tools"] or []), r["marker"], one(r["trs"], 160)))
    if name == "C":   # ask *：-p 拒絕（bypass 模式下 ask 仍生效）
        r = run_p("tc", {"permissions": {"ask": ["*"]}}, BYP, "bash", {"command": "touch m1"})
        check("C", "bash" in (r["tools"] or []) and not r["marker"] and any("permission denied" in t for t in r["trs"]),
              "ask *（-p，bypass）：工具清單仍含 bash=%s（ask 不移除）；標記=%s（應無）；工具結果=%s" % ("bash" in (r["tools"] or []), r["marker"], one(r["trs"], 200)))
    if name == "D":   # allow * / B*：不放行且有警告（-p，預設模式）
        r1 = run_p("te1", {"permissions": {"allow": ["*"]}}, [], "bash", {"command": "touch m1"})
        r2 = run_p("te2", {"permissions": {"allow": ["B*"]}}, [], "bash", {"command": "touch m1"})
        ok = (not r1["marker"] and not r2["marker"] and "'*'" in r1["err"] and "'B*'" in r2["err"] and "warning" in r1["err"] and "warning" in r2["err"])
        check("D", ok, "allow *／B*（-p，預設）：標記 *=%s、B*=%s（應皆無）；stderr 警告含 '*'=%s、'B*'=%s" % (r1["marker"], r2["marker"], "'*'" in r1["err"], "'B*'" in r2["err"]))
    if name == "E":   # 控制：沒有規則照常執行
        r = run_p("tf", {}, BYP, "bash", {"command": "touch m1"})
        check("E", r["marker"] and r["done"], "沒有規則（-p，bypass）：標記=%s（應有）；回合完成=%s" % (r["marker"], r["done"]))
    if name == "F":   # MCP：deny * 擋 MCP 工具（不啟動伺服器、不提供）
        r = run_p("tm", {"enabledMcpjsonServers": ["d144"], "permissions": {"deny": ["*"]}}, BYP, "mcp__d144__ping", {}, mcp=True)
        info("F-spawn", "deny * 時 MCP 伺服器程序是否被啟動（僅資訊，不列為判定）=%s" % r["spawned"])
        check("F", not any(t.startswith("mcp__d144__") for t in (r["tools"] or [])) and bool(r["trs"]) and "No such tool" in r["trs"][0] and "D144-PONG" not in " ".join(r["trs"]),
              "deny *（-p，bypass）＋MCP 伺服器 d144（已核准）：工具清單含 mcp__d144__*=%s（應否）；呼叫被拒=%s（應是）；工具結果含 PONG=%s（應否）" % (
                  any(t.startswith("mcp__d144__") for t in (r["tools"] or [])), bool(r["trs"]) and "No such tool" in r["trs"][0], "D144-PONG" in " ".join(r["trs"])))
    if name == "G":   # MCP 控制：沒有規則時照常呼叫
        r = run_p("tn", {"enabledMcpjsonServers": ["d144"]}, BYP, "mcp__d144__ping", {}, mcp=True)
        check("G", r["spawned"] and "D144-PONG" in " ".join(r["trs"]), "沒有規則（-p，bypass）＋MCP：伺服器啟動=%s（應有）；工具結果含 PONG=%s（應有）" % (r["spawned"], "D144-PONG" in " ".join(r["trs"])))
    if name == "H":   # 互動：ask * 詢問，y 核准後執行
        r = run_tui("ti1", {"permissions": {"ask": ["*"]}}, "y")
        check("H1", r["prompted"] and r["marker"], "互動 ask *：出現詢問=%s；答 y 後標記=%s（應有）" % (r["prompted"], r["marker"]))
    if name == "I":   # 互動：ask * 答 n 不執行
        r = run_tui("ti2", {"permissions": {"ask": ["*"]}}, "n")
        check("I", r["prompted"] and not r["marker"], "互動 ask *：出現詢問=%s；答 n 後標記=%s（應無）" % (r["prompted"], r["marker"]))
    if name == "J":   # 互動：allow * 不放行（仍詢問）
        r = run_tui("ti3", {"permissions": {"allow": ["*"]}}, "n")
        check("J", r["prompted"] and not r["marker"], "互動 allow *：仍出現詢問=%s（應是）；答 n 後標記=%s（應無）" % (r["prompted"], r["marker"]))
    if name == "K":   # 互動：deny * 不提供、不詢問
        r = run_tui("ti4", {"permissions": {"deny": ["*"]}}, "y")
        check("K", not r["prompted"] and not r["marker"] and r["tools"] == [], "互動 deny *：出現詢問=%s（應否）；標記=%s（應無）；工具清單=%s（應空）" % (r["prompted"], r["marker"], r["tools"]))
    return name

with ThreadPoolExecutor(6) as ex:
    list(ex.map(job, ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K"]))
subprocess.run(["tmux", "-S", SOCK, "kill-server"], stderr=subprocess.DEVNULL)
shutil.rmtree(os.path.join(ROOT, "_"), True)
print("FAILS:", FAILS, flush=True)
sys.exit(1 if FAILS else 0)
PY
rc=$?
exit $rc
