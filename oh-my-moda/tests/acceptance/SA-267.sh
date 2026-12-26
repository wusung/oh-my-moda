#!/usr/bin/env bash
# 驗收腳本 SA-267（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-261-mcp-event-subscription.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# v0.9.0-rc.2 重驗（PR #450，設定鍵 mcpEventSubscriptions，預設 false）：
#   127.0.0.1 Anthropic stub（隨機假金鑰；第 1 輪讀 ev267 的資源，第 2 輪回 STUB-DONE；記錄 tool_result）＋
#   沙盒內 stdio MCP stub server（宣告 resources.subscribe；initialized 後推 notifications/message＋resources/updated；
#   收到 resources/subscribe 後再推 resources/updated，2 秒後再推一則 notifications/message＝EVT267-LATE；記錄收到的 JSON-RPC）。
#   每情境獨立假 HOME（$SB/SA-267-home/<情境>）；ommd 一律 timeout 包住、輸出上限；互動用 PTY（160x40、回 CPR）。約 1～2 分鐘。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub /v1/models 回 moda
export HOME="$SB/SA-267-home"; mkdir -p "$HOME" || exit 2
ROOT="$SB/acc-sa267-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/tools" || exit 2

# ---- Anthropic Messages stub ----
cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
CNT = [0]
# SA-305：tools 清單有通用 mcp 工具（舊版）→ read_resource；沒有（新版）→ ReadMcpResourceTool。不看版號
OLD = {"tool": "mcp", "input": {"operation": "read_resource", "server_name": "ev267", "resource_uri": "ev://EVT267-RES"}}
NEW = {"tool": "ReadMcpResourceTool", "input": {"server": "ev267", "uri": "ev://EVT267-RES"}}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda"); msgs = req.get("messages") or []
        if "permission classifier" in json.dumps(req): t = {"text": "allow"}; n = -1
        else: n = CNT[0]; CNT[0] += 1; t = {"text": "STUB-DONE"} if n else OLD if any(x.get("name") == "mcp" for x in req.get("tools") or []) else NEW
        last = msgs[-1].get("content") if msgs else None
        tr = [c for c in last if isinstance(c, dict) and c.get("type") == "tool_result"] if isinstance(last, list) else []
        with open(LOG, "a") as f:
            f.write(json.dumps({"n": n, "reply": t.get("tool") or t.get("text"), "tools": [x.get("name") for x in req.get("tools") or []], "last_tool_result": tr}, ensure_ascii=False) + "\n")
        if "tool" in t: blk = {"type": "tool_use", "id": "toolu_267_%d" % n, "name": t["tool"], "input": t["input"]}; stop = "tool_use"
        else: blk = {"type": "text", "text": t["text"]}; stop = "end_turn"
        if not req.get("stream"):
            return self._json({"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# ---- stdio MCP stub server ----
cat > "$ROOT/tools/srv.py" <<'PY'
import sys, json, threading, time
log = open(sys.argv[1], 'a'); lock = threading.Lock()
def send(o):
    with lock: sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
def late():
    time.sleep(2); send({"jsonrpc": "2.0", "method": "notifications/message", "params": {"level": "warning", "logger": "ev", "data": "EVT267-LATE"}})
for line in sys.stdin:
    log.write(line); log.flush()
    try: m = json.loads(line)
    except Exception: continue
    meth = m.get("method")
    if meth == "initialize":
        send({"jsonrpc": "2.0", "id": m["id"], "result": {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}, "resources": {"subscribe": True}, "logging": {}}, "serverInfo": {"name": "ev267", "version": "1"}}})
    elif meth == "notifications/initialized":
        send({"jsonrpc": "2.0", "method": "notifications/message", "params": {"level": "info", "data": "EVT267-PUSHED"}})
        send({"jsonrpc": "2.0", "method": "notifications/resources/updated", "params": {"uri": "ev://EVT267-RES"}})
    elif meth == "resources/read":
        send({"jsonrpc": "2.0", "id": m["id"], "result": {"contents": [{"uri": "ev://EVT267-RES", "mimeType": "text/plain", "text": "RES267-CONTENT"}]}})
    elif meth == "resources/subscribe":
        send({"jsonrpc": "2.0", "id": m["id"], "result": {}})
        send({"jsonrpc": "2.0", "method": "notifications/resources/updated", "params": {"uri": "ev://EVT267-SUBSCRIBED"}})
        threading.Thread(target=late, daemon=True).start()
    elif "id" in m:
        send({"jsonrpc": "2.0", "id": m["id"], "result": {"tools": [], "resources": []}})
