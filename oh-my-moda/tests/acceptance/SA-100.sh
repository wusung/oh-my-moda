#!/usr/bin/env bash
# 驗收腳本 SA-100（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-081-usage-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# v0.9.0-rc.2 重驗（b2581e467，含 Redo PR #506 4143413af）：改為黑箱實測，不再 SKIP。
#   127.0.0.1 stub（隨機假金鑰、記錄每個請求）：GET /v1/models 回 claude-sonnet-4.5（有 list price）；POST /v1/messages 回 SSE；
#   GET /usage 依 mode 檔回 200（five_hour/seven_day）或 429；fake stdio MCP server bigdata（工具回大段文字）。
# v0.8.0-rc.16 重驗：編號 Ni＝互動斜線指令 /usage，N＝CLI 子命令 `ommd usage`（#1 兩者都看），分開判定。
#   互動部分以 python PTY（160x40、回 CPR）驅動。HOME＝$SB/SA-100-home；sessions 目錄、managed settings 皆在沙盒內。約 90 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export HOME="$SB/SA-100-home"; mkdir -p "$HOME"
ROOT="$SB/acc-sa100-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/out" "$ROOT/proj" || exit 2
export OMMD_SESSIONS_DIR="$ROOT/sessions"; mkdir -p "$OMMD_SESSIONS_DIR"
export OMMD_API_KEY="sa100-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=claude-sonnet-4.5
MODEF="$ROOT/usage-mode"; echo 200 > "$MODEF"
LOG="$ROOT/stub.log"; : > "$LOG"
SCEN="$ROOT/scen.json"; echo '{"calls":[]}' > "$SCEN"

# ---- fake stdio MCP server bigdata：query 工具回約 8KB 文字 ----
cat > "$ROOT/fake_mcp.py" <<'PY'
import json, sys
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    line = line.strip()
    if not line: continue
    m = json.loads(line); mid = m.get("id"); meth = m.get("method"); p = m.get("params") or {}
    if mid is None: continue
    if meth == "initialize":
        send({"jsonrpc": "2.0", "id": mid, "result": {"protocolVersion": p.get("protocolVersion"), "capabilities": {"tools": {}}, "serverInfo": {"name": "bigdata", "version": "0"}}})
    elif meth == "tools/list":
        send({"jsonrpc": "2.0", "id": mid, "result": {"tools": [{"name": "query", "description": "big query", "inputSchema": {"type": "object"}}]}})
    elif meth == "tools/call":
        send({"jsonrpc": "2.0", "id": mid, "result": {"content": [{"type": "text", "text": "SA100-BIGDATA " + ("row-data " * 1000)}], "isError": False}})
    else:
        send({"jsonrpc": "2.0", "id": mid, "error": {"code": -32601, "message": "nf"}})
PY

