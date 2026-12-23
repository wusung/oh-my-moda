#!/usr/bin/env bash
# 驗收腳本 SA-076 `--json-schema`（rc.11 重驗，部署 cfb2fef21）。
# 依據 REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-019-json-schema.md
# 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/RC11-reverify-qa.md 項目 3。
# 用法：bash SA-076.sh <沙盒路徑> <執行檔名，例 ommd>
# 判法（取代舊版只看旗標是否被接受）：127.0.0.1 stub（Anthropic Messages API，JSON／SSE 皆支援、存每個請求 body）＋隨機假金鑰，
#   HOME＝沙盒假 HOME（settings 位置 $HOME/.ommd/settings.json）。stub 回應文字由情境檔指定，用來測「輸入驗證」與「模型輸出驗證」兩條路徑。
#   每條 AC 印 PASS/FAIL；REQ 未列為 AC 的行為（FR-019-03、NFR-019-02、schema 檔非法）印 INFO。exit＝有 FAIL 則 1。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
MSG='Error: input does not match JSON schema'

# 每次執行用新的時間戳子目錄（不做 rm -rf）
ROOT="$SB/acc-sa076-$(date +%Y%m%d-%H%M%S)-$$"; mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/out" "$ROOT/req" || exit 2
export HOME="$ROOT/home"; echo '{}' > "$HOME/.ommd/settings.json"
export OMMD_API_KEY="sa076-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
SCEN="$ROOT/scen.json"; S="$ROOT/proj"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server, itertools
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
cnt = itertools.count(1)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        with open(os.path.join(REQD, "%03d.json" % next(cnt)), "wb") as f: f.write(body)
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        model = req.get("model", "moda"); text = json.load(open(SCEN)).get("text", "test")
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                               "content": [{"type": "text", "text": text}], "stop_reason": "end_turn", "stop_sequence": None,
                               "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
echo '{"text":"test"}' > "$SCEN"
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
[ -s "$ROOT/port" ] || { echo "stub 未啟動"; exit 2; }
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$S" || exit 2
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；cwd=$PWD；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  --help：$(timeout 30 "$BIN" --help </dev/null 2>&1 | head -200 | grep -A1 -- '--json-schema' | tr -s ' ' | paste -sd' ')"

# 測試用 schema（皆在沙盒內產生）
echo '{"type":"object","properties":{"prompt":{"type":"string"}},"required":["prompt"]}' > "$S/schema-ok.json"
echo '{"type":"object","properties":{"prompt":{"type":"integer"}},"required":["prompt"]}' > "$S/schema-type.json"
echo '{"type":"object","properties":{"prompt":{"type":"string"},"id":{"type":"integer"}},"required":["prompt","id"]}' > "$S/schema-missing.json"
echo '{"type":"object","properties":{"prompt":{"type":"string","pattern":"^test$"}},"required":["prompt"]}' > "$S/schema-exact.json"
echo '{"type":"object",' > "$S/schema-notjson.json"
echo '{"type":"no-such-type"}' > "$S/schema-invalid.json"

# run <tag> <stub 回應文字> <ommd 參數…>：RC、OUT（stdout+stderr 合併）、NREQ（stub 收到的請求數）
run() { local tag=$1 text=$2; shift 2
  jq -nc --arg t "$text" '{text:$t}' > "$SCEN"
  local before; before=$(ls "$ROOT/req" | wc -l)
  timeout 60 "$BIN" "$@" </dev/null 2>&1 | head -200 > "$ROOT/out/$tag.txt"; RC=${PIPESTATUS[0]}
  OUT=$(cat "$ROOT/out/$tag.txt"); NREQ=$(( $(ls "$ROOT/req" | wc -l) - before ))
  echo "  [$tag] \$ $BIN $* → exit=$RC stub 請求數=$NREQ；輸出："; sed 's/^/      | /' "$ROOT/out/$tag.txt" | head -12
}
has_line() { grep -qxF -- "$1" <<<"$OUT"; }
has_msg()  { grep -qF -- "$MSG" <<<"$OUT"; }

# ── AC-019-01：`ommd --json-schema schema.json --print "test"`，schema 正確 → 正常輸出 test，exit 0
run ac1 test --json-schema schema-ok.json --print "test"
if [ "$RC" -eq 0 ] && has_line test && ! has_msg && [ "$NREQ" -ge 1 ]; then
  ok AC-019-01 "正確 schema：exit 0，stdout 有整行 test（stub 回 test、請求數 $NREQ），無 mismatch 訊息"
else ng AC-019-01 "正確 schema：exit=$RC 請求數=$NREQ 整行test=$(has_line test && echo 有 || echo 無) mismatch=$(has_msg && echo 有 || echo 無)"; fi

