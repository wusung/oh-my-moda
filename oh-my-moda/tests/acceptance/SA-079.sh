#!/usr/bin/env bash
# 驗收腳本 SA-079（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-022-config.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# rc.11 重驗（handoff/RC11-reverify-qa.md 第 5 項；部署 cfb2fef21）：舊版只看輸出字串的判法不再沿用，全面改寫——
#   127.0.0.1 Anthropic Messages API stub（JSON／SSE，固定回純文字 `test`，存每個請求 body）＋隨機假金鑰；HOME＝沙盒假 HOME。
#   AC-022-01：stub 記錄的請求 body 核對 config 內 model／max_tokens 真的被套用（對照組：不帶 --config）。
#   AC-022-02：逐字比對 `Error: invalid config file`、exit≠0、未打 stub。
#   每個 ommd 呼叫一律 `timeout <秒> <BIN> … </dev/null`，stdout 經 `head -200`、stderr 另存檔（AC-022-01「輸出 test」以 stdout 逐字比對）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
REAL_HOME=$HOME
# 真實設定檔只計 sha256（不讀印內容），前後比對
h() { [ -e "$1" ] && sha256sum "$1" | cut -c1-16 || echo absent; }
H0_S=$(h "$REAL_HOME/.ommd/settings.json"); H0_A=$(h "$REAL_HOME/.moda/auth.json")

ROOT="$SB/run-$(date +%Y%m%d-%H%M%S)-$$"; mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/req" "$ROOT/out" || exit 2
export HOME="$ROOT/home"; echo '{}' > "$HOME/.ommd/settings.json"; cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="sa079-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
RAND=$(head -c4 /dev/urandom | od -An -tx1 | tr -d ' \n')

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, REQD, MODELS = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
cnt = itertools.count(1)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": m, "type": "model", "display_name": m} for m in MODELS], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        n = next(cnt)
        with open(os.path.join(REQD, "%03d.json" % n), "wb") as f: f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda"); text = "test"
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                                    "content": [{"type": "text", "text": text}], "stop_reason": "end_turn", "stop_sequence": None,
                                    "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
              ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
              ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
              ("content_block_stop", {"type": "content_block_stop", "index": 0}),
              ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
              ("message_stop", {"type": "message_stop"})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
CFG_MODEL="qa-sa079-cfg-$RAND"; CFG_MAXT=321
# stub 的 /v1/models 清單須含 config 指定的 model（ommd 會先核對 model 是否存在於端點）
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/req" "moda,$CFG_MODEL,$CFG_MODEL-yaml,qa-cli-model" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
[ -s "$ROOT/port" ] || { echo "stub 未啟動"; exit 2; }
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；cwd=$PWD；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  --help 中 --config 說明：$(timeout 30 "$BIN" --help </dev/null 2>&1 | head -400 | grep -A1 -E '^ +--config <PATH>' | tr -s ' ' | tr '\n' ' ')"

