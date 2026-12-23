#!/usr/bin/env bash
# 驗收腳本 D-060（主迴圈 max_tokens 預設 32000、相容 CLAUDE_CODE_MAX_OUTPUT_TOKENS）。用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 依據：docs/requirements/backlog.md D-060 列；handoff/RC12-accept-qa.md 項目 1～5（lead 裁決：預設 32000、
#   --max-tokens > OMMD_MAX_TOKENS > CLAUDE_CODE_MAX_OUTPUT_TOKENS > 預設、anthropic／moda 共用 resolve_max_tokens）。
# 路徑：`-p` 主迴圈＝AnthropicModel（setup.rs build_model，POST /v1/messages，stream:true）；
#       moda＝ModaModel（POST {endpoint}/chat/completions），CLI 由 `agent-prompt` 子命令走到。
# 127.0.0.1 stub 記錄每個請求（method、path、body）；模擬端點的輸出上限：tool_use 輸入估計 token（字元數/4）
#   超過請求 max_tokens 時截斷並回 stop_reason=max_tokens（重現原始缺陷）。金鑰隨機；HOME＝沙盒假 HOME。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)

ROOT="$SB/acc-d060"; mkdir -p "$ROOT" || exit 2
ROOT=$(mktemp -d "$ROOT/run-XXXXXX") || exit 2
mkdir -p "$ROOT/home/.ommd" "$ROOT/home2/.ommd" "$ROOT/proj" "$ROOT/out" "$ROOT/req" || exit 2
export HOME="$ROOT/home"; cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="d060-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id
SET="$ROOT/bypass.json"; echo '{"permissions":{"defaultMode":"bypassPermissions"}}' > "$SET"
SCEN="$ROOT/scenario.json"; OUT="$ROOT/out"; BIG="$ROOT/proj/d060-big.txt"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
def has_tool_result(req):
    for m in req.get("messages", []):
        c = m.get("content")
        if isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c):
            return True
    return False
def write_tool(req):
    for t in req.get("tools", []) or []:
        name = t.get("name") or t.get("function", {}).get("name", "")
        if name.lower() == "write":
            props = (t.get("input_schema") or {}).get("properties", {})
            key = "file_path" if "file_path" in props else ("path" if "path" in props else "file_path")
            return name, key
    return None, None
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def rec(self, body):
        n = len([x for x in os.listdir(REQD) if x.endswith(".json")]) + 1
        try: b = json.loads(body or b"{}")
        except Exception: b = {"_raw": body.decode("utf-8", "replace")[:500]}
        with open(os.path.join(REQD, "%03d.json" % n), "w") as f:
            json.dump({"n": n, "method": self.command, "path": self.path, "body": b}, f)
        return b
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self.rec(b"")
        sc = json.load(open(SCEN))
        if self.path.rstrip("/").endswith("/models"):
            return self._json(200, {"data": sc.get("models", [{"id": "moda", "type": "model"}]), "has_more": False})
        self._json(404, {"error": "not found"})
    def ev(self, e, d):
        self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
    def do_POST(self):
        body = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = self.rec(body); sc = json.load(open(SCEN)); mode = sc.get("mode", "normal")
        if self.path.rstrip("/").endswith("/chat/completions"):
            return self._json(200, {"id": "c", "object": "chat.completion", "choices": [{"index": 0, "finish_reason": "stop",
                                    "message": {"role": "assistant", "content": "STUB-MODA-OK"}}]})
        model = req.get("model", "moda"); mt = req.get("max_tokens") or 0
        blocks, stop, out_tok = [{"type": "text", "text": "STUB-NORMAL-OK"}], "end_turn", 1
        if mode == "bigwrite" and not has_tool_result(req):
            name, key = write_tool(req)
            if name:
                inp = json.dumps({key: sc["path"], "content": "".join("D060 line %05d payload abcdefghijklmnopqrstuvwxyz\n" % i for i in range(sc.get("lines", 400)))[:sc.get("chars", 20000)]})
                need = (len(inp) + 3) // 4
                with open(os.path.join(REQD, "bigwrite-est.txt"), "a") as f: f.write("%d %d %d\n" % (len(inp), need, mt))
                if need > mt:
                    cut = inp[: mt * 4]; stop, out_tok = "max_tokens", mt
                else:
                    cut = inp; stop, out_tok = "tool_use", need
                blocks = [{"type": "tool_use", "id": "toolu_d060", "name": name, "_json": cut}]
            else:
                blocks = [{"type": "text", "text": "STUB-NO-WRITE-TOOL"}]
        elif mode == "bigwrite":
            blocks = [{"type": "text", "text": "D060-DONE"}]
        if not req.get("stream"):
            content = []
            for b in blocks:
                if b["type"] == "tool_use":
                    try: i = json.loads(b["_json"])
                    except Exception: i = {}
                    content.append({"type": "tool_use", "id": b["id"], "name": b["name"], "input": i})
                else: content.append(b)
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": content,
                                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": out_tok}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        self.close_connection = True
        self.ev("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
        for i, b in enumerate(blocks):
            if b["type"] == "tool_use":
                self.ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "tool_use", "id": b["id"], "name": b["name"], "input": {}}})
                s = b["_json"]
                for k in range(0, len(s), 2000):
                    self.ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "input_json_delta", "partial_json": s[k:k + 2000]}})
            else:
                self.ev("content_block_start", {"type": "content_block_start", "index": i, "content_block": {"type": "text", "text": ""}})
                self.ev("content_block_delta", {"type": "content_block_delta", "index": i, "delta": {"type": "text_delta", "text": b["text"]}})
            self.ev("content_block_stop", {"type": "content_block_stop", "index": i})
        self.ev("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": out_tok}})
        self.ev("message_stop", {"type": "message_stop"})
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
echo '{}' > "$SCEN"
timeout 900 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  真實 HOME sha256 前：$SHA0"

