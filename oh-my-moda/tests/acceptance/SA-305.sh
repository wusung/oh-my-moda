#!/usr/bin/env bash
# 驗收腳本 SA-305（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-287-mcp-tools-list-wiring.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 範圍：AC-287-13（真實模型）與 65～128 字元的 MCP 工具名（lead 2026-12-22 裁決 3）。須經 moda_env.py 執行，模型與金鑰只由它注入；本腳本不讀不印金鑰。
#   13a：D-036.sh Run A（個別工具版）的提示 10 次；13b：D-036 #5 的提示「call tool echo on server t with text hi」10 次（當初「看不到 server t」的那一句）。
#   14a、14b：server 提供全名 65、128 字元的工具（各一個 session，避免模型混淆兩個長名稱）；閘道不拒絕請求，模型實際呼叫成功。
# 先以 127.0.0.1 stub 取得 tools 清單：有通用 mcp 工具（未含 SA-305 的版本）→ 全部 SKIP；不看版號。最多同時 2 個 session。
# 真實模型每輪約 15～35 秒，每個 session 上限 300 秒；整支約 15～40 分鐘。
# 判定標準（lead 2026-12-23）：
#   成功：指定的工具全部呼叫成功；之後才因 429、端點無回應（read timeout, no data for …）或 300 秒上限中斷，仍算成功。
#   失敗：模型回覆看不到 server／工具，或改呼叫不存在的工具而沒有完成指定呼叫；之後中斷也算 FAIL。沒有中斷而未完成也是 FAIL。
#   沒有結果：其餘因上述原因中斷的 session（含只完成一部分）；該條件沒有失敗時記 SKIP（不記 PASS），並列出模型說過的文字供人工複查。429 每個請求最多重試 3 次。
#   累計 4 個 session 因 429 或端點無回應而中斷就不再跑其餘 session，避免持續占用額度與回歸鎖。
# 分次累計（lead 2026-12-23：13a、13b 各須湊滿 10 個有結果的 session，同一個執行檔）：
#   SA305_PREV=<上次的 acc-SA-305 目錄> 會沿用上次「有結果」的 session（成功與失敗都保留），只補跑沒有結果的；執行檔 sha256 不同就拒絕。
#   請直接傳執行檔本身，不要傳包裝腳本（sha256 才有意義）。本腳本列在 .regress-skip，由 qa 在正式版前單獨執行。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
W="$SB/acc-SA-305"; rm -rf "$W"; mkdir -p "$W"
export HOME="$SB/SA-305-home"; rm -rf "$HOME"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p') OMMD_API_KEY; do unset "$v"; done
N=10
SHA=$(sha256sum "$(command -v "$BIN")" | cut -d' ' -f1); echo "$SHA" > "$W/bin.sha256"
PREV=${SA305_PREV:-}
if [ -n "$PREV" ] && [ "$(cat "$PREV/bin.sha256" 2>/dev/null)" != "$SHA" ]; then ng 0 "SA305_PREV 的執行檔與這次不同（或沒有 bin.sha256），不能累計"; exit 1; fi

cat > "$W/srv.py" <<'PY'
import json, sys
log = open(sys.argv[1], "a"); names = sys.argv[2:] or ["echo", "boom"]
def send(o): sys.stdout.write(json.dumps(o) + "\n"); sys.stdout.flush()
for line in sys.stdin:
    try: m = json.loads(line)
    except Exception: continue
    i, meth, p = m.get("id"), m.get("method"), m.get("params") or {}
    if i is None: continue
    if meth == "initialize": r = {"protocolVersion": "2025-06-18", "capabilities": {"tools": {}, "resources": {}}, "serverInfo": {"name": "t", "version": "1"}}
    elif meth == "tools/list": r = {"tools": [{"name": n, "description": "fails" if n == "boom" else "echo the text back", "inputSchema": {"type": "object", "properties": {"text": {"type": "string"}}}} for n in names]}
    elif meth == "resources/list": r = {"resources": [{"uri": "res://d036", "name": "d036"}]}
    elif meth == "resources/read": r = {"contents": [{"uri": p.get("uri"), "mimeType": "text/plain", "text": "RES-D036-CONTENT"}]}
    elif meth == "tools/call":
        t = (p.get("arguments") or {}).get("text", ""); log.write("CALL %s %s\n" % (p.get("name"), t)); log.flush()
        r = {"content": [{"type": "text", "text": "BOOM-D036 failure" if p.get("name") == "boom" else "ECHO-D036:" + str(t)}], "isError": p.get("name") == "boom"}
    else: send({"jsonrpc": "2.0", "id": i, "error": {"code": -32601, "message": "nf"}}); continue
    send({"jsonrpc": "2.0", "id": i, "result": r})
