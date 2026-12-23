#!/usr/bin/env bash
# 驗收腳本 D-021（交接：/home/ubuntu/Workspace/oh-my-moda/handoff/D-021-swe-20261870.md；backlog D-021 列；FR-174-05＋FR-175-10）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-021：--fallback-model 全被模型政策（deniedModels）剔除 → 鏈視同未設（本 session 無 fallback）＋僅單一政策警告；
#        parse-stage 空值（--fallback-model ",,,"）→ 退回 settings 的 fallbackModel 鏈。
# 黑箱方法：127.0.0.1 stub 記錄每個請求；primary 模型（primary-x）一律回 HTTP 500。
#   切換時機：D-106 之前 500 不重試，第 1 次失敗就切換；D-106 起 5xx 會重試，有下一個模型時同一模型最多重試 2 次
#   再切換（FR-168-24），本腳本設 CLAUDE_CODE_MAX_RETRIES=1，所以 primary-x 送 2 次後切換（無 fallback 時送 2 次後失敗）。
#   斷言只看送過哪些模型，不看次數。其他模型回 SSE 文字 STUB-OK-<model>。settings（OMMD_SETTINGS_FILE）fallbackModel=["ok-b"]；
#   managed（OMMD_MANAGED_SETTINGS_FILE）deniedModels=["fail-a","fail-b"]。HOME 隔離於沙盒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
REAL_HOME=$HOME
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/D-021-home"; mkdir -p "$HOME" || exit 2
ROOT=$(mktemp -d "$SB/acc-d021-XXXXXX") || exit 2
mkdir -p "$ROOT/proj" "$ROOT/req" "$ROOT/out" || exit 2
cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="d021-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=primary-x
export CLAUDE_CODE_MAX_RETRIES=1   # 須在上面清除 CLAUDE_CODE_* 之後設；D-106 前的版本不認這個變數
export OMMD_SETTINGS_FILE="$ROOT/settings.json"
export OMMD_MANAGED_SETTINGS_FILE="$ROOT/managed-settings.json"
echo '{"fallbackModel":["ok-b"]}' > "$OMMD_SETTINGS_FILE"
echo '{"deniedModels":["fail-a","fail-b"]}' > "$OMMD_MANAGED_SETTINGS_FILE"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, REQD = sys.argv[1], sys.argv[2]
MODELS = ["primary-x", "ok-b", "ok-c", "fail-a", "fail-b"]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def rec(self, body):
        n = len([x for x in os.listdir(REQD) if x.endswith(".json")]) + 1
        try: b = json.loads(body or b"{}")
        except Exception: b = {}
        with open(os.path.join(REQD, "%03d.json" % n), "w") as f:
            json.dump({"n": n, "method": self.command, "path": self.path, "model": b.get("model")}, f)
        return b
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self.rec(b"")
        if self.path.split("?")[0].rstrip("/").endswith("/models"):
            return self._json(200, {"data": [{"id": m, "type": "model"} for m in MODELS], "has_more": False})
        self._json(404, {"error": "not found"})
    def ev(self, e, d):
        self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = self.rec(body); model = req.get("model", "")
        if model == "primary-x":
            return self._json(500, {"type": "error", "error": {"type": "api_error", "message": "d021 stub primary down"}})
        text = "STUB-OK-%s" % model
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model,
                                    "content": [{"type": "text", "text": text}], "stop_reason": "end_turn",
                                    "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        self.close_connection = True
        self.ev("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
        self.ev("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}})
        self.ev("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}})
        self.ev("content_block_stop", {"type": "content_block_stop", "index": 0})
        self.ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}})
        self.ev("message_stop", {"type": "message_stop"})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 280 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "=== D-021（bin=$(command -v "$BIN")；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -1)；stub=$OMMD_BASE_URL；HOME=$HOME）==="

