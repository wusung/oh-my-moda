#!/usr/bin/env bash
# 驗收腳本 D-081（缺陷：用量 token 以本機估算、不用端點 usage）。REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-081-usage-command.md（AC-081-01～05）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱驗法：
#   127.0.0.1 stub（隨機假金鑰、記錄每個請求）：POST /v1/messages 回 usage＝USAGEF 檔的「input output」（每次請求）；
#   GET /usage 依 MODEF 回 200（five_hour 42%）或 429；假 stdio MCP server bigdata（工具回約 8KB 文字）。
#   D1 端點 output 總和必須與 ommd usage 總輸出相等（PM 2026-12-24 裁決：輸出須一致）。
#   D2 端點 input 分兩次設 1500／2500（每次 2 輪）：「顯示輸入 − 端點 input 總和」兩次必須相同（估算部分不隨端點變動；D-279 的多出估算不算 FAIL）。
#   互動項 1i 2i 3i 4i 4k 5i：同次執行 tests/acceptance/SA-100.sh 的 PTY 互動段，逐項轉列其 PASS／FAIL。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾
export HOME="$SB/D-081-home"; mkdir -p "$HOME"
ROOT="$SB/acc-d081-$(date +%H%M%S)-$$"; mkdir -p "$ROOT/proj" || exit 2
export OMMD_SESSIONS_DIR="$ROOT/sessions"; mkdir -p "$OMMD_SESSIONS_DIR"
export OMMD_API_KEY="d081-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=claude-sonnet-4.5
MODEF="$ROOT/usage-mode"; echo 200 > "$MODEF"
USAGEF="$ROOT/endpoint-usage"; echo "1500 300" > "$USAGEF"
LOG="$ROOT/stub.log"; : > "$LOG"
SCEN="$ROOT/scen.json"; echo '{"calls":[]}' > "$SCEN"

# ---- fake stdio MCP server bigdata ----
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

# ---- stub：模型（JSON／SSE，usage 讀 USAGEF）＋用量端點（MODEF） ----
cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG, MODEF, SCEN, USAGEF = sys.argv[1:6]
def n_tr(req):
    n = 0
    for m in req.get("messages") or []:
        c = m.get("content")
        if isinstance(c, list): n += sum(1 for b in c if isinstance(b, dict) and b.get("type") == "tool_result")
    return n