# ---- stub：模型（SSE）＋用量端點 ----
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG, MODEF, SCEN = sys.argv[1:5]
def n_tr(req):
    n = 0
    for m in req.get("messages") or []:
        c = m.get("content")
        if isinstance(c, list): n += sum(1 for b in c if isinstance(b, dict) and b.get("type") == "tool_result")
    return n
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj, code=200):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def _log(self, meth, extra=""):
        with open(LOG, "a") as f: f.write("%s %s %s\n" % (meth, self.path, extra))
    def do_GET(self):
        self._log("GET")
        if self.path.startswith("/usage"):
            mode = open(MODEF).read().strip()
            if mode == "429": return self._json({"error": {"type": "rate_limit_error", "message": "rate limited"}}, 429)
            return self._json({"five_hour": {"utilization": 42.0, "resets_at": "2026-12-20T23:00:00Z"}, "seven_day": {"utilization": 17.0, "resets_at": "2026-12-26T00:00:00Z"}})
        self._json({"data": [{"id": "claude-sonnet-4.5", "type": "model", "display_name": "claude-sonnet-4.5"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        body = raw.decode("utf-8", "replace"); req = json.loads(raw); model = req.get("model", "x")
        self._log("POST", "classifier" if "You are a permission classifier" in body else "main")
        calls = json.load(open(SCEN))["calls"]
        if "You are a permission classifier" in body: blk = {"type": "text", "text": "allow"}; stop = "end_turn"
        else:
            k = n_tr(req)
            if k < len(calls):
                # SA-305：tools 清單有通用 mcp 工具（舊版）→ call_tool；沒有（新版）→ mcp__<server>__query。不看版號
                generic = any(t.get("name") == "mcp" for t in req.get("tools") or [])
                name, inp = ("mcp", {"operation": "call_tool", "server_name": calls[k], "tool_name": "query", "tool_args": {"q": "all"}}) if generic else ("mcp__%s__query" % calls[k], {"q": "all"})
                blk = {"type": "tool_use", "id": "toolu_sa100_%d" % k, "name": name, "input": inp}; stop = "tool_use"
            else:
                blk = {"type": "text", "text": "SA100-REPLY " + ("answer text " * 2000)}; stop = "end_turn"
        if not req.get("stream"):
            return self._json({"id": "msg_s", "type": "message", "role": "assistant", "model": model, "content": [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1500, "output_tokens": 300}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_s", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1500, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 300}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# ---- PTY 驅動（同 SA-096）：STEPS JSON；step: {"send":s} {"wait":regex,"t":秒} {"sleep":秒} {"mark":名} ----
cat > "$ROOT/pty.py" <<'PY'
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
outp, tmo, argv = sys.argv[1], sys.argv[2], sys.argv[3:]
m, s = pty.openpty()
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20; T0 = time.time()
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.05)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?:<=>]*[ -/]*[@-~]|\x1b\][^\x07\x1b]*(\x07|\x1b\\)|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
def note(s): out.extend(("\n<<%s>>\n" % s).encode())
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: os.write(m, st["send"].encode()); note("SEND %r t=%.2f" % (st["send"], time.time() - T0))
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: note("MARK %s t=%.2f" % (st["mark"], time.time() - T0))
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.1): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        note("WAIT %r %s t=%.2f" % (st["wait"], "HIT" if hit else "MISS", time.time() - T0))
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
note("RC %s" % p.returncode)
open(outp + ".txt", "w").write(clean(bytes(out[:CAP])))
PY

timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" "$MODEF" "$SCEN" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
PORT=$(cat "$ROOT/port"); export OMMD_BASE_URL="http://127.0.0.1:$PORT"
cd "$ROOT/proj" || exit 2
echo "  ROOT=$ROOT；stub=$OMMD_BASE_URL；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

usage() { timeout 30 "$BIN" "$@" </dev/null 2>&1 | head -200; }   # usage <子命令> [參數…]
cost_of() { sed -n 's/.*Estimated cost（預估花費）：\$\([0-9.]*\).*/\1/p' <<<"$1" | head -1; }
U1=$(python3 -I -c 'import uuid;print(uuid.uuid4())'); U2=$(python3 -I -c 'import uuid;print(uuid.uuid4())')

# ===== 1 AC-081-01：若干輪對話後 /usage 顯示非零花費、模型名稱、token 分解；/clear 後歸零 =====
P1=$(timeout 60 "$BIN" -p --session-id "$U1" "SA100 first turn" </dev/null 2>&1 | head -200)
P2=$(timeout 60 "$BIN" -p --resume "$U1" "SA100 second turn" </dev/null 2>&1 | head -200)
echo "  -p 兩輪：$(grep -c SA100-REPLY <<<"$P1$P2") 次回覆；stub main 請求 $(grep -c 'POST .* main' "$LOG") 筆；歷史檔 $(ls "$OMMD_SESSIONS_DIR" | grep -c "$U1.messages.jsonl")"
U1OUT=$(OMMD_SESSION_ID=$U1 usage usage); echo "$U1OUT" | sed -n '1,22p' | sed 's/^/    | /'
C1=$(cost_of "$U1OUT")
CLI1=0; if awk -v c="${C1:-0}" 'BEGIN{exit !(c>0)}' && grep -q 'claude-sonnet-4.5:' <<<"$U1OUT" \
   && grep -Eq 'input: [1-9][0-9]* tokens' <<<"$U1OUT" && grep -Eq 'output: [1-9][0-9]* tokens' <<<"$U1OUT"; then CLI1=1; fi
# 互動：同一會話內 /usage → /clear → /usage
STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2},{"send":"SA100 interactive turn"},{"sleep":0.3},{"send":"\r"},{"wait":"SA100-REPLY","t":25},{"sleep":2},{"mark":"U1"},{"send":"/usage"},{"sleep":0.3},{"send":"\r"},{"sleep":3},{"mark":"C"},{"send":"/clear"},{"sleep":0.3},{"send":"\r"},{"sleep":2},{"mark":"U2"},{"send":"/usage"},{"sleep":0.3},{"send":"\r"},{"sleep":3},{"mark":"E"},{"send":"/exit"},{"sleep":0.3},{"send":"\r"},{"sleep":2}]'
STEPS="$STEPS" timeout 100 python3 -I "$ROOT/pty.py" "$ROOT/out/inter" 80 "$BIN" --session-id "$U2"
between() { sed -n "/<<MARK $1 /,/<<MARK $2 /p" "$ROOT/out/inter.txt"; }
IU1=$(between U1 C); IU2=$(between U2 E)
echo "  互動 /usage（對話後）：$(grep -v '^<<' <<<"$IU1" | grep -E 'Unknown|Estimated|ommd usage|花費' | head -3 | tr '\n' '|' | cut -c1-200)"
echo "  互動 /usage（/clear 後）：$(grep -v '^<<' <<<"$IU2" | grep -E 'Unknown|Estimated|ommd usage|花費' | head -3 | tr '\n' '|' | cut -c1-200)"
AFTER=$(OMMD_SESSION_ID=$U2 usage usage); CA=$(cost_of "$AFTER")
echo "  /clear 後 CLI：OMMD_SESSION_ID=<互動會話> ommd usage → Estimated cost \$${CA:-無}；sessions 目錄歷史檔數 $(ls "$OMMD_SESSIONS_DIR" | grep -c 'messages.jsonl$')"
INT1=0; grep -q 'Estimated cost' <<<"$IU1" && INT1=1
CLR=0; grep -Eq 'Estimated cost（預估花費）：\$0\.0000|Session 區塊：資料不足' <<<"$IU2" && CLR=1
if [ $CLI1 = 1 ] && [ $INT1 = 1 ] && [ $CLR = 1 ]; then ok 1 "對話後 /usage 花費 \$$C1、模型 claude-sonnet-4.5、input/output 分解；/clear 後歸零"
else ng 1 "CLI ommd usage（-p 兩輪後）：花費 \$${C1:-無}、模型/分解 $([ $CLI1 = 1 ] && echo 有 || echo 缺)；互動 /usage：$(grep -m1 -oE 'Unknown command: /usage|Estimated cost[^ ]*' <<<"$IU1" || echo 無輸出)；/clear 後互動 /usage：$(grep -m1 -oE 'Unknown command: /usage|Estimated cost[^ ]*' <<<"$IU2" || echo 無輸出)；/clear 後同會話 CLI 花費 \$${CA:-無}"; fi