PY

# ---- PTY 驅動（同 SA-203.sh）----
cat > "$ROOT/tools/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty(); ynpos = 0
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
def send(x): os.write(m, x.encode()); out.extend(("\n<<SEND %r>>\n" % x).encode())
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: send(st["send"])
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
    elif "yn" in st:
        pos = ynpos; end = time.time() + st.get("t", 20); hit = False; asked = 0
        while time.time() < end:
            if not pump(0.3): break
            seg = clean(bytes(out[pos:]))
            if re.search(st["until"], seg): hit = True; break
            if re.search(r"Allow this action\?|Do you want to [^\n]*\?", seg):   # v0.12.0：選單；數字鍵即回答，不送 Enter
                pump(0.5); send(st["yn"]); pump(0.2); pos = ynpos = len(out); asked += 1
        ynpos = max(ynpos, len(out)) if hit else ynpos
        out.extend(("\n<<YN answered=%d until %s>>\n" % (asked, "HIT" if hit else "MISS")).encode())
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % p.returncode)
PY

KEY="sa267-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
SP=""; trap '[ -n "$SP" ] && kill $SP 2>/dev/null' EXIT
# D-117（REQ-293 FR-293-13）：專案層的 bypassPermissions 不生效，故專案層不寫 permissions。部署版在專案層設定檔存在時不讀使用者層
# （實測：mcp 被 per-call approval 拒），所以有專案層的情境（1e、1f）以 --permission-mode 旗標免核准，其餘寫在使用者層。
# 以 read_resource 成功（RES267-CONTENT）確認 MCP server 確實啟動，避免「未啟動」誤判為「關閉」。
# newcase <名> <user settings JSON 或空> <project .claude/settings.json JSON 或空>
newcase() { [ -n "$SP" ] && kill $SP 2>/dev/null; C="$ROOT/$1"; mkdir -p "$C/proj" "$SB/SA-267-home/$1/.ommd"
  export HOME="$SB/SA-267-home/$1"
  [ -n "$2" ] && printf '%s\n' "$2" > "$HOME/.ommd/settings.json"
  [ -n "$3" ] && { mkdir -p "$C/proj/.claude"; printf '%s\n' "$3" > "$C/proj/.claude/settings.json"; }
  : > "$C/stub.log"; : > "$C/rx.log"
  jq -nc --arg s "$ROOT/tools/srv.py" --arg l "$C/rx.log" '{mcpServers:{ev267:{type:"stdio",command:"python3",args:["-I",$s,$l]}}}' > "$C/mcp.json"
  timeout 300 python3 -I "$ROOT/tools/stub.py" "$C/port" "$C/stub.log" & SP=$!
  for _ in $(seq 1 25); do [ -s "$C/port" ] && break; sleep 0.2; done
  export OMMD_BASE_URL="http://127.0.0.1:$(cat "$C/port")" OMMD_API_KEY="$KEY"; }
