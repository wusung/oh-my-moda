#!/usr/bin/env bash
# 驗收腳本 D-056（依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-056 列＋handoff/RC9-accept-qa.md 項目 3）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 互動模式以 PTY（script -qec "timeout 60 …"）驅動；模型請求只打 127.0.0.1 stub＋隨機假金鑰，stub 記錄請求 body 的 model 欄位。
# 隔離 HOME（INCIDENT-claude-json-purge）：每個情境各自一個假 HOME。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

ROOT="$SB/acc-d056"; rm -rf "$ROOT"; mkdir -p "$ROOT" || exit 2
unset $(env | grep -oE '^(OMMD|MODA|ANTHROPIC)_[A-Z0-9_]*') 2>/dev/null
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
TK="d056-test-$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')"   # stub 專用假金鑰

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
K = os.environ["STUB_KEY"]; PORTF, LOG = sys.argv[1], sys.argv[2]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        # --model 啟動時以 GET /v1/models 驗證模型存在；回傳本腳本用到的測試模型
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "get": True}) + "\n")
        if "/v1/models" in self.path:
            b = json.dumps({"data": [{"id": x, "type": "model"} for x in ("moda", "d056-env-model", "d056-settings-model", "d056-flag-model")]}).encode()
            self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        self.send_response(404); self.end_headers()
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        try: req = json.loads(body or b"{}")
        except Exception: req = {}
        key_ok = self.headers.get("x-api-key") == K or self.headers.get("authorization") == "Bearer " + K
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "key": "ok" if key_ok else "bad", "model": req.get("model")}) + "\n")
        if not key_ok:
            b = b'{"type":"error","error":{"type":"authentication_error","message":"stub"}}'
            self.send_response(401); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        if req.get("model") == "moda" and os.environ.get("STUB_REJECT_MODA") == "1":
            b = b'{"type":"error","error":{"type":"invalid_request_error","message":"Invalid model name passed in model=moda"}}'
            self.send_response(400); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        m = {"id": "m", "type": "message", "role": "assistant", "model": req.get("model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
        if req.get("stream"):
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
            for e, d in [("message_start", {"type": "message_start", "message": m}),
                         ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                         ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "STUB-OK"}}),
                         ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                         ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                         ("message_stop", {"type": "message_stop"})]:
                self.wfile.write(f"event: {e}\ndata: {json.dumps(d)}\n\n".encode()); self.wfile.flush()
            self.close_connection = True
        else:
            m["content"] = [{"type": "text", "text": "STUB-OK"}]; m["stop_reason"] = "end_turn"
            b = json.dumps(m).encode()
            self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
STUB_KEY="$TK" timeout 280 python3 -I "$ROOT/stub.py" "$ROOT/port" "$ROOT/stub.log" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$URL；$(timeout 20 "$BIN" --version </dev/null 2>&1 | head -1)"

strip() { sed 's/\x1b\[[0-9;?]*[ -\/]*[@-~]//g; s/\x1b[()][0-9A-Za-z]//g; s/\x1b[=>]//g' | tr -d '\r'; }
# 情境：$1=名稱 $2=設定 settings model.name（空＝不寫）；其餘參數＝額外 CLI 參數；環境 EXTRA_ENV 由呼叫端 export
# settings 以 Claude Code 慣用裸字串 `"model":"<名稱>"` 寫入（＝model.name；物件形式須同時給 name/endpoint/api_key）
# 互動 PTY 送一句 → 回傳 stub 收到的 model（以 | 分隔多筆）
interactive() {
  local name=$1 sname=$2; shift 2
  local H="$ROOT/$name-home" W="$ROOT/$name-proj"; mkdir -p "$H" "$W"
  [ -n "$sname" ] && { mkdir -p "$H/.ommd"; printf '{"model":"%s"}\n' "$sname" > "$H/.ommd/settings.json"; }
  : > "$ROOT/stub.log"
  ( cd "$W" && export HOME="$H" OMMD_BASE_URL="$URL" OMMD_API_KEY="$TK"
    { sleep 5; printf 'say hi D056\r'; sleep 8; printf '/exit\r'; sleep 3; } \
      | script -qec "timeout 40 $BIN $*" /dev/null 2>&1 | head -c 200000 > "$ROOT/$name.pty" )
  strip < "$ROOT/$name.pty" > "$ROOT/$name.txt"
  grep -o '"model": *"[^"]*"\|"model": *null' "$ROOT/stub.log" | sed 's/.*: *//; s/"//g' | paste -sd'|'
}
pmode() {   # -p 路徑：$1=名稱 $2=settings model.name（空＝不寫）
  local name=$1 sname=$2; shift 2
  local H="$ROOT/$name-home" W="$ROOT/$name-proj"; mkdir -p "$H" "$W"
  [ -n "$sname" ] && { mkdir -p "$H/.ommd"; printf '{"model":"%s"}\n' "$sname" > "$H/.ommd/settings.json"; }
  : > "$ROOT/stub.log"
  ( cd "$W" && export HOME="$H" OMMD_BASE_URL="$URL" OMMD_API_KEY="$TK"; timeout 60 "$BIN" -p "say hi D056" "$@" </dev/null 2>&1 | head -200 > "$ROOT/$name.txt" )
  grep -o '"model": *"[^"]*"' "$ROOT/stub.log" | sed 's/.*: *//; s/"//g' | paste -sd'|'
}
show() { echo "    [$1] stub model=${2:-（無請求）}；畫面 Model 行：$(grep -o 'Model:[^│|]*' "$ROOT/$1.txt" | head -1 | sed 's/ *$//')；STUB-OK=$(grep -q STUB-OK "$ROOT/$1.txt" && echo yes || echo no)；400=$(grep -qiE '400|Invalid model name' "$ROOT/$1.txt" && echo yes || echo no)"; }
allis() { [ -n "$1" ] && [ -z "$(tr '|' '\n' <<<"$1" | grep -vxF "$2")" ]; }