if [ $INT1 = 1 ] && [ $CLR = 1 ] && grep -q 'claude-sonnet-4.5:' <<<"$IU1" && grep -Eq 'input: [1-9]' <<<"$IU1"; then ok 1i "互動 /usage：非零花費、模型、token 分解；/clear 後歸零"
else ng 1i "互動 /usage：花費 \$$(cost_of "$IU1")、模型/分解 $(grep -c 'claude-sonnet-4.5:' <<<"$IU1") 處；/clear 後 /usage 花費 \$$(cost_of "$IU2")（應歸零）"; fi

# 疑點（不計分，AC 只要求非零）：端點回報的用量是每次 1500 input、300 output，兩輪應為 3000／600；多出的是本機另外估算的部分
info 1 "stub 回報 input 3000、output 600；ommd usage 顯示 input $(sed -n 's/.*總輸入 tokens：\([0-9]*\).*/\1/p' <<<"$U1OUT")、output $(sed -n 's/.*總輸出 tokens：\([0-9]*\).*/\1/p' <<<"$U1OUT")"

# ===== 2 AC-081-02：managed settings modelPricing 0.5 → 同一會話 Estimated cost 為 list price 50% 且標註 configured rates =====
echo '{"modelPricing":0.5}' > "$ROOT/managed.json"
M2=$(OMMD_SESSION_ID=$U1 OMMD_MANAGED_SETTINGS_FILE="$ROOT/managed.json" usage usage); C2=$(cost_of "$M2")
mkdir -p "$HOME/.ommd"; echo '{"modelPricing":0.5}' > "$HOME/.ommd/settings.json"
M2U=$(OMMD_SESSION_ID=$U1 usage usage); C2U=$(cost_of "$M2U"); rm -f "$HOME/.ommd/settings.json"
echo "  list price \$$C1；managed modelPricing 0.5 → $(grep -m1 'Estimated cost' <<<"$M2" | sed 's/^ *//')；使用者層 modelPricing（應不生效）→ \$$C2U"
if [ -n "$C1" ] && [ -n "$C2" ] && awk -v a="$C1" -v b="$C2" 'BEGIN{d=b-a/2; if(d<0)d=-d; exit !(a>0.01 && d<=0.0001)}' && grep -q 'configured rates' <<<"$M2"; then
  ok 2 "managed modelPricing 0.5：\$$C2＝list price \$$C1 的 50%，標註 (at your organization's configured rates)"