runp() { (cd "$C/proj" && timeout 60 "$BIN" -p "$@" --mcp-config "$C/mcp.json" "read the ev267 resource" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc"); }
runpty() { (cd "$C/proj" && STEPS="$1" timeout 70 python3 -I "$ROOT/tools/pty.py" 50 "$BIN" --mcp-config "$C/mcp.json" | head -c 1000000 > "$C/screen.txt"); }
TR() { jq -r 'select(.n==1) | .last_tool_result[]? | (.content|if type=="string" then . else tostring end)' "$C/stub.log" 2>/dev/null | head -1 | tr '\n' ' ' | cut -c1-200; }
SUB() { grep -c '"resources/subscribe"' "$C/rx.log"; }
EVS() { grep -h 'MCP ev267:' "$C/stderr" "$C/stdout" 2>/dev/null | head -6 | paste -sd'|'; }
OUTEV() { grep -c 'MCP ev267:' "$C/stdout"; }
BYP='"permissions":{"mode":"bypassPermissions"}'
echo "  ROOT=$ROOT；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# ===== 1 AC-261-01：事件訂閱功能可在設定中開啟／關閉 =====
H=$(timeout 30 "$BIN" --help </dev/null 2>&1 | head -400 | grep -i -E 'subscri|mcpEvent' | head -2 | tr -s ' ' | paste -sd'|')
[ -n "$H" ] && ok 1a "--help 有事件訂閱說明：$H" || ng 1a "--help 無事件訂閱（subscri／mcpEvent）說明"

newcase off-default "{$BYP}" ""; runp
echo "  [off-default] rc=$(cat "$C/rc") tool_result=$(TR)｜subscribe=$(SUB)｜事件=$(EVS)"
if [ -z "$(EVS)" ] && [ "$(SUB)" = 0 ] && grep -q RES267-CONTENT <<<"$(TR)"; then ok 1b "未設定（預設）→ 會話無事件、未送 resources/subscribe、read_resource 正常（RES267-CONTENT）"
else ng 1b "未設定（預設）→ 事件=[$(EVS)] subscribe=$(SUB) tool_result=$(TR)"; fi

newcase off-false "{$BYP,\"mcpEventSubscriptions\":false}" ""; runp
echo "  [off-false] rc=$(cat "$C/rc") tool_result=$(TR)｜subscribe=$(SUB)｜事件=$(EVS)"
if [ -z "$(EVS)" ] && [ "$(SUB)" = 0 ] && grep -q RES267-CONTENT <<<"$(TR)"; then ok 1c "使用者設定 mcpEventSubscriptions=false → 會話無事件、未訂閱、工具正常"
else ng 1c "false → 事件=[$(EVS)] subscribe=$(SUB) tool_result=$(TR)"; fi

newcase on-user "{$BYP,\"mcpEventSubscriptions\":true}" ""; runp; ON_USER=$C
echo "  [on-user] rc=$(cat "$C/rc") tool_result=$(TR)｜subscribe=$(SUB)｜stderr 事件：$(grep -h 'MCP ev267:' "$C/stderr" | head -4 | paste -sd'|')｜stdout=$(head -3 "$C/stdout" | paste -sd'|')"
if grep -q 'EVT267-PUSHED' "$C/stderr" && [ "$(SUB)" -ge 1 ]; then ok 1d "使用者設定 ~/.ommd/settings.json mcpEventSubscriptions=true → 事件出現、送出 resources/subscribe（$(SUB) 次）"
else ng 1d "true（使用者層）→ 無事件或未訂閱（subscribe=$(SUB)）"; fi

newcase on-project "" "{\"mcpEventSubscriptions\":true}"; runp --permission-mode bypassPermissions
echo "  [on-project] rc=$(cat "$C/rc") subscribe=$(SUB)｜事件=$(EVS)"
if grep -q 'EVT267-PUSHED' "$C/stderr" && [ "$(SUB)" -ge 1 ]; then ok 1e "專案設定 .claude/settings.json mcpEventSubscriptions=true → 事件出現、已訂閱"
else ng 1e "true（專案層）→ 無事件或未訂閱（subscribe=$(SUB)）"; fi

newcase prio "{\"mcpEventSubscriptions\":true}" "{\"mcpEventSubscriptions\":false}"; runp --permission-mode bypassPermissions
echo "  [prio 專案 false／使用者 true] subscribe=$(SUB)｜事件=$(EVS)"
if [ -z "$(EVS)" ] && [ "$(SUB)" = 0 ] && grep -q RES267-CONTENT <<<"$(TR)"; then ok 1f "專案 false 覆蓋使用者 true → 關閉（層級優先序正確）"
else ng 1f "專案 false＋使用者 true → 仍開啟：事件=[$(EVS)] subscribe=$(SUB)"; fi

# ===== 2 AC-261-02：訂閱後，伺服器推送的事件在會話中可見 =====
C=$ON_USER
E1=$(grep -c 'MCP ev267: \[info\] EVT267-PUSHED' "$C/stderr"); E2=$(grep -c 'MCP ev267: resource updated ev://EVT267-RES' "$C/stderr"); E3=$(grep -c 'EVT267-SUBSCRIBED' "$C/stderr")
if [ "$E1" -ge 1 ] && [ "$E2" -ge 1 ] && [ "$E3" -ge 1 ] && [ "$(OUTEV)" = 0 ] && grep -q STUB-DONE "$C/stdout" && grep -q RES267-CONTENT <<<"$(TR)"; then
  ok 2a "-p：notifications/message、resources/updated（含訂閱後推送）以 'MCP ev267: …' 寫 stderr，stdout 只有回覆（STUB-DONE）、read_resource 結果正常"
else ng 2a "-p：message=$E1 updated=$E2 subscribed=$E3 stdout 事件=$(OUTEV) stdout=$(head -2 "$C/stdout" | paste -sd'|') tool_result=$(TR)"; fi
grep -q 'EVT267-LATE' "$C/stderr" && info 2a "-p 也收到訂閱後 2 秒的延遲事件" || info 2a "-p 未見 EVT267-LATE（-p 回覆後即結束，延遲事件可能在結束後才送，不計）"

START='{"wait":"[>❯] ","t":20},{"sleep":1.5}'
MSG='{"send":"read the ev267 resource"},{"sleep":0.4},{"send":"\r"}'
QUIT='{"sleep":0.5},{"mark":"END"},{"send":"/exit"},{"sleep":0.4},{"send":"\r"},{"sleep":1.5}'
STEPS="[$START,$MSG,{\"yn\":\"1\",\"until\":\"STUB-DONE\",\"t\":25},{\"mark\":\"IDLE\"},{\"wait\":\"EVT267-LATE\",\"t\":8},$QUIT]"
newcase tty-on "{$BYP,\"mcpEventSubscriptions\":true}" ""; runpty "$STEPS"
S=$C/screen.txt; echo "  [tty-on] $(grep -E 'MCP ev267:|STUB-DONE|<<WAIT|<<YN' "$S" | head -8 | tr -s ' ' | paste -sd'|' | cut -c1-600)"
if grep -q 'MCP ev267: \[info\] EVT267-PUSHED' "$S" && grep -q 'MCP ev267: resource updated' "$S" && sed -n '/<<MARK IDLE>>/,$p' "$S" | grep -q 'MCP ev267:.*EVT267-LATE'; then
  ok 2b "互動 PTY：握手事件與訂閱後事件可見；閒置中（回覆結束後、未輸入）伺服器 2 秒後推送的 EVT267-LATE 也即時顯示（不需輪詢）"
else ng 2b "互動 PTY：PUSHED=$(grep -c EVT267-PUSHED "$S") UPD=$(grep -c 'MCP ev267: resource updated' "$S") 閒置後 LATE=$(sed -n '/<<MARK IDLE>>/,$p' "$S" | grep -c EVT267-LATE)"; fi

newcase tty-off "{$BYP}" ""; runpty "[$START,$MSG,{\"yn\":\"1\",\"until\":\"STUB-DONE\",\"t\":25},{\"sleep\":4},$QUIT]"
S=$C/screen.txt
if ! grep -q 'MCP ev267:' "$S" && grep -q 'STUB-DONE' "$S" && [ "$(SUB)" = 0 ]; then ok 2c "互動 PTY 對照（未開啟）：畫面無事件、回覆正常、未訂閱"
else ng 2c "互動 PTY 未開啟：事件=$(grep -c 'MCP ev267:' "$S") STUB-DONE=$(grep -c STUB-DONE "$S") subscribe=$(SUB)"; fi

exit $fail