# reqs：本次所有請求「#n METHOD path max_tokens」；MAIN：第一個帶 max_tokens 欄位的 POST 的值（無則「缺」）
summarize() {
  REQS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r '"#\(.n) \(.method) \(.path) mt=\(.body.max_tokens // "缺")"' "$f"; done | paste -sd';' -)
  MAIN=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="POST") | .body.max_tokens // "缺"' "$f"; done | head -1)
  MAIN=${MAIN:-無請求}
  MODELS_HIT=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="GET") | .path' "$f"; done | wc -l)
}
# run <tag> <scenario JSON> <env 前綴（空白分隔 K=V，可空）> <ommd 參數…>
run() { local tag=$1 sc=$2 envs=$3; shift 3
  printf '%s\n' "$sc" > "$SCEN"; rm -f "$ROOT/req"/*
  # shellcheck disable=SC2086
  env $envs timeout 120 "$BIN" "$@" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; RC=${PIPESTATUS[0]}
  summarize; mkdir -p "$OUT/$tag.req"; cp "$ROOT/req"/* "$OUT/$tag.req/" 2>/dev/null
  OUTX=$(grep -v -E '^\S*(TRACE|DEBUG)' "$OUT/$tag.out" | head -4 | tr '\n' ' ' | cut -c1-220)
  echo "    [$tag] rc=$RC 主請求 max_tokens=$MAIN 請求：$REQS 輸出=「$OUTX」"
}
expect() { local id=$1 d=$2 want=$3
  [ "$MAIN" = "$want" ] && ok "$id" "$d：max_tokens=$MAIN（rc=$RC）" || ng "$id" "$d：期望 $want，實得 $MAIN（rc=$RC；請求：$REQS）"; }

PLAIN='[{"id":"moda","type":"model"}]'
CAP='[{"id":"moda","type":"model","max_tokens":8192,"max_output_tokens":8192,"max_input_tokens":16000,"context_window":16000}]'
CTX='[{"id":"moda","type":"model","max_input_tokens":8000,"context_window":8000}]'

echo "== 1 預設值（anthropic，-p 主迴圈）"
run 1a "{\"models\":$PLAIN}" "" --settings "$SET" -p "test"
expect 1a "無旗標無 env，模型清單無上限" 32000
run 1b "{\"models\":$CAP}" "" --settings "$SET" -p "test"
expect 1b "模型清單 max_output_tokens=8192（context 16000），不帶 --model" 8192
run 1b2 "{\"models\":$CAP}" "" --settings "$SET" --model moda -p "test"
info 1b2 "同 1b 加 --model moda（會打 /v1/models 驗證）：GET 次數=$MODELS_HIT，主請求 max_tokens=$MAIN"
[ "$MAIN" = 8192 ] && ok 1b2 "模型清單上限 8192 被採用" || ng 1b2 "模型清單上限 8192 未被採用（實得 $MAIN；GET /v1/models 次數 $MODELS_HIT）"
run 1c "{\"models\":$CTX}" "" --settings "$SET" --model moda -p "test"
{ [ "$MAIN" != 無請求 ] && [ "$MAIN" != 缺 ] && [ "$MAIN" -le 8000 ]; } && ok 1c "context 8000 時 max_tokens=$MAIN ≤ context" || ng 1c "模型 context 8000，max_tokens=$MAIN 超過 context（GET 次數 $MODELS_HIT）"

echo "== 2 優先序（anthropic，-p 主迴圈）"
run 2a "{}" "CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234" --settings "$SET" -p "test"; expect 2a "只設 CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234" 1234
run 2b "{}" "CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234 OMMD_MAX_TOKENS=2345" --settings "$SET" -p "test"; expect 2b "再設 OMMD_MAX_TOKENS=2345" 2345
run 2c "{}" "CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234 OMMD_MAX_TOKENS=2345" --settings "$SET" --max-tokens 3456 -p "test"; expect 2c "再加 --max-tokens 3456" 3456

echo "== 3 moda 路徑（agent-prompt → ModaModel → POST /chat/completions）"
AGT=$(timeout 60 "$BIN" agent-prompt --json </dev/null 2>/dev/null | head -200 | jq -r '.[0].name // empty' 2>/dev/null)
AGT=${AGT:-general-purpose}; info 3 "agent-prompt 目標 agent=$AGT"
mpath() { MPATH=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.method=="POST") | .path' "$f"; done | head -1); }
run 3a "{}" "" --settings "$SET" agent-prompt "$AGT" "test"; mpath
[[ "$MPATH" == */chat/completions ]] && ok 3p "agent-prompt 走 moda 路徑（POST $MPATH）" || ng 3p "agent-prompt 未走 /chat/completions（POST ${MPATH:-無}）"
expect 3a "moda 預設" 32000
run 3b "{}" "CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234" --settings "$SET" agent-prompt "$AGT" "test"; expect 3b "moda 只設 CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234" 1234
run 3c "{}" "CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234 OMMD_MAX_TOKENS=2345" --settings "$SET" agent-prompt "$AGT" "test"; expect 3c "moda 再設 OMMD_MAX_TOKENS=2345" 2345
run 3d "{}" "CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234 OMMD_MAX_TOKENS=2345" --settings "$SET" --max-tokens 3456 agent-prompt "$AGT" "test"; expect 3d "moda 再加 --max-tokens 3456" 3456

