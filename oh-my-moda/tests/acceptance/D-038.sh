#!/usr/bin/env bash
# 驗收腳本 D-038（tool_result is_error 不再以字串猜測）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 依據：docs/requirements/backlog.md D-038 列；handoff/D-038-swe-20261905.md lead 指引 (a)～(d)；handoff/RC8-accept-qa.md 第 2 項。
# 127.0.0.1 stub（Anthropic Messages API，JSON／SSE 皆支援）：最後一則 user 訊息無 tool_result → 回情境指定的 tool_use；有 → 回純文字 end_turn。
# stub 存每個請求 body，用來核對送回模型的 tool_result is_error。金鑰隨機；HOME＝沙盒假 HOME。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }

ROOT="$SB/acc-d038"; rm -rf "$ROOT"; mkdir -p "$ROOT/home/.claude" "$ROOT/proj" "$ROOT/out" "$ROOT/req" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="d038-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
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
        model = req.get("model", "moda"); sc = json.load(open(SCEN))
        if has_tool_result(req) or not sc.get("tool"):
            blocks = [{"type": "text", "text": "STUB-DONE"}]; stop = "end_turn"
        else:
            blocks = [{"type": "tool_use", "id": "toolu_d038_%d" % n, "name": sc["tool"], "input": sc["input"]}]; stop = "tool_use"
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

