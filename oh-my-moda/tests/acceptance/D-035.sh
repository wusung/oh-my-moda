#!/usr/bin/env bash
# 驗收腳本 D-035（工具被權限或 hook 拒絕時 tool_result is_error=true）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 依據：docs/requirements/backlog.md D-035 列；handoff/RC7-accept-qa.md 第 2 項。
# 127.0.0.1 stub（Anthropic Messages API，JSON／SSE 皆支援）：請求最後一則 user 訊息若無 tool_result → 回情境指定的 tool_use；
# 有 tool_result → 回純文字 end_turn。stub 把每個請求 body 存檔，用來核對送回模型的 tool_result is_error。
# 金鑰 K 每次隨機（OMMD_API_KEY），不讀任何真實憑證；HOME＝沙盒假 HOME；settings 寫在 $HOME/.claude/settings.json。
# 判定以 `-p --output-format stream-json --verbose` 的 user 事件 tool_result.is_error 為準；送回模型的 request body 為輔助證據。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
obs()  { echo "OBS  $1 $2"; }

ROOT="$SB/acc-d035"; rm -rf "$ROOT"; mkdir -p "$ROOT/home/.claude" "$ROOT/proj" "$ROOT/out" "$ROOT/req" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="d035-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
SETTINGS="$HOME/.claude/settings.json"; SCEN="$ROOT/scenario.json"; OUT="$ROOT/out"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
cnt = itertools.count(1)
def has_tool_result(req):
    msgs = req.get("messages") or []
    if not msgs: return False
    c = msgs[-1].get("content")
    return isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        n = next(cnt)
        with open(os.path.join(REQD, "%03d.json" % n), "wb") as f: f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda")
        sc = json.load(open(SCEN))
        if has_tool_result(req) or not sc.get("tool"):
            blocks = [{"type": "text", "text": "STUB-DONE"}]; stop = "end_turn"
        else:
            blocks = [{"type": "tool_use", "id": "toolu_d035_%d" % n, "name": sc["tool"], "input": sc["input"]}]; stop = "tool_use"
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": blocks,
                                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})]
        b = blocks[0]
        if b["type"] == "text":
            ev += [("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                   ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": b["text"]}})]
        else:
            ev += [("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}}),
                   ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b["input"])}})]
        ev += [("content_block_stop", {"type": "content_block_stop", "index": 0}),
               ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
               ("message_stop", {"type": "message_stop"})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
echo '{}' > "$SCEN"
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；cwd=$PWD；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <settings JSON> <tool> <input JSON> [額外旗標…]：結果存 $OUT/<tag>.jsonl；RC、TR（tool_result 行）、ISERR、CONTENT、MODEL_ISERR
run() { local tag=$1 st=$2 tool=$3 inp=$4; shift 4
  printf '%s\n' "$st" > "$SETTINGS"
  jq -nc --arg t "$tool" --argjson i "$inp" '{tool:$t,input:$i}' > "$SCEN"
  rm -f "$ROOT/req"/*.json
  timeout 60 "$BIN" -p --output-format stream-json --verbose --max-turns 4 "$@" "D-035 test: call the tool" </dev/null 2>&1 | head -200 > "$OUT/$tag.jsonl"
  RC=${PIPESTATUS[0]}
  TR=$(grep '^{' "$OUT/$tag.jsonl" | jq -c 'select(.type=="user") | .message.content[]? | select(.type=="tool_result")' 2>/dev/null | head -1)   # --verbose 的 TRACE 記錄與 JSONL 同在 2>&1，只取 JSON 行
  ISERR=$(jq -r '.is_error' <<<"${TR:-null}" 2>/dev/null)
  CONTENT=$(jq -r 'if (.content|type)=="string" then .content else ([.content[]?|.text?]|join("")) end' <<<"${TR:-null}" 2>/dev/null | head -c 200 | tr '\n' ' ')
  local last; last=$(ls "$ROOT/req"/*.json 2>/dev/null | tail -1)
  MODEL_ISERR=$( [ -n "$last" ] && jq -r '[.messages[-1].content[]? | select(.type=="tool_result") | .is_error] | first // "none"' "$last" 2>/dev/null || echo none)
  echo "    [$tag] rc=$RC 請求數=$(ls "$ROOT/req" | wc -l) stream-json tool_result.is_error=$ISERR 送回模型 is_error=$MODEL_ISERR content=「$CONTENT」"
  [ -n "$TR" ] || { echo "    [$tag] 未找到 tool_result；輸出前 5 行："; head -5 "$OUT/$tag.jsonl" | cut -c1-300 | sed 's/^/      /'; }
}
heur() { grep -qE 'Error|error:|^exit code: |^Permission denied' <<<"$CONTENT" && echo 會 || echo 不會; }   # 舊字串猜測是否本來就會標 true

M="$ROOT/proj/marker"
# 1 (a) permissions.deny 拒絕 Bash
rm -f "$M"; run a-deny-bash '{"permissions":{"deny":["Bash"]}}' bash "{\"command\":\"touch $M\"}" --permission-prompts auto
H=$(heur); EX=$([ -e "$M" ] && echo 已執行 || echo 未執行)
if [ "$ISERR" = true ] && [ "$EX" = 未執行 ]; then ok 1 "permissions.deny Bash：tool_result is_error=true、指令$EX（送回模型 is_error=$MODEL_ISERR；舊字串猜測$H標 true）"
else ng 1 "permissions.deny Bash：is_error=$ISERR、指令$EX"; fi

# 2 (a) permissions.deny 拒絕 Write（ommd write 工具參數為 path／content）
F="$ROOT/proj/written.txt"; rm -f "$F"
run a-deny-write '{"permissions":{"deny":["Write"]}}' write "{\"path\":\"$F\",\"content\":\"hello\"}" --permission-prompts auto
H=$(heur); EX=$([ -e "$F" ] && echo 已寫入 || echo 未寫入)
if [ "$ISERR" = true ] && [ "$EX" = 未寫入 ]; then ok 2 "permissions.deny Write：tool_result is_error=true、檔案$EX（送回模型 is_error=$MODEL_ISERR；舊字串猜測$H標 true）"
else ng 2 "permissions.deny Write：is_error=$ISERR、檔案$EX"; fi

# 3 (b) PreToolUse hook exit 2 拒絕 Bash（理由字串不含 Error/error:）
rm -f "$M"; run b-hook-exit2 '{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"echo blocked-by-qa-hook-d035 >&2; exit 2"}]}]}}' bash "{\"command\":\"touch $M\"}" --permission-prompts auto
H=$(heur); EX=$([ -e "$M" ] && echo 已執行 || echo 未執行)
if [ "$ISERR" = true ] && [ "$EX" = 未執行 ] && grep -q blocked-by-qa-hook-d035 <<<"$CONTENT"; then ok 3 "PreToolUse hook exit 2：is_error=true、指令$EX、content 含 hook 理由（送回模型 is_error=$MODEL_ISERR；舊字串猜測$H標 true）"
else ng 3 "PreToolUse hook exit 2：is_error=$ISERR、指令$EX"; fi

# 4 (b) PreToolUse hook JSON permissionDecision=deny 拒絕 Write
rm -f "$F"
HK='{"hooks":{"PreToolUse":[{"matcher":"Write","hooks":[{"type":"command","command":"printf %s \"{\\\"hookSpecificOutput\\\":{\\\"hookEventName\\\":\\\"PreToolUse\\\",\\\"permissionDecision\\\":\\\"deny\\\",\\\"permissionDecisionReason\\\":\\\"json-deny-by-qa-d035\\\"}}\""}]}]}}'
run b-hook-json "$HK" write "{\"path\":\"$F\",\"content\":\"hello\"}" --permission-prompts auto
H=$(heur); EX=$([ -e "$F" ] && echo 已寫入 || echo 未寫入)
if [ "$ISERR" = true ] && [ "$EX" = 未寫入 ] && grep -q json-deny-by-qa-d035 <<<"$CONTENT"; then ok 4 "PreToolUse hook permissionDecision=deny：is_error=true、檔案$EX、content 含理由（送回模型 is_error=$MODEL_ISERR；舊字串猜測$H標 true）"
else ng 4 "PreToolUse hook JSON deny：is_error=$ISERR、檔案$EX"; fi

# 5 非互動預設拒絕（-p 未給 --permission-prompts → deny）
rm -f "$M"; run a-noninteractive '{}' bash "{\"command\":\"touch $M\"}"
H=$(heur); EX=$([ -e "$M" ] && echo 已執行 || echo 未執行)
if [ "$ISERR" = true ] && [ "$EX" = 未執行 ]; then ok 5 "-p 非互動預設拒絕 Bash：is_error=true、指令$EX（送回模型 is_error=$MODEL_ISERR；舊字串猜測$H標 true）"
else ng 5 "-p 非互動預設拒絕：is_error=$ISERR、指令$EX"; fi

# 6 (c) 允許的 Bash 成功 → is_error=false
rm -f "$M"; run c-allow-bash '{}' bash "{\"command\":\"touch $M && echo allowed-ok-d035\"}" --permission-prompts auto
EX=$([ -e "$M" ] && echo 已執行 || echo 未執行)
if [ "$ISERR" = false ] && [ "$EX" = 已執行 ] && grep -q allowed-ok-d035 <<<"$CONTENT"; then ok 6 "允許的 Bash：is_error=false、指令$EX（送回模型 is_error=$MODEL_ISERR）"
else ng 6 "允許的 Bash：is_error=$ISERR、指令$EX"; fi

# 7 (c) 允許的 Write 成功 → is_error=false
rm -f "$F"; run c-allow-write '{}' write "{\"path\":\"$F\",\"content\":\"hello\"}" --permission-prompts auto
EX=$([ -e "$F" ] && echo 已寫入 || echo 未寫入)
if [ "$ISERR" = false ] && [ "$EX" = 已寫入 ]; then ok 7 "允許的 Write：is_error=false、檔案$EX（送回模型 is_error=$MODEL_ISERR）"
else ng 7 "允許的 Write：is_error=$ISERR、檔案$EX"; fi

# 8 觀察（D-038，不計分）：允許的 Bash 成功輸出含 "Error" 字樣
run o-error-text '{}' bash '{"command":"echo SomeError-in-output; exit 0"}' --permission-prompts auto
obs 8 "成功輸出含 Error 字樣：stream-json is_error=$ISERR、送回模型 is_error=$MODEL_ISERR（D-038 未進 rc.7，true 僅記觀察）"

exit $fail