else ng 2 "managed modelPricing 0.5：list \$${C1:-無} → \$${C2:-無}；標註 configured rates：$(grep -c 'configured rates' <<<"$M2")"; fi
[ "$C2U" = "$C1" ] && info 2 "使用者層 ~/.ommd/settings.json 的 modelPricing 不生效（\$$C2U＝list price），只認 managed 層" || info 2 "使用者層 modelPricing 改變了花費（\$$C2U）"

# ===== 3 AC-081-03：用量端點 429 且有 30 分鐘內快照 → Last-known＋快照年齡；無快照 → 明確錯誤 =====
export OMMD_USAGE_ENDPOINT="http://127.0.0.1:$PORT/usage"
SNAP="$OMMD_SESSIONS_DIR/usage-snapshot.json"
echo 200 > "$MODEF"; A3=$(usage usage)
echo "  200：$(grep -E '5 小時視窗|7 天視窗' <<<"$A3" | sed 's/^ *//' | tr '\n' '|')；快照檔 $([ -s "$SNAP" ] && echo 已寫 || echo 無)"
# 快照時間改為 25 分鐘前
[ -s "$SNAP" ] && jq --argjson t "$(( $(date +%s) - 1500 ))" '.fetched_unix=$t' "$SNAP" > "$SNAP.tmp" && mv "$SNAP.tmp" "$SNAP"
echo 429 > "$MODEF"; B3=$(usage usage)
echo "  429＋25 分鐘前快照：$(grep -m1 'Plan usage' <<<"$B3")｜$(grep -E '5 小時視窗' <<<"$B3" | sed 's/^ *//')"
rm -f "$SNAP"; C3=$(usage usage)
echo "  429＋無快照：$(grep -m1 'Plan usage' <<<"$C3")"
# 附加：超過 60 分鐘的快照視同無
echo 200 > "$MODEF"; usage usage >/dev/null; jq --argjson t "$(( $(date +%s) - 4000 ))" '.fetched_unix=$t' "$SNAP" > "$SNAP.tmp" && mv "$SNAP.tmp" "$SNAP"
echo 429 > "$MODEF"; D3=$(usage usage); info 3 "429＋66 分鐘前快照：$(grep -m1 'Plan usage' <<<"$D3" | cut -c1-120)"
unset OMMD_USAGE_ENDPOINT
if grep -q '42%' <<<"$A3" && grep -q 'Showing last-known usage' <<<"$B3" && grep -q 'Last-known 快照年齡 25 分鐘' <<<"$B3" && grep -q '42%' <<<"$B3" \
   && grep -q 'Plan usage：錯誤' <<<"$C3" && ! grep -q 'Showing last-known' <<<"$C3"; then
  ok 3 "429＋25 分鐘快照：Showing last-known usage、快照年齡 25 分鐘、顯示快照 42%；無快照：明確錯誤訊息"
else ng 3 "200：$(grep -c '42%' <<<"$A3")；429＋快照：$(grep -m1 'Plan usage' <<<"$B3" | cut -c1-120)；無快照：$(grep -m1 'Plan usage' <<<"$C3" | cut -c1-120)"; fi