# run <tag> <settings JSON> <tool> <input JSON> [額外旗標…]：RC、ISERR（stream-json user 事件 tool_result.is_error）、CONTENT、MODEL_ISERR（送回模型的 is_error）
run() { local tag=$1 st=$2 tool=$3 inp=$4; shift 4
  printf '%s\n' "$st" > "$SETTINGS"
  jq -nc --arg t "$tool" --argjson i "$inp" '{tool:$t,input:$i}' > "$SCEN"
  rm -f "$ROOT/req"/*.json
  timeout 60 "$BIN" -p --output-format stream-json --verbose --max-turns 4 "$@" "D-038 test: call the tool" </dev/null 2>&1 | head -200 > "$OUT/$tag.jsonl"
  RC=${PIPESTATUS[0]}
  TR=$(grep '^{' "$OUT/$tag.jsonl" | jq -c 'select(.type=="user") | .message.content[]? | select(.type=="tool_result")' 2>/dev/null | head -1)
  ISERR=$(jq -r '.is_error' <<<"${TR:-null}" 2>/dev/null)
  CONTENT=$(jq -r 'if (.content|type)=="string" then .content else ([.content[]?|.text?]|join("")) end' <<<"${TR:-null}" 2>/dev/null | head -c 240 | tr '\n' ' ')
  local last; last=$(ls "$ROOT/req"/*.json 2>/dev/null | tail -1)
  MODEL_ISERR=$( [ -n "$last" ] && jq -r '[.messages[-1].content[]? | select(.type=="tool_result") | .is_error] | first // "none"' "$last" 2>/dev/null || echo none)
  echo "    [$tag] rc=$RC 請求數=$(ls "$ROOT/req" | wc -l) stream-json is_error=$ISERR 送回模型 is_error=$MODEL_ISERR content=「$CONTENT」"
  [ -n "$TR" ] || { echo "    [$tag] 未找到 tool_result；輸出前 5 行："; head -5 "$OUT/$tag.jsonl" | cut -c1-300 | sed 's/^/      /'; }
}
both() { [ "$ISERR" = "$1" ] && { [ "$MODEL_ISERR" = "$1" ] || { [ "$1" = false ] && [ "$MODEL_ISERR" = none ]; }; }; }   # 送回模型時 false 可省略欄位

M="$ROOT/proj/marker"
# 1 (a) 允許的 Bash 成功（exit 0），stdout 含 "Error" 與 "error:" → is_error=false
rm -f "$M"; run 1-ok-error-text '{}' bash "{\"command\":\"touch $M; echo 'Error: fake failure text'; echo 'error: also fake'; exit 0\"}" --permission-mode bypassPermissions
if both false && [ -e "$M" ] && grep -q 'Error: fake failure text' <<<"$CONTENT"; then ok 1 "exit 0 且 stdout 含 Error／error:：is_error=false（送回模型 $MODEL_ISERR）"
else ng 1 "exit 0 含 Error 字樣：is_error=$ISERR 送回模型=$MODEL_ISERR"; fi

# 2 (a) 成功但 stderr 含 "Error"（exit 0）→ is_error=false
run 2-ok-stderr-error '{}' bash '{"command":"echo SomeError-in-stderr >&2; echo done-d038; exit 0"}' --permission-mode bypassPermissions
both false && grep -q 'SomeError-in-stderr' <<<"$CONTENT" && ok 2 "exit 0 且 stderr 含 Error：is_error=false（送回模型 $MODEL_ISERR）" || ng 2 "stderr 含 Error：is_error=$ISERR 送回模型=$MODEL_ISERR"

# 3 (a) Read 工具讀到內容含 "Error" 的檔案 → is_error=false
printf 'line1\nFATAL Error: this is file content\nerror: more content\n' > "$ROOT/proj/log.txt"
run 3-read-error-file '{}' read "{\"path\":\"$ROOT/proj/log.txt\"}" --permission-mode bypassPermissions
both false && grep -q 'FATAL Error' <<<"$CONTENT" && ok 3 "Read 含 Error 的檔案：is_error=false（送回模型 $MODEL_ISERR）" || ng 3 "Read 含 Error 檔案：is_error=$ISERR 送回模型=$MODEL_ISERR"

# 4 (b) Bash exit≠0（輸出不含 error 字樣）→ is_error=true
run 4-exit3 '{}' bash '{"command":"echo plain-output-d038; exit 3"}' --permission-mode bypassPermissions
both true && ok 4 "exit 3（輸出無 error 字樣）：is_error=true（送回模型 $MODEL_ISERR）" || ng 4 "exit 3：is_error=$ISERR 送回模型=$MODEL_ISERR"

# 5 (b) Bash `false`（exit 1，無輸出）→ is_error=true
run 5-false '{}' bash '{"command":"false"}' --permission-mode bypassPermissions
both true && ok 5 "false（exit 1）：is_error=true（送回模型 $MODEL_ISERR）" || ng 5 "false：is_error=$ISERR 送回模型=$MODEL_ISERR"

# 6 (c) 工具回 Err（Read 不存在的檔）→ is_error=true
run 6-read-missing '{}' read "{\"path\":\"$ROOT/proj/no-such-file-d038\"}" --permission-mode bypassPermissions
both true && ok 6 "Read 不存在檔案（工具 Err）：is_error=true（送回模型 $MODEL_ISERR）" || ng 6 "Read 不存在：is_error=$ISERR 送回模型=$MODEL_ISERR"

# 7 (d) D-035 拒絕路徑：permissions.deny Bash → is_error=true、未執行
rm -f "$M"; run 7-deny-bash '{"permissions":{"deny":["Bash"]}}' bash "{\"command\":\"touch $M\"}" --permission-mode bypassPermissions
both true && [ ! -e "$M" ] && ok 7 "permissions.deny Bash：is_error=true、未執行（送回模型 $MODEL_ISERR）" || ng 7 "deny：is_error=$ISERR 送回模型=$MODEL_ISERR 執行=$([ -e "$M" ] && echo 是 || echo 否)"

# 8 (d) D-035 拒絕路徑：PreToolUse hook exit 2 → is_error=true、未執行
rm -f "$M"; run 8-hook-exit2 '{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"echo blocked-by-qa-hook-d038 >&2; exit 2"}]}]}}' bash "{\"command\":\"touch $M\"}" --permission-mode bypassPermissions
both true && [ ! -e "$M" ] && grep -q blocked-by-qa-hook-d038 <<<"$CONTENT" && ok 8 "PreToolUse hook exit 2：is_error=true、未執行、含理由（送回模型 $MODEL_ISERR）" || ng 8 "hook exit 2：is_error=$ISERR 送回模型=$MODEL_ISERR"

# 9 (d) D-035：-p 非互動預設拒絕 → is_error=true
rm -f "$M"; run 9-noninteractive '{}' bash "{\"command\":\"touch $M\"}"
both true && [ ! -e "$M" ] && ok 9 "-p 非互動預設拒絕：is_error=true、未執行（送回模型 $MODEL_ISERR）" || ng 9 "非互動拒絕：is_error=$ISERR 送回模型=$MODEL_ISERR"

# 10 回歸：一般成功 Bash → is_error=false
run 10-plain-ok '{}' bash '{"command":"echo hello-d038"}' --permission-mode bypassPermissions
both false && grep -q hello-d038 <<<"$CONTENT" && ok 10 "一般成功：is_error=false（送回模型 $MODEL_ISERR）" || ng 10 "一般成功：is_error=$ISERR 送回模型=$MODEL_ISERR"

exit $fail