# run <tag> <ommd 參數…>：輸出存 $ROOT/out/<tag>.out；POSTS＝本次 POST 的模型序列；PW＝政策警告行數
run() { local tag=$1; shift
  rm -f "$ROOT/req"/*.json
  timeout 60 "$BIN" "$@" </dev/null > "$ROOT/out/$tag.out" 2>&1; RC=$?
  POSTS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="POST") | .model' "$f"; done | paste -sd, -)
  PW=$(grep -c '被模型政策移除' "$ROOT/out/$tag.out")
  NOTICE=$(grep -o 'notice: model-fallback[^"]*' "$ROOT/out/$tag.out" | head -1)
  OUTX=$(grep -v 'tool calls denied by default' "$ROOT/out/$tag.out" | head -6 | tr '\n' ' ' | cut -c1-300)
  echo "  [$tag] rc=$RC POST 模型序列=[${POSTS}] 政策警告行數=$PW notice=「${NOTICE}」 輸出=「$OUTX」"
}

# 0 對照組：不帶旗標 → primary 500 後走 settings 鏈 ok-b（證明 stub 與 settings 鏈可觸發 fallback）
run c0 -p "d021 ping"
if [[ "$POSTS" == *ok-b* ]] && grep -q 'STUB-OK-ok-b' "$ROOT/out/c0.out"; then
  ok 0 "對照組（無旗標）：primary 500 → 切到 settings 鏈 ok-b（POST=[$POSTS]，notice=「$NOTICE」）"
else ng 0 "對照組未走 settings 鏈 ok-b（rc=$RC POST=[$POSTS]）"; sed -n 1,15p "$ROOT/out/c0.out"; fi

# 1 cargo check --workspace --tests / cargo test --workspace --no-fail-fast：沙盒不放行本地編譯（cargo-gate），CI 為最終判定
skip 1 "cargo check/test：沙盒由 cargo-gate 攔截本地編譯（環境限制），CI 為最終判定"

# 2 --fallback-model 全被政策剔除 → 鏈視同未設（不得退回 settings 鏈 ok-b）且僅單一政策警告
run c2 --fallback-model fail-a,fail-b -p "d021 ping"
d="--fallback-model fail-a,fail-b（deniedModels 全剔除）"
if [ "$PW" = 1 ] && [[ "$POSTS" != *ok-b* ]] && [[ "$POSTS" != *fail-* ]] && [ -z "$NOTICE" ] && [ "$RC" != 0 ]; then
  ok 2 "$d：政策警告 1 行、POST 僅 [$POSTS]（未退回 settings 鏈 ok-b、未送被剔除模型）、無 fallback notice、rc=$RC"
else ng 2 "$d：政策警告 $PW 行、POST=[$POSTS]、notice=「$NOTICE」、rc=$RC（預期：警告 1 行、無 ok-b、無 notice）"; sed -n 1,15p "$ROOT/out/c2.out"; fi
grep '被模型政策移除' "$ROOT/out/c2.out" | sed 's/^/    警告原文：/'

# 2b 部分剔除：--fallback-model fail-a,ok-c → 單一警告，旗標鏈覆寫 settings 鏈（用 ok-c，不用 ok-b）
run c2b --fallback-model fail-a,ok-c -p "d021 ping"
if [ "$PW" = 1 ] && [[ "$POSTS" == *ok-c* ]] && [[ "$POSTS" != *ok-b* ]] && [[ "$POSTS" != *fail-a* ]]; then
  ok 2b "部分剔除 fail-a,ok-c：政策警告 1 行、POST=[$POSTS]（旗標鏈 ok-c 覆寫 settings 鏈）"
else ng 2b "部分剔除 fail-a,ok-c：政策警告 $PW 行、POST=[$POSTS]、rc=$RC"; sed -n 1,15p "$ROOT/out/c2b.out"; fi

# 3 parse-stage 空值 --fallback-model ",,," → 退回 settings 鏈 ok-b，且無政策警告
run c3 --fallback-model ",,," -p "d021 ping"
if [ "$PW" = 0 ] && [[ "$POSTS" == *ok-b* ]] && grep -q 'STUB-OK-ok-b' "$ROOT/out/c3.out"; then
  ok 3 "--fallback-model \",,,\"：政策警告 0 行、POST=[$POSTS]（退回 settings 鏈 ok-b）、rc=$RC"
else ng 3 "--fallback-model \",,,\"：政策警告 $PW 行、POST=[$POSTS]、rc=$RC（預期退回 ok-b、無政策警告）"; sed -n 1,15p "$ROOT/out/c3.out"; fi

SHA1=$(rsha)
[ "$SHA0" = "$SHA1" ] && info H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA0）" || ng H "真實 HOME 檔案 sha256 變動：前 $SHA0 後 $SHA1"
echo "=== 結束（fail=$fail）==="
exit $fail