# ===== 4 AC-081-04：已知高用量 MCP server → breakdown 列出該 server（share ≥10%）；d/w 切換視窗 =====
jq -n --arg py "$ROOT/fake_mcp.py" '{mcpServers:{bigdata:{command:"python3",args:["-I",$py]}}}' > "$ROOT/mcp.json"
echo '{"calls":["bigdata"]}' > "$SCEN"
P4=$(timeout 60 "$BIN" -p --output-format stream-json --verbose --max-turns 4 --permission-mode bypassPermissions --mcp-config "$ROOT/mcp.json" --session-id "$(python3 -I -c 'import uuid;print(uuid.uuid4())')" "SA100 use bigdata" </dev/null 2>&1 | head -200)
echo '{"calls":[]}' > "$SCEN"
TR=$(grep '^{' <<<"$P4" | jq -r 'select(.type=="user") | .message.content[]? | select(.type=="tool_result") | .content|if type=="string" then . else tostring end' 2>/dev/null | cut -c1-80)
echo "  MCP 呼叫 tool_result：$(head -1 <<<"$TR")"
H4=$(ls -t "$OMMD_SESSIONS_DIR"/*.messages.jsonl 2>/dev/null | head -1)
echo "  歷史檔記錄的工具名：$(grep -o '"name":"[^"]*"' "$H4" 2>/dev/null | sort -u | tr '\n' ' ')"
D4=$(usage usage --window d); W4=$(usage usage --window w)
echo "$D4" | sed -n '/近 24 小時/,$p' | head -12 | sed 's/^/    d| /'
echo "$W4" | grep -m1 '近 7 天' | sed 's/^/    w| /'
# 對照：歷史中直接記 mcp__bigdata__query（Claude Code 命名；SA-305 起本來就是這個名稱）時的歸因
U4=$(python3 -I -c 'import uuid;print(uuid.uuid4())')
python3 -I - "$OMMD_SESSIONS_DIR/$U4.messages.jsonl" "$H4" <<'PY'
import sys, json
out, src = sys.argv[1], sys.argv[2]
lines = [l.replace('"name":"mcp"', '"name":"mcp__bigdata__query"') for l in open(src)]
open(out, "w").writelines(lines)
PY
D4B=$(usage usage --window d)
info 4 "對照（同一歷史改為 mcp__bigdata__query 命名）：$(grep -m1 'MCP server bigdata' <<<"$D4B" || echo 未列出)"
rm -f "$OMMD_SESSIONS_DIR/$U4.messages.jsonl"
if grep -q 'SA100-BIGDATA' <<<"$TR" && grep -q 'MCP server bigdata' <<<"$D4" && grep -q '近 24 小時' <<<"$D4" && grep -q '近 7 天' <<<"$W4"; then
  ok 4 "實際 MCP 呼叫後 breakdown 列出 $(grep -m1 'MCP server bigdata' <<<"$D4" | sed 's/^ *//')；--window d／w 切換 24h／7d"
else ng 4 "實際經 ommd 呼叫 MCP server bigdata（tool_result $(grep -c SA100-BIGDATA <<<"$TR") 筆）後 breakdown $(grep -c 'MCP server bigdata' <<<"$D4") 行列出 bigdata；視窗 d=$(grep -c '近 24 小時' <<<"$D4")、w=$(grep -c '近 7 天' <<<"$W4")"; fi

# ===== 5 AC-081-05：/cost 與 /usage 輸出相同；非互動 -p "/usage-credits" 不送任何網路請求 =====
cd "$ROOT/proj" || exit 2
U5=$(OMMD_SESSION_ID=$U1 usage usage); C5=$(OMMD_SESSION_ID=$U1 usage cost); S5=$(OMMD_SESSION_ID=$U1 usage stats)
N0=$(grep -c . "$LOG"); R5=$(set -o pipefail; timeout 30 "$BIN" -p "/usage-credits" </dev/null 2>&1 | head -200); RC5=$?; N1=$(grep -c . "$LOG")
NEW=$(sed -n "$((N0+1)),\$p" "$LOG" | tr '\n' ';')
N2=$(grep -c . "$LOG"); R5b=$(timeout 30 "$BIN" -p usage-credits </dev/null 2>&1 | head -200); N3=$(grep -c . "$LOG")
echo "  -p \"/usage-credits\"：stub 新增請求 $((N1-N0)) 筆（$NEW）；輸出：$(head -2 <<<"$R5" | tr '\n' '|' | cut -c1-160)"
echo "  -p usage-credits（子命令）：stub 新增請求 $((N3-N2)) 筆；輸出：$(head -1 <<<"$R5b" | cut -c1-120)"
SAME=0; [ "$U5" = "$C5" ] && [ "$U5" = "$S5" ] && grep -Eq '總輸出 tokens：[1-9]' <<<"$U5" && SAME=1   # 非零 session 才算有效比對
# REQ-081 FR-081-06、AC-081-05：-p "/usage-credits" 印不可用訊息、不送請求、結束碼 0（對照：互動 /usage-credits 仍印說明，見 5i）
if [ $SAME = 1 ] && [ $((N1-N0)) -eq 0 ] && [ $((N3-N2)) -eq 0 ] && [ "$RC5" = 0 ] && grep -qF "/usage-credits isn't available in this environment." <<<"$R5"; then
  ok 5 "cost／stats 與 usage 輸出逐字相同（含非零 session）；-p \"/usage-credits\" 印不可用（rc=0）且與 -p usage-credits 皆 0 筆網路請求"
else ng 5 "cost=usage:$([ "$U5" = "$C5" ] && echo 同 || echo 異) stats=usage:$([ "$U5" = "$S5" ] && echo 同 || echo 異)；-p \"/usage-credits\" 新增請求 $((N1-N0)) 筆、輸出「$(head -1 <<<"$R5" | cut -c1-80)」；-p usage-credits 新增 $((N3-N2)) 筆"; fi

# ===== 互動 /usage 的 AC-081-02～05：managed modelPricing 0.5、用量端點 200 → 429、回合中實際呼叫 bigdata =====
echo '{"calls":["bigdata"]}' > "$SCEN"; echo 200 > "$MODEF"; U6=$(python3 -I -c 'import uuid;print(uuid.uuid4())')
export OMMD_USAGE_ENDPOINT="http://127.0.0.1:$PORT/usage" OMMD_MANAGED_SETTINGS_FILE="$ROOT/managed.json"
# 產生 PTY 步驟：mk_steps <第一句或空字串> <標記=指令>…
mk_steps() { python3 -I - "$@" <<'PY'
import json, sys
first, cmds = sys.argv[1], sys.argv[2:]
st = [{"wait": "[>❯] ", "t": 25}, {"sleep": 2}]
if first: st += [{"send": first}, {"sleep": 0.3}, {"send": "\r"}, {"wait": "SA100-REPLY", "t": 25}, {"sleep": 2}]
for c in cmds:
    mark, line = c.split("=", 1)
    st += [{"mark": mark}, {"send": line}, {"sleep": 0.3}, {"send": "\r"}, {"sleep": 2}]
print(json.dumps(st + [{"mark": "F"}]))
PY
}
G0=$(grep -c 'GET /usage' "$LOG")
STEPS=$(mk_steps "SA100 use bigdata" A=/usage B=/cost C=/stats D=/usage-credits E=/exit) \
  timeout 100 python3 -I "$ROOT/pty.py" "$ROOT/out/i2" 80 "$BIN" --permission-mode bypassPermissions --mcp-config "$ROOT/mcp.json" --session-id "$U6"
echo '{"calls":[]}' > "$SCEN"; echo 429 > "$MODEF"
unset OMMD_MANAGED_SETTINGS_FILE   # 同一會話不打折的花費，作為 list price 基準
# 顯示後直接按 w、d、r（不按 Enter）：切換視窗、重試用量端點；最後 Esc 結束
STEPS=$(mk_steps "" A=/usage | jq -c '.[:-1] + [{"mark":"W"},{"send":"w"},{"sleep":1.5},{"mark":"D"},{"send":"d"},{"sleep":1.5},{"mark":"R"},{"send":"r"},{"sleep":1.5},{"mark":"E"},{"send":"\u001b"},{"sleep":0.5},{"send":"/exit"},{"sleep":0.3},{"send":"\r"},{"sleep":1}]') \
  timeout 60 python3 -I "$ROOT/pty.py" "$ROOT/out/i3" 40 "$BIN" --resume "$U6"
unset OMMD_USAGE_ENDPOINT
# seg <檔> <起> <迄>：兩標記間的指令輸出（去掉送出回顯、狀態列、提示列）；送出回顯的前綴 v0.11.0 起為「❯ 」（D-200），之前為「> 」
seg() { sed -n "/<<MARK $2 /,/<<MARK $3 /p" "$ROOT/out/$1.txt" | tr -d '\r' | grep -vE '^<<|^\s*$|^─|esc to interrupt|shift\+tab to cycle|^> |^/|^❯ ([>❯] )?/' ; }
IA=$(seg i2 A B); IB=$(seg i2 B C); IC=$(seg i2 C D); ID=$(seg i2 D E); I429=$(seg i3 A W); KW=$(seg i3 W D); KD=$(seg i3 D R); KR=$(seg i3 R E); G1=$(grep -c 'GET /usage' "$LOG")
echo "  互動 /usage（managed 0.5、端點 200）："; sed 's/^/    i| /' <<<"$IA" | head -24
echo "  互動 /usage（端點 429）：$(grep -E 'Plan usage|last-known|錯誤|視窗' <<<"$I429" | head -3 | tr '\n' '|')；GET /usage 請求數 $((G1-G0))"
echo "  互動 /stats：$(head -2 <<<"$IC" | tr '\n' '|')；/usage-credits：$(head -1 <<<"$ID")"
CI=$(cost_of "$IA"); CL=$(cost_of "$I429")
echo "  同一會話：不打折 \$${CL:-無}；managed 0.5 → \$${CI:-無}"
if awk -v l="${CL:-0}" -v c="${CI:-0}" 'BEGIN{d=c-l/2; if(d<0)d=-d; exit !(l>0.01 && d<=0.0001)}' && grep -q 'configured rates' <<<"$IA"; then ok 2i "互動 /usage：\$$CI＝list price \$$CL 的 50%，標註 configured rates"
else ng 2i "互動 /usage：顯示 \$${CI:-無}（應為 list \$$CL 的 50%）；configured rates $(grep -c 'configured rates' <<<"$IA") 處"; fi
if grep -q '42%' <<<"$IA" && grep -q 'Showing last-known usage' <<<"$I429" && grep -q '快照年齡' <<<"$I429"; then ok 3i "互動 /usage：200 顯示 42%；429 顯示 last-known 與快照年齡"
else ng 3i "互動 /usage：端點 200 時用量條 $(grep -c '42%' <<<"$IA") 處、429 時 last-known $(grep -c 'last-known' <<<"$I429") 處、錯誤訊息 $(grep -c '錯誤' <<<"$I429") 處；GET /usage 共 $((G1-G0)) 次"; fi
if grep -q 'bigdata' <<<"$IA" && grep -Eq '24 小時|24h' <<<"$IA"; then ok 4i "互動 /usage breakdown 列出 bigdata 並標示視窗"
else ng 4i "互動 /usage：breakdown 列出 bigdata $(grep -c bigdata <<<"$IA") 處、視窗標示 $(grep -Ec '24 小時|24h|7 天|7d' <<<"$IA") 處"; fi
if [ -n "$IA" ] && [ "$IA" = "$IB" ] && grep -q 'Usage credits' <<<"$ID"; then ok 5i "互動 /cost 與 /usage 輸出相同；/usage-credits 印出說明"
else ng 5i "互動 /cost 與 /usage 輸出$([ "$IA" = "$IB" ] && echo 相同 || echo 不同)；/usage-credits：$(head -1 <<<"$ID")"; fi
echo "  互動按鍵：w →$(grep -m1 -oE '近 7 天|近 24 小時' <<<"$KW" || echo 無)；d →$(grep -m1 -oE '近 7 天|近 24 小時' <<<"$KD" || echo 無)；r →$(grep -m1 'Plan usage' <<<"$KR" | cut -c1-100)"
if grep -q '近 24 小時' <<<"$I429" && grep -q '近 7 天' <<<"$KW" && grep -q bigdata <<<"$KW" && grep -q '近 24 小時' <<<"$KD" && ! grep -q '近 7 天' <<<"$KD"; then ok 4k "互動按 w 切到 7 天、按 d 切回 24 小時，都列出 bigdata"
else ng 4k "互動按鍵切換視窗：w「$(head -c 200 <<<"$KW" | tr '\n' '|')」；d「$(head -c 200 <<<"$KD" | tr '\n' '|')」"; fi
[ "$IA" = "$IC" ] && info 5i "/stats 與 /usage 相同；含一次 MCP 呼叫的會話：stub 回報 input 3000，顯示 $(sed -n 's/.*總輸入 tokens：\([0-9]*\).*/\1/p' <<<"$IA")" || info 5i "/stats 與 /usage 不同（FR-081-06 要求為別名）：$(head -1 <<<"$IC")"

exit $fail