run 3e "{\"models\":$CAP}" "" --settings "$SET" agent-prompt "$AGT" "test"; mpath
[[ "$MPATH" == */chat/completions ]] && expect 3e "moda 路徑：模型清單上限 8192（同 1b）" 8192 || ng 3e "未走 /chat/completions（POST ${MPATH:-無}）"
run 3f "{\"models\":$CTX}" "" --settings "$SET" agent-prompt "$AGT" "test"; mpath
{ [[ "$MPATH" == */chat/completions ]] && [[ "$MAIN" =~ ^[0-9]+$ ]] && [ "$MAIN" -le 8000 ]; } && ok 3f "moda 路徑：context 8000 時 max_tokens=$MAIN ≤ context（同 1c）" || ng 3f "moda 路徑：context 8000，max_tokens=$MAIN（POST ${MPATH:-無}；GET 次數 $MODELS_HIT）"

echo "== 4 原始缺陷：Write tool_use 輸入 20000 字元（約 5000 token > 4096）"
SC4="{\"mode\":\"bigwrite\",\"path\":\"$BIG\",\"chars\":20000}"
rm -f "$BIG"; run 4a "$SC4" "" --settings "$SET" -p "D060 bigwrite"
EST=$(tail -1 "$ROOT/req/bigwrite-est.txt" 2>/dev/null)
NB=$( [ -f "$BIG" ] && wc -c < "$BIG" || echo 0)
info 4a "stub 估計（輸入字元 估計token 請求max_tokens）=$EST；寫出檔案 $NB bytes"
if [ "$RC" = 0 ] && [ "$NB" = 20000 ] && ! grep -qE 'output token maximum|stop_reason=max_tokens' "$OUT/4a.out" && grep -q D060-DONE "$OUT/4a.out"; then
  ok 4a "預設 max_tokens=$MAIN，stub 回 stop_reason=tool_use；Write 執行（$BIG 20000 bytes）、rc=0、輸出 D060-DONE、無截斷錯誤"
else ng 4a "rc=$RC 檔案=$NB bytes 輸出=「$OUTX」"; fi
rm -f "$BIG"; run 4n "$SC4" "" --settings "$SET" --max-tokens 4096 -p "D060 bigwrite"
NB=$( [ -f "$BIG" ] && wc -c < "$BIG" || echo 0)
grep -qE 'exceeded the 4096 output token maximum' "$OUT/4n.out" && [ "$RC" != 0 ] && [ "$NB" = 0 ] \
  && ok 4n "對照組 --max-tokens 4096：stub 截斷、ommd 報「$(grep -oE 'response exceeded the 4096 output token maximum[^;]*' "$OUT/4n.out" | head -1)」rc=$RC、未寫檔（證明 stub 能重現原始缺陷）" \
  || ng 4n "對照組未重現截斷：rc=$RC 檔案=$NB 輸出=「$OUTX」"

echo "== 5 auto-mode critique（with_default_max_tokens 16384）"
export HOME="$ROOT/home2"
echo '{"autoMode":{"allow":[{"label":"d060:test","tool":"bash","pattern":"echo *"}]}}' > "$HOME/.ommd/settings.json"
run 5a "{}" "" auto-mode critique; expect 5a "critique 無 env" 16384
run 5b "{}" "OMMD_MAX_TOKENS=2345" auto-mode critique
info 5b "critique＋OMMD_MAX_TOKENS=2345 → max_tokens=$MAIN（D-048：OMMD_MAX_TOKENS 優先於 critique 預設）"
run 5c "{}" "CLAUDE_CODE_MAX_OUTPUT_TOKENS=1234" auto-mode critique
expect 5c "critique 不讀 CLAUDE_CODE_MAX_OUTPUT_TOKENS（PM 2026-12-20 判定）" 16384
export HOME="$ROOT/home"

SHA1=$(rsha)
echo "  真實 HOME sha256 後：$SHA1"
[ "$SHA0" = "$SHA1" ] && ok H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "  輸出：$OUT；每案請求紀錄：$OUT/<案>.req/"
exit $fail
