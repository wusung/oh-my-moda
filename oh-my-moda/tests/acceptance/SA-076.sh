#!/usr/bin/env bash
# 驗收腳本 SA-076 `--json-schema`（SA-310 重寫，依據 REQ-019-json-schema.md AC-019-01～10）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 做法：127.0.0.1 Messages API stub 記錄每個 POST 請求，依序回覆 StructuredOutput 工具呼叫與一般文字；
#       每個 AC 印 PASS/FAIL；exit＝有 FAIL 則 1。
#       新行為：--json-schema 值為 JSON 字串（或本版過渡期的檔案路徑），以 StructuredOutput 工具取得結構化結果，
#       不再驗證 prompt 輸入（AC-019-09），結果放 result.structured_output。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
command -v python3 >/dev/null || { echo "需要 python3"; exit 2; }

for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；stub /v1/models 回 moda

ROOT="$SB/acc-sa076-$(date +%Y%m%d-%H%M%S)-$$"; mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/out" "$ROOT/req" || exit 2
export HOME="$ROOT/home"; echo '{}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="sa076-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
SCEN="$ROOT/scen.json"
REQ_START=1

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, glob, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
last_id = {"id": None}
def load_scen():
    try: d = json.load(open(SCEN)); return d.get("turns", []), d.get("base", 0)
    except Exception: return [], 0
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        with open(os.path.join(REQD, "%03d.json" % (len(glob.glob(os.path.join(REQD, "*.json"))) + 1)), "wb") as f:
            f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda")
        seq = len(glob.glob(os.path.join(REQD, "*.json")))
        turns, base = load_scen()   # 序號從本情境的第一個請求算起
        t = turns[min(seq - base - 1, len(turns) - 1)] if turns else {"type": "text", "text": "STUB-DONE"}
        pre = []
        if t.get("type") == "tool":
            blk = {"type": "tool_use", "id": "toolu_%d" % seq, "name": t["tool"], "input": t.get("input", {})}
            last_id["id"] = blk["id"]
            pre = [{"type": "text", "text": t.get("text", "")}] if t.get("text") else []
            stop = "tool_use"
        elif t.get("type") == "tool_result":
            blk = {"type": "tool_result", "tool_use_id": last_id["id"] or "toolu_1",
                   "content": t.get("content", ""), "is_error": bool(t.get("is_error", False))}
            stop = "end_turn"
        else:
            blk = {"type": "text", "text": t.get("text", "STUB-DONE")}
            stop = "end_turn"
        if not req.get("stream"):
            return self._json({"id": "msg_%d" % seq, "type": "message", "role": "assistant", "model": model,
                               "content": pre + [blk], "stop_reason": stop, "stop_sequence": None,
                               "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "tool_use":
            st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        else:
            st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_%d" % seq, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

SP=""; trap 'kill $SP 2>/dev/null' EXIT
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
[ -s "$ROOT/port" ] || { echo "stub 未啟動"; exit 2; }
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；cwd=$PWD；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# 測試用 schema（皆在沙盒內產生）
S='{"type":"object","properties":{"n":{"type":"integer"}},"required":["n"]}'
echo "$S" > schema-ok.json
echo '{bad' > schema-notjson.json
echo '[1,2]' > schema-array.json
echo '{"type":"bogus"}' > schema-invalid.json
echo "$S" > schema-file.json

# run <tag> <scen turns JSON> <ommd 參數…>：RC、OUT(stdout)、ERR(stderr)、NREQ（本次新增的 stub POST 請求數）、REQ_START
run() {
  local tag=$1 turns=$2; shift 2
  local before; before=$(ls "$ROOT/req" | wc -l)
  jq -nc --argjson turns "$turns" --argjson base "$before" '{turns:$turns, base:$base}' > "$SCEN"
  REQ_START=$((before + 1))
  timeout 60 "$BIN" "$@" </dev/null > "$ROOT/out/$tag.out" 2> "$ROOT/out/$tag.err"; RC=${PIPESTATUS[0]}
  OUT=$(cat "$ROOT/out/$tag.out"); ERR=$(cat "$ROOT/out/$tag.err")
  NREQ=$(( $(ls "$ROOT/req" | wc -l) - before ))
  echo "  [$tag] rc=$RC stub 請求數=$NREQ"
}
# 讀本次 run 的第 n 個新請求（n=1 代表本次 run 的第 1 個請求），套 jq 運算式 f；失敗回空
req_n() {
  local n=$1 f=$2; local file="$ROOT/req/$(printf '%03d.json' $((REQ_START + n - 1)))"
  [ -f "$file" ] && jq -r "$f" "$file" 2>/dev/null
}

# ── AC-019-01：正確 schema + output-format json → structured_output={"n":1}，result={"n":1} 字串，exit 0
run ac01 '[{"type":"tool","tool":"StructuredOutput","input":{"n":1}},{"type":"text","text":"done"}]' \
  -p --output-format json --json-schema "$S" "go"
if [ "$RC" -eq 0 ] && [ "$NREQ" -ge 1 ] \
  && jq -e '.structured_output == {"n":1}' <<<"$OUT" >/dev/null 2>&1 \
  && jq -e '.result == "{\"n\":1}"' <<<"$OUT" >/dev/null 2>&1; then
  ok AC-019-01 "正確 schema(json)：exit 0，structured_output={"n":1}，result={"n":1} 字串，stub 請求數 $NREQ"
else ng AC-019-01 "正確 schema(json)：exit=$RC NREQ=$NREQ structured_output=$(jq -r '.structured_output // "<無>"' <<<"$OUT" 2>/dev/null) result=$(jq -r '.result // "<無>"' <<<"$OUT" 2>/dev/null)"; fi

# ── AC-019-02：output-format text → stdout 為 {"n":1}，exit 0
run ac02 '[{"type":"tool","tool":"StructuredOutput","input":{"n":1}},{"type":"text","text":"done"}]' \
  -p --output-format text --json-schema "$S" "go"
if [ "$RC" -eq 0 ] && [ "$NREQ" -ge 1 ] && [ "$(printf '%s' "$OUT" | tr -d '[:space:]')" = '{"n":1}' ]; then
  ok AC-019-02 "正確 schema(text)：exit 0，stdout={"n":1}，stub 請求數 $NREQ"
else ng AC-019-02 "正確 schema(text)：exit=$RC NREQ=$NREQ stdout=$(printf '%s' "$OUT" | head -c 80)"; fi

# ── AC-019-03：主請求工具清單含 StructuredOutput，input_schema 與 S 相同（與 AC-019-10 同一個判斷式）
if req_n 1 '.tools | map(select(.name=="StructuredOutput")) | length' 2>/dev/null | grep -qx 1 \
  && req_n 1 '.tools | map(select(.name=="StructuredOutput"))[0].input_schema' 2>/dev/null | jq -e --argjson s "$S" '. == $s' >/dev/null 2>&1; then
  ok AC-019-03 "主請求工具清單含 StructuredOutput，input_schema 與 S 相同（stub 請求數 $NREQ）"
else ng AC-019-03 "主請求 StructuredOutput 工具：NREQ=$NREQ 工具數=$(req_n 1 '.tools | map(select(.name=="StructuredOutput")) | length' 2>/dev/null)"; fi

# ── AC-019-04：模型先送 {"n":"x"}（不符）再送 {"n":2}（符合）
#   第 2 次請求（承第一次 tool_result）的 tool_result is_error 含 "Output does not match required schema" 與 "/n"；最終 structured_output={"n":2}，exit 0
run ac04 '[{"type":"tool","tool":"StructuredOutput","input":{"n":"x"}},{"type":"tool","tool":"StructuredOutput","input":{"n":2}},{"type":"text","text":"done"}]' \
  -p --output-format json --json-schema "$S" "go"
TOOL_RESULT='.messages[-1].content[]? | select(.type=="tool_result" and .is_error==true) | .content | tostring'
TR1=$(req_n 2 "$TOOL_RESULT" | head -1)
if [ "$RC" -eq 0 ] && [ "$NREQ" -eq 3 ] \
  && jq -e '.structured_output == {"n":2}' <<<"$OUT" >/dev/null 2>&1 \
  && printf '%s' "$TR1" | grep -q 'Output does not match required schema' \
  && printf '%s' "$TR1" | grep -q '/n'; then
  ok AC-019-04 "先不符後符合：第 2 次請求 tool_result 錯誤含 Output does not match required schema 與 /n，最終 structured_output={"n":2}，exit 0"
else ng AC-019-04 "先不符後符合：exit=$RC NREQ=$NREQ structured_output=$(jq -r '.structured_output // "<無>"' <<<"$OUT" 2>/dev/null) tool_result=$(printf '%s' "$TR1" | head -c 120)"; fi

# ── 本地 $ref 有套用（原 D-045 第 7 項）：$ref 指向整數，送字串要被退回，送整數要通過
SREF='{"type":"object","properties":{"n":{"$ref":"#/$defs/i"}},"required":["n"],"$defs":{"i":{"type":"integer"}}}'
run ref '[{"type":"tool","tool":"StructuredOutput","input":{"n":"x"}},{"type":"tool","tool":"StructuredOutput","input":{"n":2}},{"type":"text","text":"done"}]' \
  -p --output-format json --json-schema "$SREF" "go"
TR1=$(req_n 2 "$TOOL_RESULT" | head -1)
if [ "$RC" -eq 0 ] && jq -e '.structured_output == {"n":2}' <<<"$OUT" >/dev/null 2>&1 && grep -q 'Output does not match required schema' <<<"$TR1"; then
  ok local-ref '本地 $ref：不符被退回，符合則 structured_output={"n":2}'
else ng local-ref "本地 \$ref：exit=$RC NREQ=$NREQ tool_result=$(head -c 120 <<<"$TR1")"; fi

# ── AC-019-05：連續 5 次不符 → 第 5 次後停止，5 次主請求，error_max_structured_output_retries，exit 1
run ac05 '[{"type":"tool","tool":"StructuredOutput","input":{"n":"x"}},{"type":"tool","tool":"StructuredOutput","input":{"n":"x"}},{"type":"tool","tool":"StructuredOutput","input":{"n":"x"}},{"type":"tool","tool":"StructuredOutput","input":{"n":"x"}},{"type":"tool","tool":"StructuredOutput","input":{"n":"x"}}]' \
  -p --output-format json --json-schema "$S" "go"
if [ "$RC" -eq 1 ] && [ "$NREQ" -eq 5 ] \
  && jq -e '.subtype == "error_max_structured_output_retries" and .is_error == true and .structured_output == null' <<<"$OUT" >/dev/null 2>&1; then
  ok AC-019-05 "連續 5 次不符：exit 1，5 次主請求，subtype=error_max_structured_output_retries，is_error=true，structured_output=null"
else ng AC-019-05 "連續 5 次不符：exit=$RC NREQ=$NREQ subtype=$(jq -r '.subtype // "<無>"' <<<"$OUT" 2>/dev/null) is_error=$(jq -r '.is_error // "<無>"' <<<"$OUT" 2>/dev/null) structured_output=$(jq -r '.structured_output // "<無>"' <<<"$OUT" 2>/dev/null)"; fi

# ── AC-019-06：模型不呼叫工具 → 補 structured-output-enforce 訊息，第 2 次主請求最後一則 user 訊息含之；結束 structured_output=null，exit 0
run ac06 '[{"type":"text","text":"DONE"},{"type":"text","text":"STILL-NO-TOOL"}]' \
  -p --output-format json --json-schema "$S" "go"
ENF=$(req_n 2 '.messages[-1:][]? | select(.role=="user") | .content | tostring' 2>/dev/null | head -1 | grep -c 'structured-output-enforce' || true)
if [ "$RC" -eq 0 ] && [ "$NREQ" -eq 2 ] && [ "$ENF" -ge 1 ] \
  && jq -e '.structured_output == null' <<<"$OUT" >/dev/null 2>&1; then
  ok AC-019-06 "未呼叫工具：第 2 次主請求最後一則 user 訊息含 structured-output-enforce（計 $ENF 處），structured_output=null，exit 0"
else ng AC-019-06 "未呼叫工具：exit=$RC NREQ=$NREQ enforce=$ENF structured_output=$(jq -r '.structured_output // "<無>"' <<<"$OUT" 2>/dev/null)"; fi

# ── AC-019-07：schema 錯誤於請求前 exit 1，stub 0 次請求；stderr 分別含對應訊息
#   對照：同一個 stub 在正確 schema 時須收到請求（由下方 ac07-ctrl 的 NREQ≥1 證明）
S_BADJSON='{bad'; S_BADARR='[1,2]'; S_BADOBJ='{"type":"bogus"}'
run_direct() { local tag=$1; shift; local before; before=$(ls "$ROOT/req" | wc -l); timeout 60 "$BIN" "$@" </dev/null > "$ROOT/out/$tag.out" 2> "$ROOT/out/$tag.err"; RC=${PIPESTATUS[0]}; OUT=$(cat "$ROOT/out/$tag.out"); ERR=$(cat "$ROOT/out/$tag.err"); NREQ=$(( $(ls "$ROOT/req" | wc -l) - before )); echo "  [$tag] rc=$RC stub 請求數=$NREQ"; }
run_direct ac07-badjson -p --output-format json --json-schema "$S_BADJSON" "go"; ERR7A=$ERR; RC7A=$RC; NREQ7A=$NREQ
run_direct ac07-badobj  -p --output-format json --json-schema "$S_BADARR" "go";  ERR7B=$ERR; RC7B=$RC; NREQ7B=$NREQ
run_direct ac07-badschema -p --output-format json --json-schema "$S_BADOBJ" "go"; ERR7C=$ERR; RC7C=$RC; NREQ7C=$NREQ
if [ "$RC7A" -eq 1 ] && [ "$NREQ7A" -eq 0 ] && grep -q 'is not valid JSON' <<<"$ERR7A"; then ok AC-019-07a "'{bad'：exit 1，stub 請求數 0，stderr 含 is not valid JSON"; else ng AC-019-07a "'{bad'：exit=$RC7A NREQ=$NREQ7A stderr=$(head -c 120 <<<"$ERR7A")"; fi
if [ "$RC7B" -eq 1 ] && [ "$NREQ7B" -eq 0 ] && grep -q 'must be a JSON object' <<<"$ERR7B"; then ok AC-019-07b "'[1,2]'：exit 1，stub 請求數 0，stderr 含 must be a JSON object"; else ng AC-019-07b "'[1,2]'：exit=$RC7B NREQ=$NREQ7B stderr=$(head -c 120 <<<"$ERR7B")"; fi
if [ "$RC7C" -eq 1 ] && [ "$NREQ7C" -eq 0 ] && grep -q 'is not a valid JSON Schema' <<<"$ERR7C"; then ok AC-019-07c "'{"type":"bogus"}'：exit 1，stub 請求數 0，stderr 含 is not a valid JSON Schema"; else ng AC-019-07c "'{"type":"bogus"}'：exit=$RC7C NREQ=$NREQ7C stderr=$(head -c 120 <<<"$ERR7C")"; fi
run ac07-ctrl '[{"type":"tool","tool":"StructuredOutput","input":{"n":1}},{"type":"text","text":"done"}]' -p --output-format json --json-schema "$S" "go"
if [ "$NREQ" -ge 1 ]; then ok AC-019-07-對照 "正確 schema 同一個 stub 收到請求（stub 請求數 $NREQ）"; else ng AC-019-07-對照 "正確 schema 未收到請求（stub 請求數 $NREQ）"; fi

# ── AC-019-08：本版過渡期，--json-schema <存在的檔路徑> 照 AC-019-01 正常運作，stderr 一行 deprecation 含 --json-schema
run ac08 '[{"type":"tool","tool":"StructuredOutput","input":{"n":1}},{"type":"text","text":"done"}]' -p --output-format json --json-schema schema-file.json "go"
DEP=$(grep -c 'deprecat' <<<"$ERR")
if [ "$RC" -eq 0 ] && [ "$NREQ" -ge 1 ] \
  && jq -e '.structured_output == {"n":1}' <<<"$OUT" >/dev/null 2>&1 \
  && [ "$DEP" -ge 1 ] && grep -q -- '--json-schema' <<<"$ERR"; then
  ok AC-019-08 "檔案路徑(本版)：exit 0，structured_output={"n":1}，stderr deprecation 含 --json-schema（$DEP 行）"
else ng AC-019-08 "檔案路徑(本版)：exit=$RC NREQ=$NREQ structured_output=$(jq -r '.structured_output // "<無>"' <<<"$OUT" 2>/dev/null) deprecation=$DEP"; fi

# ── AC-019-09：prompt "not json" 加正確 schema，不因輸入不符而結束，mock 收到請求；不再出現 "Error: input does not match JSON schema"
run ac09 '[{"type":"tool","tool":"StructuredOutput","input":{"n":1}},{"type":"text","text":"done"}]' -p --output-format json --json-schema "$S" "not json"
if [ "$RC" -eq 0 ] && [ "$NREQ" -ge 1 ] \
  && ! grep -q 'input does not match JSON schema' <<<"$ERR" \
  && jq -e '.structured_output == {"n":1}' <<<"$OUT" >/dev/null 2>&1; then
  ok AC-019-09 "prompt not json：不被輸入驗證擋下，stub 請求數 $NREQ，structured_output={"n":1}，無 mismatch 訊息"
else ng AC-019-09 "prompt not json：exit=$RC NREQ=$NREQ mismatch=$(grep -c 'input does not match JSON schema' <<<"$ERR") structured_output=$(jq -r '.structured_output // "<無>"' <<<"$OUT" 2>/dev/null)"; fi

# ── AC-019-10：沒有 --json-schema → 主請求無 StructuredOutput 工具，result 無 structured_output 欄位。
#   與 AC-019-03 用同一個判斷式（有工具 vs 無工具）。
run ac10 '[]' -p --output-format json "go"
TOOLS_CT=$(req_n 1 '.tools | map(select(.name=="StructuredOutput")) | length' 2>/dev/null)
if jq -e 'has("structured_output")' <<<"$OUT" >/dev/null 2>&1; then HAS_STRUCTURED_OUT=yes; else HAS_STRUCTURED_OUT=no; fi
if [ "$TOOLS_CT" = 0 ] && [ "$HAS_STRUCTURED_OUT" = no ]; then
  ok AC-019-10 "無 --json-schema：主請求無 StructuredOutput 工具（計 $TOOLS_CT 個），result 無 structured_output 欄位"
else ng AC-019-10 "無 --json-schema：StructuredOutput 工具數=$TOOLS_CT，structured_output 欄位=$HAS_STRUCTURED_OUT"; fi

echo "  產物目錄：$ROOT"
exit $fail