# ── AC-019-02（a）類型錯誤：schema 要求 prompt 為 integer，輸入 "test" 為字串
run ac2-type test --json-schema schema-type.json --print "test"
if [ "$RC" -ne 0 ] && has_msg && ! has_line test; then
  ok AC-019-02a "類型錯誤：exit $RC（非 0），輸出含逐字「$MSG」，未印出 test（stub 請求數 $NREQ）"
else ng AC-019-02a "類型錯誤：exit=$RC mismatch 訊息=$(has_msg && echo 有 || echo 無)"; fi

# ── AC-019-02（b）欄位缺失：schema 另要求必填 id，輸入缺此欄位
run ac2-missing test --json-schema schema-missing.json --print "test"
if [ "$RC" -ne 0 ] && has_msg && ! has_line test; then
  ok AC-019-02b "欄位缺失（required id）：exit $RC（非 0），輸出含逐字「$MSG」（stub 請求數 $NREQ）"
else ng AC-019-02b "欄位缺失：exit=$RC mismatch 訊息=$(has_msg && echo 有 || echo 無)"; fi

# ── AC-019-02（c）模型輸出不符：輸入 "test" 符合 pattern ^test$，stub 回 "NOT-TEST" 不符
run ac2-output NOT-TEST --json-schema schema-exact.json --print "test"
if [ "$RC" -ne 0 ] && has_msg && ! grep -q 'NOT-TEST' <<<"$OUT" && [ "$NREQ" -ge 1 ]; then
  ok AC-019-02c "模型輸出不符 schema：exit $RC（非 0），含逐字「$MSG」，未印出模型回應 NOT-TEST（stub 請求數 $NREQ，證明驗的是輸出）"
else ng AC-019-02c "模型輸出不符：exit=$RC 請求數=$NREQ mismatch=$(has_msg && echo 有 || echo 無) 印出NOT-TEST=$(grep -q NOT-TEST <<<"$OUT" && echo 是 || echo 否)"; fi
# 對照：同 schema，stub 回 test（輸出符合）→ 應 exit 0
run ac2-output-ctrl test --json-schema schema-exact.json --print "test"
if [ "$RC" -eq 0 ] && has_line test && ! has_msg; then
  ok AC-019-02c-對照 "同 schema、模型輸出 test 符合：exit 0，輸出 test"
else ng AC-019-02c-對照 "同 schema、輸出符合：exit=$RC"; fi

# ── 逐字比對細節（記錄）：mismatch 訊息所在行
info AC-019-02-格式 "mismatch 行原文：$(grep -F -- "$MSG" "$ROOT/out/ac2-type.txt" | head -1)；整行恰為訊息=$(grep -qxF -- "$MSG" "$ROOT/out/ac2-type.txt" && echo 是 || echo 否（訊息包在 JSON 內，對應 NFR-019-02）)"
J=$(grep -F -- "$MSG" "$ROOT/out/ac2-type.txt" | head -1)
info NFR-019-02 "錯誤行可被 jq 解析=$(jq -e . <<<"$J" >/dev/null 2>&1 && echo 是 || echo 否)；.error=$(jq -r '.error? // "<無>"' <<<"$J" 2>/dev/null)"

# ── FR-019-03（記錄）：不帶 --json-schema → 不做驗證，正常輸出
run fr3 NOT-TEST --print "test"
info FR-019-03 "不帶 --json-schema：exit=$RC，stub 回 NOT-TEST 時輸出含 NOT-TEST=$(grep -q NOT-TEST <<<"$OUT" && echo 是 || echo 否)，mismatch=$(has_msg && echo 有 || echo 無)"

# ── schema 檔本身非法（記錄；REQ 未定義行為）
run bad-notjson test --json-schema schema-notjson.json --print "test"
info schema-非JSON "exit=$RC 請求數=$NREQ 輸出：$(grep -vE "^(warning:|ommd: note:)" <<<"$OUT" | head -1 | cut -c1-200)；JSON 格式=$(grep -vE "^(warning:|ommd: note:)" <<<"$OUT" | head -1 | jq -e . >/dev/null 2>&1 && echo 是 || echo 否)"
run bad-invalid test --json-schema schema-invalid.json --print "test"
info schema-非法Schema "exit=$RC 請求數=$NREQ 輸出：$(grep -vE "^(warning:|ommd: note:)" <<<"$OUT" | head -1 | cut -c1-200)；JSON 格式=$(grep -vE "^(warning:|ommd: note:)" <<<"$OUT" | head -1 | jq -e . >/dev/null 2>&1 && echo 是 || echo 否)"
run bad-missing test --json-schema no-such-schema.json --print "test"
info schema-檔不存在 "exit=$RC 請求數=$NREQ 輸出：$(grep -vE "^(warning:|ommd: note:)" <<<"$OUT" | head -1 | cut -c1-200)；JSON 格式=$(grep -vE "^(warning:|ommd: note:)" <<<"$OUT" | head -1 | jq -e . >/dev/null 2>&1 && echo 是 || echo 否)"

echo "  產物目錄：$ROOT"
exit $fail