# run <tag> [ommd 參數…]：STDOUT、STDERR 分檔（AC 比對 stdout；stderr 另列）、OUT（stdout+stderr）、RC、NREQ（本次 stub 請求數）、BODY（最後一個請求 body 檔）
run() { local tag=$1; shift
  local d="$ROOT/req"; local before; before=$(ls "$d" | wc -l)
  timeout 60 "$BIN" "$@" </dev/null 2>"$ROOT/out/$tag.err" | head -200 > "$ROOT/out/$tag.out"; RC=${PIPESTATUS[0]}
  STDOUT=$(cat "$ROOT/out/$tag.out"); STDERR=$(head -c 4000 "$ROOT/out/$tag.err"); OUT=$(printf '%s\n%s' "$STDOUT" "$STDERR")
  NREQ=$(( $(ls "$d" | wc -l) - before ))
  BODY=$( [ "$NREQ" -gt 0 ] && ls "$d"/*.json | tail -1 || echo "")
  MODEL=$( [ -n "$BODY" ] && jq -r '.model // "null"' "$BODY" || echo "-"); MAXT=$( [ -n "$BODY" ] && jq -r '.max_tokens // "null"' "$BODY" || echo "-")
  echo "    [$tag] exit=$RC 請求數=$NREQ body.model=$MODEL body.max_tokens=$MAXT stdout=「$(printf '%s' "$STDOUT" | head -5 | tr '\n' '|' | cut -c1-200)」 stderr=「$(printf '%s' "$STDERR" | head -3 | tr '\n' '|' | cut -c1-240)」"
}

# 0 對照組：不帶 --config → 預設 model／max_tokens（用來證明 #1 的值確實來自 config）
run 0-baseline --print "test"
BASE_MODEL=$MODEL; BASE_MAXT=$MAXT
info 0 "對照組（無 --config）：exit=$RC body.model=$BASE_MODEL body.max_tokens=$BASE_MAXT"

# 1 AC-022-01：`ommd --config ./config.json --print "test"`，config.json 正確 → 輸出 test、exit 0；並以 stub 請求 body 核對 config 被套用
jq -n --arg m "$CFG_MODEL" --arg t "$CFG_MAXT" '{model:$m, max_tokens:$t}' > config.json
echo "    config.json=$(cat config.json)"
run 1-ac01 --config ./config.json --print "test"
if [ "$RC" -eq 0 ] && [ "$STDOUT" = "test" ] \
   && [ "$NREQ" -ge 1 ] && [ "$MODEL" = "$CFG_MODEL" ] && [ "$MAXT" = "$CFG_MAXT" ] && [ "$BASE_MODEL" != "$CFG_MODEL" ]; then
  ok 1 "AC-022-01 輸出僅 \`test\`、exit 0；stub body.model=$MODEL、max_tokens=$MAXT 皆取自 config.json（對照組 model=$BASE_MODEL max_tokens=$BASE_MAXT）"
else
  ng 1 "AC-022-01 exit=$RC 請求數=$NREQ body.model=$MODEL（期望 $CFG_MODEL）body.max_tokens=$MAXT（期望 $CFG_MAXT）stdout=「$(printf '%s' "$STDOUT" | head -3 | tr '\n' '|')」 stderr=「$(printf '%s' "$STDERR" | head -3 | tr '\n' '|')」"
fi

# 1b（FR-022-01 YAML、資訊）：config.yaml 同樣套用
printf 'model: %s-yaml\nmax_tokens: "%s"\n' "$CFG_MODEL" 222 > config.yaml
run 1b-yaml --config ./config.yaml --print "test"
info 1b "FR-022-01 YAML 設定檔：exit=$RC stdout=「$STDOUT」 body.model=$MODEL（期望 $CFG_MODEL-yaml）body.max_tokens=$MAXT（期望 222）"

# 1c（FR-022-03、資訊）：CLI --model 優先於 config；未設 max_tokens 時用預設值
jq -n --arg m "$CFG_MODEL" '{model:$m}' > config-model-only.json
run 1c-cli-wins --config ./config-model-only.json --model qa-cli-model --print "test"
info 1c "CLI --model qa-cli-model＋config model=$CFG_MODEL：body.model=$MODEL body.max_tokens=$MAXT（對照預設 $BASE_MAXT）"

# 1d（資訊）：config 中 max_tokens 以 JSON 數字表示
jq -n --arg m "$CFG_MODEL" '{model:$m, max_tokens:333}' > config-num.json
run 1d-num --config ./config-num.json --print "test"
info 1d "config max_tokens 為數字 333：exit=$RC body.model=$MODEL body.max_tokens=$MAXT（對照預設 $BASE_MAXT）"

# 2 AC-022-02：`ommd --config ./invalid.yaml --print "test"` → 逐字 `Error: invalid config file`、exit≠0
printf '%s\n' 'not: valid: yaml: [' > invalid.yaml
run 2-ac02 --config ./invalid.yaml --print "test"
if [ "$RC" -ne 0 ] && [ "$RC" -ne 124 ] && grep -qx 'Error: invalid config file' <<<"$OUT" && [ "$NREQ" -eq 0 ]; then
  ok 2 "AC-022-02 輸出行逐字為 \`Error: invalid config file\`、exit $RC、未送模型請求"
else
  ng 2 "AC-022-02 exit=$RC 請求數=$NREQ 輸出=「$(printf '%s' "$OUT" | head -3 | tr '\n' '|')」"
fi

# 2b（FR-022-02「缺失」、資訊）：設定檔不存在
run 2b-missing --config ./no-such-config.json --print "test"
info 2b "設定檔不存在：exit=$RC 請求數=$NREQ 輸出=「$(printf '%s' "$OUT" | head -3 | tr '\n' '|')」"

# 2c（NFR-022-02、資訊）：錯誤訊息是否為 JSON
jq -e . "$ROOT/out/2-ac02.err" >/dev/null 2>&1 && j=是 || j=否
info 2c "NFR-022-02 錯誤訊息為 JSON：$j（與 AC-022-02 純文字 \`Error: invalid config file\` 互斥，列疑點）"

H1_S=$(h "$REAL_HOME/.ommd/settings.json"); H1_A=$(h "$REAL_HOME/.moda/auth.json")
[ "$H0_S" = "$H1_S" ] && [ "$H0_A" = "$H1_A" ] && info 9 "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後不變（$H1_S／$H1_A）" \
  || ng 9 "真實設定檔 sha256 改變：settings $H0_S→$H1_S auth $H0_A→$H1_A"
exit $fail