def usage_now():
    a = open(USAGEF).read().split()
    return int(a[0]), int(a[1])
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
        inp, outp = usage_now()
        if "You are a permission classifier" in body: blk = {"type": "text", "text": "allow"}; stop = "end_turn"
        else:
            k = n_tr(req)
            if k < len(calls):
                generic = any(t.get("name") == "mcp" for t in req.get("tools") or [])
                name, inpt = ("mcp", {"operation": "call_tool", "server_name": calls[k], "tool_name": "query", "tool_args": {"q": "all"}}) if generic else ("mcp__%s__query" % calls[k], {"q": "all"})
                blk = {"type": "tool_use", "id": "toolu_d081_%d" % k, "name": name, "input": inpt}; stop = "tool_use"
            else:
                blk = {"type": "text", "text": "D081-REPLY " + ("answer text " * 2000)}; stop = "end_turn"
        if not req.get("stream"):
            return self._json({"id": "msg_d", "type": "message", "role": "assistant", "model": model, "content": [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": inp, "output_tokens": outp}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_d", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": inp, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": outp}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

timeout 900 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" "$MODEF" "$SCEN" "$USAGEF" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
PORT=$(cat "$ROOT/port"); export OMMD_BASE_URL="http://127.0.0.1:$PORT"
export OMMD_USAGE_ENDPOINT="http://127.0.0.1:$PORT/usage"
cd "$ROOT/proj" || exit 2
echo "  ROOT=$ROOT；stub=$OMMD_BASE_URL；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)"

usage() { timeout 30 "$BIN" "$@" </dev/null 2>&1 | head -200; }   # usage usage [--window d|w]＝ommd usage …
cost_of() { sed -n 's/.*Estimated cost（預估花費）：\$\([0-9.]*\).*/\1/p' <<<"$1" | head -1; }
uuid() { python3 -I -c 'import uuid;print(uuid.uuid4())'; }
tin()  { sed -n 's/.*總輸入 tokens：\([0-9]*\).*/\1/p' <<<"$1" | head -1; }
tout() { sed -n 's/.*總輸出 tokens：\([0-9]*\).*/\1/p' <<<"$1" | head -1; }
turns() { timeout 60 "$BIN" -p --session-id "$1" "D81 first turn" </dev/null >/dev/null 2>&1; timeout 60 "$BIN" -p --resume "$1" "D81 second turn" </dev/null >/dev/null 2>&1; }

# ===== D1／D2（缺陷 D-081）：端點 input 1500 與 2500，每次 2 輪、output 300 =====
UA=$(uuid); echo "1500 300" > "$USAGEF"; turns "$UA"; OA=$(OMMD_SESSION_ID=$UA usage usage)
UB=$(uuid); echo "2500 300" > "$USAGEF"; turns "$UB"; OB=$(OMMD_SESSION_ID=$UB usage usage)
echo "1500 300" > "$USAGEF"
IA=$(tin "$OA"); OUTA=$(tout "$OA"); IB=$(tin "$OB"); OUTB=$(tout "$OB")
EA=$(( ${IA:-0} - 3000 )); EB=$(( ${IB:-0} - 5000 ))
echo "  run A（端點 input 1500、output 300／次）：顯示 input ${IA:-無}、output ${OUTA:-無}；run B（2500）：顯示 input ${IB:-無}、output ${OUTB:-無}"
echo "  估算部分（顯示 − 端點）：A=$EA、B=$EB"
echo "  -- 總量 $(sed -n '/總輸入/p' <<<"$OA" | head -1)"
if [ "${OUTA:-x}" = 600 ] && [ "${OUTB:-x}" = 600 ]; then ok D1 "ommd usage 總輸出 600＝端點 output 總和（2 輪×300）；兩次執行一致"
else ng D1 "總輸出應為 600：run A=${OUTA:-無}、run B=${OUTB:-無}"; fi
if [ -n "${IA:-}" ] && [ -n "${IB:-}" ] && [ "$EA" -ge 0 ] && [ "$EA" = "$EB" ]; then ok D2 "顯示輸入 − 端點 input 總和＝$EA（A）＝$EB（B），估算部分與端點數值無關（D-279 另案，不算 FAIL）"
else ng D2 "顯示輸入 − 端點：A=$EA、B=$EB（應相等且 ≥0）；顯示輸入 A=${IA:-無}、B=${IB:-無}"; fi

# ===== AC-081-01（子命令）：若干輪對話後 usage 顯示非零花費、模型名稱、token 分解 =====
U1OUT=$(OMMD_SESSION_ID=$UA usage usage); C1=$(cost_of "$U1OUT")
if awk -v c="${C1:-0}" 'BEGIN{exit !(c>0)}' && grep -q 'claude-sonnet-4.5:' <<<"$U1OUT" \
   && grep -Eq 'input: [1-9][0-9]* tokens' <<<"$U1OUT" && grep -Eq 'output: [1-9][0-9]* tokens' <<<"$U1OUT"; then
  ok 1 "-p 兩輪後 ommd usage：Estimated cost \$$C1、模型 claude-sonnet-4.5、input／output 分解皆非零（/clear 歸零見 1i）"
else ng 1 "-p 兩輪後 ommd usage：花費 \$${C1:-無}、模型/分解：$(grep -c 'claude-sonnet-4.5:' <<<"$U1OUT")；輸出前 6 行：$(head -6 <<<"$U1OUT" | tr '\n' '|')"; fi

# ===== AC-081-02（子命令）：managed modelPricing 0.5 → 同一會話花費為 list price 50%，標註 configured rates =====
echo '{"modelPricing":0.5}' > "$ROOT/managed.json"
M2=$(OMMD_SESSION_ID=$UA OMMD_MANAGED_SETTINGS_FILE="$ROOT/managed.json" usage usage); C2=$(cost_of "$M2")
echo "  list price \$${C1:-無}；managed modelPricing 0.5 → \$${C2:-無}；標註：$(grep -c 'configured rates' <<<"$M2") 處"
if [ -n "${C1:-}" ] && [ -n "${C2:-}" ] && awk -v a="$C1" -v b="$C2" 'BEGIN{d=b-a/2; if(d<0)d=-d; exit !(a>0.01 && d<=0.0001)}' && grep -q 'configured rates' <<<"$M2"; then
  ok 2 "managed modelPricing 0.5：\$$C2＝list price \$$C1 的 50%，標註 configured rates"
else ng 2 "managed modelPricing 0.5：list \$${C1:-無} → \$${C2:-無}；configured rates $(grep -c 'configured rates' <<<"$M2") 處"; fi

# ===== AC-081-03（子命令）：端點 429＋30 分鐘內快照 → Last-known＋快照年齡；無快照 → 明確錯誤 =====
SNAP="$OMMD_SESSIONS_DIR/usage-snapshot.json"
echo 200 > "$MODEF"; A3=$(usage usage)
[ -s "$SNAP" ] && jq --argjson t "$(( $(date +%s) - 1500 ))" '.fetched_unix=$t' "$SNAP" > "$SNAP.tmp" && mv "$SNAP.tmp" "$SNAP"
echo 429 > "$MODEF"; B3=$(usage usage)
rm -f "$SNAP"; C3=$(usage usage)
echo 200 > "$MODEF"
echo "  200：$(grep -c '42%' <<<"$A3") 處 42%；429＋25 分鐘快照：$(grep -m1 'Plan usage' <<<"$B3" | cut -c1-110)；429＋無快照：$(grep -m1 'Plan usage' <<<"$C3" | cut -c1-110)"
if grep -q '42%' <<<"$A3" && grep -q 'Showing last-known usage' <<<"$B3" && grep -q '快照年齡 25 分鐘' <<<"$B3" && grep -q '42%' <<<"$B3" \
   && grep -q 'Plan usage：錯誤' <<<"$C3" && ! grep -q 'Showing last-known' <<<"$C3"; then
  ok 3 "429＋25 分鐘快照：Showing last-known usage、快照年齡 25 分鐘、顯示 42%；無快照：明確錯誤訊息"
else ng 3 "200 的 42% 處數 $(grep -c '42%' <<<"$A3")；429＋快照：$(grep -m1 'Plan usage' <<<"$B3" | cut -c1-110)；無快照：$(grep -m1 'Plan usage' <<<"$C3" | cut -c1-110)"; fi

# ===== AC-081-04（子命令）：實際呼叫 MCP server bigdata 後 breakdown 列出該 server（share ≥10%）；--window d／w 切換 =====
jq -n --arg py "$ROOT/fake_mcp.py" '{mcpServers:{bigdata:{command:"python3",args:["-I",$py]}}}' > "$ROOT/mcp.json"
echo '{"calls":["bigdata"]}' > "$SCEN"; U4=$(uuid)
timeout 90 "$BIN" -p --max-turns 4 --permission-mode bypassPermissions --mcp-config "$ROOT/mcp.json" --session-id "$U4" "D81 use bigdata" </dev/null >"$ROOT/out4.txt" 2>&1
echo '{"calls":[]}' > "$SCEN"
H4="$OMMD_SESSIONS_DIR/$U4.messages.jsonl"
GOT4=$(grep -c 'SA100-BIGDATA' "$H4" 2>/dev/null || echo 0)
D4=$(usage usage --window d); W4=$(usage usage --window w)
PCT4=$(sed -n 's/.*MCP server bigdata[^(]*(\([0-9]*\)% share).*/\1/p' <<<"$D4" | head -1)
echo "  歷史含 bigdata 工具結果行數 $GOT4；--window d：$(grep -m1 'MCP server bigdata' <<<"$D4" | sed 's/^ *//')；視窗標示：$(grep -oE '近 24 小時|近 7 天' <<<"$D4" | head -1)／$(grep -oE '近 24 小時|近 7 天' <<<"$W4" | head -1)"
if [ "${GOT4:-0}" -ge 1 ] && [ -n "${PCT4:-}" ] && [ "$PCT4" -ge 10 ] && grep -q '近 24 小時' <<<"$D4" && grep -q '近 7 天' <<<"$W4"; then
  ok 4 "實際 MCP 呼叫後 breakdown 列出 bigdata（share ${PCT4}%≥10%）；--window d＝近 24 小時、w＝近 7 天"
else ng 4 "MCP tool_result 行數 ${GOT4:-0}、bigdata share=${PCT4:-無}、視窗 d=$(grep -c '近 24 小時' <<<"$D4")、w=$(grep -c '近 7 天' <<<"$W4")；輸出前 4 行：$(head -4 "$ROOT/out4.txt" | tr '\n' '|' | cut -c1-200)"; fi

# ===== AC-081-05（子命令）：/cost、/stats 與 usage 輸出相同；非互動 -p "/usage-credits" 不送任何網路請求，結束碼 0 =====
U5=$(OMMD_SESSION_ID=$UA usage usage); C5=$(OMMD_SESSION_ID=$UA usage cost); S5=$(OMMD_SESSION_ID=$UA usage stats)
N0=$(grep -c . "$LOG")
timeout 30 "$BIN" -p "/usage-credits" </dev/null >"$ROOT/cred1.txt" 2>&1; RC1=$?
N1=$(grep -c . "$LOG")
timeout 30 "$BIN" -p usage-credits </dev/null >"$ROOT/cred2.txt" 2>&1; RC2=$?
N2=$(grep -c . "$LOG")
echo "  cost=usage:$([ "$U5" = "$C5" ] && echo 同 || echo 異)、stats=usage:$([ "$U5" = "$S5" ] && echo 同 || echo 異)；-p \"/usage-credits\" rc=$RC1 新增請求 $((N1-N0)) 筆、輸出：$(head -1 "$ROOT/cred1.txt" | cut -c1-100)；-p usage-credits rc=$RC2 新增 $((N2-N1)) 筆"
if [ -n "$U5" ] && [ "$U5" = "$C5" ] && [ "$U5" = "$S5" ] && [ $((N1-N0)) -eq 0 ] && [ $((N2-N1)) -eq 0 ] && [ $RC1 -eq 0 ] && [ $RC2 -eq 0 ] && [ -s "$ROOT/cred1.txt" ]; then
  ok 5 "cost／stats 與 usage 輸出逐字相同；-p \"/usage-credits\" 與 -p usage-credits 皆 0 筆網路請求、結束碼 0"
else ng 5 "輸出相同性、請求數（$((N1-N0))／$((N2-N1))）、結束碼（$RC1／$RC2）未全數通過"; fi

# ===== 互動項 1i 2i 3i 4i 4k 5i：執行 SA-100.sh 的 PTY 互動段（同沙盒），逐項轉列 =====
SA100OUT=$(timeout 600 bash "$DIR/SA-100.sh" "$SB" "$BIN" 2>&1)
for id in 1i 2i 3i 4i 4k 5i; do
  line=$(grep -E "^(PASS|FAIL) $id " <<<"$SA100OUT" | head -1)
  if [ -z "$line" ]; then ng "$id" "SA-100.sh 互動段未輸出 $id 結果（SA-100 尾段：$(tail -3 <<<"$SA100OUT" | tr '\n' '|' | cut -c1-200)）"
  else
    st=${line%% *}; desc=$(cut -d' ' -f3- <<<"$line")
    if [ "$st" = PASS ]; then ok "$id" "（SA-100 互動段）$desc"; else ng "$id" "（SA-100 互動段）$desc"; fi
  fi
done

exit $fail