# a OMMD_MODEL=<值>、無 --model、無 settings model.name → stub 收到環境變數值
A=$(OMMD_MODEL=d056-env-model interactive a ""); show a "$A"
if allis "$A" d056-env-model && grep -q STUB-OK "$ROOT/a.txt"; then ok a "互動模式送 model=OMMD_MODEL（d056-env-model）"; else ng a "互動模式 model=$A（預期 d056-env-model）"; tail -15 "$ROOT/a.txt"; fi

# b settings model.name=<值>、無 OMMD_MODEL、無 --model → stub 收到 settings 值
B=$(interactive b d056-settings-model); show b "$B"
if allis "$B" d056-settings-model && grep -q STUB-OK "$ROOT/b.txt"; then ok b "互動模式送 model=settings model.name（d056-settings-model）"; else ng b "互動模式 model=$B（預期 d056-settings-model）"; tail -15 "$ROOT/b.txt"; fi

# c 兩者皆無 → 與 -p 路徑相同。D-064 起沒有寫死的預設模型：兩條路徑都不送模型請求，並印出相同的設定提示
CP=$(pmode cp ""); echo "    [-p 預設] stub model=${CP:-（無請求）}；輸出：$(head -2 "$ROOT/cp.txt" | tr '\n' ' ')"
C=$(interactive c ""); show c "$C"
hint() { grep -q 'no model configured' "$1" && grep -q 'Set a model with OMMD_MODEL' "$1" && ! grep -q STUB-OK "$1"; }
if [ -z "$CP$C" ] && hint "$ROOT/cp.txt" && hint "$ROOT/c.txt"; then ok c "未設定模型：互動與 -p 都沒有送出模型請求，都提示 no model configured 與設定方式"
else ng c "未設定模型：互動送出 model=${C:-無}、-p 送出 model=${CP:-無}（應皆無）；提示 互動=$(hint "$ROOT/c.txt" && echo 有 || echo 無)、-p=$(hint "$ROOT/cp.txt" && echo 有 || echo 無)"; tail -15 "$ROOT/c.txt"; fi

# d --model 仍優先（同時設 OMMD_MODEL 與 settings model.name）
D=$(OMMD_MODEL=d056-env-model interactive d d056-settings-model --model d056-flag-model); show d "$D"
if allis "$D" d056-flag-model && grep -q STUB-OK "$ROOT/d.txt"; then ok d "--model 優先於 settings 與 OMMD_MODEL"; else ng d "互動 --model 情境 model=$D（預期 d056-flag-model）"; tail -15 "$ROOT/d.txt"; fi

# e 不得出現 model=moda 被以 400 拒絕：(a)(b)(d) 任一請求不得為 moda；全部情境畫面不得含 400／Invalid model name
E=no; for x in a b c d; do grep -qiE 'HTTP 400|Invalid model name' "$ROOT/$x.txt" && E=yes; done
M=no; for v in "$A" "$B" "$D"; do tr '|' '\n' <<<"$v" | grep -qx moda && M=yes; done
echo "    (a)(b)(d) 出現 model=moda=$M；任一畫面含 400/Invalid model name=$E"
if [ $M = no ] && [ $E = no ]; then ok e "無 model=moda 被 400 拒絕"; else ng e "出現 model=moda（$M）或 400（$E）"; fi

exit $fail