PY
cfg() { local f=$1 l=$2; shift 2; jq -n --arg s "$W/srv.py" --arg l "$W/$l" '{mcpServers:{t:{command:"python3",args:(["-I",$s,$l]+$ARGS.positional)}}}' --args "$@" > "$W/$f"; }

# 全名＝mcp__t__（8 字元）＋工具名
L65=echo_customer_support_ticket_message_back_to_the_customer
L128=echo_inventory_warehouse_shipment_notification_text_back_to_the_regional_operations_manager_for_daily_check_and_approval
f65="mcp__t__$L65"; f128="mcp__t__$L128"; [ ${#f65} = 65 ] && [ ${#f128} = 128 ] || { ng 0 "腳本錯誤：工具全名長度為 ${#f65}、${#f128}"; exit 1; }
cfg long.json long.log "$L65" "$L128"; cfg l65.json l65.log "$L65"; cfg l128.json l128.log "$L128"
cat > "$W/stub.py" <<'PY'
import json, sys, http.server
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self): self.out("application/json", json.dumps({"data": [{"id": "moda", "type": "model"}], "has_more": False}))
    def out(self, ct, s):
        b = s.encode(); self.send_response(200); self.send_header("content-type", ct); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        r = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"); n = [t.get("name", "") for t in r.get("tools") or []]
        if n: open(sys.argv[2], "w").write("\n".join(n) + "\n")
        m = {"id": "m", "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None}; u = {"input_tokens": 1, "output_tokens": 1}; c = {"type": "text", "text": "STUB-DONE"}
        if not r.get("stream"): return self.out("application/json", json.dumps(dict(m, content=[c], stop_reason="end_turn", usage=u)))
        self.out("text/event-stream", "".join("event: %s\ndata: %s\n\n" % (d["type"], json.dumps(d)) for d in [
            {"type": "message_start", "message": dict(m, content=[], stop_reason=None, usage=u)}, {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}},
            {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "STUB-DONE"}}, {"type": "content_block_stop", "index": 0},
            {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": u}, {"type": "message_stop"}]))
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(sys.argv[1], "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 60 python3 -I "$W/stub.py" "$W/port" "$W/tools.txt" & STP=$!
for _ in $(seq 1 50); do [ -s "$W/port" ] && break; sleep 0.1; done
env -u OMMD_AUTH_TOKEN OMMD_BASE_URL="http://127.0.0.1:$(cat "$W/port")" OMMD_API_KEY=sa305-fake timeout 40 "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/long.json" "SA-305 tools probe" </dev/null >"$W/probe.out" 2>&1
kill "$STP" 2>/dev/null
if [ ! -s "$W/tools.txt" ]; then ng 0 "stub 沒有收到帶 tools 的請求：$(tail -3 "$W/probe.out" | tr '\n' ' ')"; exit 1; fi
if grep -qx mcp "$W/tools.txt"; then for i in 13a 13b 14a 14b; do skip $i "tools 清單有通用 mcp 工具，此版不含 SA-305"; done; exit 0; fi
if grep -qx "mcp__t__$L65" "$W/tools.txt" && grep -qx "mcp__t__$L128" "$W/tools.txt"; then ok 0 "tools 清單沒有通用 mcp 工具；全名 65、128 字元的工具都原樣送出"
else ng 0 "tools 清單缺 65 或 128 字元的工具：$(grep '^mcp__' "$W/tools.txt" | awk '{print length($0)}' | paste -sd,) 字元｜$(grep -i 'mcp' "$W/probe.out" | head -3 | cut -c1-200 | tr '\n' ' ')"; fi

# 真實模型
PA='Call these tools in order, one call per step: (1) ListMcpResourcesTool with input {"server":"t"}. (2) mcp__t__echo with input {"text":"one"}. (3) mcp__t__echo with input {"text":"two"}. (4) ReadMcpResourceTool with input {"server":"t","uri":"res://d036"}. (5) mcp__t__boom with input {}. Do not use tools of server lz. Then print every tool result verbatim.'   # 與 D-036.sh Run A 的 PA 相同，改一處要改兩處
PC='call tool echo on server t with text hi'
one() { # one <標籤> <設定檔> <提示>
  if [ -n "$PREV" ] && [ -s "$PREV/$1.rc" ] && ! nores "$1" "$PREV"; then for x in rc out err log; do cp "$PREV/$1.$x" "$W/$1.$x" 2>/dev/null; done
    # 14a、14b 的門檻是至少成功一次：上次沒成功的補跑，並留下紀錄
    case $1 in l*) finished "$1" ;; esac && { : > "$W/$1.kept"; return; }
    echo "INFO $1 上次有結果但沒有呼叫成功，補跑：$(why "$1")"; fi
  if [ "$(find "$W" -name '*.cut' | wc -l)" -ge 4 ]; then echo "QA-NOT-RUN 因 429 或端點無回應而中斷的 session 已達 4 個，未執行" >"$W/$1.err"; : >"$W/$1.out"; echo 1 >"$W/$1.rc"; return; fi
  CLAUDE_CODE_MAX_RETRIES=3 timeout "${SA305_TIMEOUT:-300}" "$BIN" -p --permission-mode bypassPermissions --mcp-config "$W/$2" --output-format stream-json --verbose --max-turns 12 "$3" </dev/null >"$W/$1.out" 2>"$W/$1.err"; echo $? > "$W/$1.rc"
  if limited "$1"; then : > "$W/$1.cut"; sleep "${SA305_BACKOFF:-60}"; fi; }
# finished <標籤>：該提示指定的工具都已呼叫成功（目錄取 $W）
finished() { case $1 in a*) good "$1" mcp__t__echo one && good "$1" mcp__t__echo two ;; c*) good "$1" mcp__t__echo hi ;; l65) good l65 "mcp__t__$L65" n65 ;; l128) good l128 "mcp__t__$L128" n128 ;; *) false ;; esac; }
# limited <標籤>：因 429 或端點無回應而中斷，或因此沒有執行
limited() { [ "$(cat "$W/$1.rc")" != 0 ] && grep -qE 'HTTP 429|rate_limit_error|read timeout, no data for|QA-NOT-RUN' "$W/$1.out" "$W/$1.err"; }
# refused <標籤>：模型回覆看不到 server／工具，或呼叫了不在工具清單內、也沒有成功的工具
NOSEE="(don.?t|do not|doesn.?t|does not|didn.?t|did not|can.?t|cannot|can not|couldn.?t|could not|unable to|not able to) (currently |actually |directly |seem to )*(see|have|find|access|locate|exist|recogni[sz]e)|(isn.?t|aren.?t|is not|are not|not) (currently |directly )*(available|accessible|connected|configured|listed|found)|(there is|there.?s|there are|have|see) no |no (such |mcp )*(tool|server)|看不到|找不到|不存在|(沒有|没有|無法|无法|不能).{0,20}(工具|server|伺服器|服务器)"
refused() { grep '^{' "$W/$1.out" | jq -es --arg re "$NOSEE" '. as $e | [$e[]|select(.type=="system")|.tools[]?] as $have | [$e[]|.message.content[]?|objects] as $c
  | any($e[]|select(.type=="assistant")|.message.content[]?|objects|select(.type=="text")|.text; test("tool|server|mcp|工具|伺服器|服务器";"i") and test($re;"i"))
    or any($c[]|select(.type=="tool_use" and (.name as $n|$have|index($n)|not)); .id as $u | any($c[]; .type=="tool_result" and .tool_use_id==$u and (.is_error|not)) | not)' >/dev/null 2>&1; }
nores() { local W=${2:-$W}; { limited "$1" || [ "$(cat "$W/$1.rc")" = 124 ]; } && ! finished "$1" && ! refused "$1"; }   # nores <標籤> [目錄]：中斷，且還沒成功也還沒失敗
# good <標籤> <工具全名> <文字>：模型以該名稱呼叫、server 收到、同一個呼叫的 tool_result 是 echo 結果且不是錯誤
good() { grep '^{' "$W/$1.out" | jq -es --arg n "$2" --arg t "$3" '[.[]|.message.content[]?] as $c | [$c[]|select(.type=="tool_use" and .name==$n and .input.text==$t)|.id] as $ids
  | any($c[]; .type=="tool_result" and (.tool_use_id as $u|$ids|index($u)) and (.is_error|not) and (.content|tostring|contains("ECHO-D036:"+$t)))' >/dev/null 2>&1 && grep -qx "CALL ${2#mcp__t__} $3" "$W/${4:-$1}.log"; }
why() { local e; e=$(grep -hoiE 'HTTP [45][0-9]{2}[^"]{0,120}|rate.?limit[^"]{0,60}' "$W/$1.err" "$W/$1.out" | head -1); echo "$1（rc=$(cat "$W/$1.rc" 2>/dev/null)，呼叫：$(grep '^{' "$W/$1.out" | jq -r '.message.content[]?|select(.type=="tool_use")|.name' 2>/dev/null | paste -sd,)${e:+，$e}）"; }
worker() { local i; for i in "$@"; do one "a$i" "a$i.json" "$PA"; one "c$i" "c$i.json" "$PC"; done; }
for i in $(seq 1 $N); do cfg "a$i.json" "a$i.log"; cfg "c$i.json" "c$i.log"; done
worker $(seq 1 2 $N) & P1=$!
{ for l in "l65 $L65 n65" "l128 $L128 n128"; do set -- $l; one "$1" "$1.json" "Call this tool exactly once: (1) mcp__t__$2 with input {\"text\":\"$3\"}. Then print the tool result verbatim."; done; worker $(seq 2 2 $N); } & P2=$!
wait $P1 $P2

ga=0; gc=0; ba=""; bc=""; ra=0; rc4=0
for i in $(seq 1 $N); do
  if finished "a$i"; then ga=$((ga+1)); elif nores "a$i"; then ra=$((ra+1)); else ba+=" $(why "a$i")"; fi
  if finished "c$i"; then gc=$((gc+1)); elif nores "c$i"; then rc4=$((rc4+1)); else bc+=" $(why "c$i")"; fi
done
echo "INFO 累計 沿用上次結果的 session：$(find "$W" -name '*.kept' | wc -l) 個；執行檔 sha256 ${SHA:0:16}；本次目錄 $W"
for x in $(seq -f 'a%g' 1 $N) $(seq -f 'c%g' 1 $N) l65 l128; do nores "$x" && echo "INFO 沒有結果 $(why "$x")｜模型文字：$(grep '^{' "$W/$x.out" | jq -r 'select(.type=="assistant")|.message.content[]?|select(.type=="text")|.text' 2>/dev/null | tr '\n' ' ' | cut -c1-300)"; done
echo "INFO 429 因 429 或端點無回應而中斷的 session：$(find "$W" -name '*.cut' | wc -l) 個，另有 $(grep -l QA-NOT-RUN "$W"/*.err 2>/dev/null | wc -l) 個因此未執行；出現過 429 的：$(grep -lE 'HTTP 429' "$W"/*.err 2>/dev/null | wc -l) 個"
if [ $ga = $N ]; then ok 13a "Run A 的提示 $ga/$N 次都以 mcp__t__echo 呼叫成功（one、two）"
elif [ -z "$ba" ]; then skip 13a "$ra 次因 HTTP 429、端點無回應或逾時而沒有結果，無法判定；其餘 $ga 次都成功"
else ng 13a "Run A 的提示 $ga/$N 次成功（沒有結果：$ra 次）；未成功：$ba"; fi
if [ $gc = $N ]; then ok 13b "「$PC」$gc/$N 次都以 mcp__t__echo 呼叫成功"
elif [ -z "$bc" ]; then skip 13b "$rc4 次因 HTTP 429、端點無回應或逾時而沒有結果，無法判定；其餘 $gc 次都成功"
else ng 13b "「$PC」$gc/$N 次成功（沒有結果：$rc4 次）；未成功：$bc"; fi
for l in "14a l65 $L65 n65 65" "14b l128 $L128 n128 128"; do set -- $l
  if good "$2" "mcp__t__$3" "$4"; then ok "$1" "閘道接受全名 $5 字元的工具，模型呼叫成功"
  elif nores "$2"; then skip "$1" "因 HTTP 429、端點無回應或逾時而沒有結果，無法判定"
  else ng "$1" "全名 $5 字元的工具沒有呼叫成功：$(why "$2")｜$(grep -v '^warning' "$W/$2.err" | tail -2 | cut -c1-300 | tr '\n' ' ')"; fi
done
exit $fail
