#!/usr/bin/env bash
# 驗收腳本 D-045（Source=defect，無 REQ；AC 依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-045 列
# ＋/home/ubuntu/Workspace/oh-my-moda/handoff/D-045-swe-20261915.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 缺陷：--json-schema 的遠端 $ref 由 jsonschema 自帶 reqwest 抓取（繞過 TLS 政策、未經同意連網）。
# 修正（PR #455）：jsonschema default-features=false（只開 idna）；遠端 $ref 明確報錯、非零結束、不連網；本地 $ref 照常。
# 黑箱方法：127.0.0.1 TCP「陷阱」listener 記錄所有連入；schema 的 $ref 指向陷阱（http／https）；模型請求送 127.0.0.1 stub。約 15 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

REAL_HOME=$HOME
# RC1-v0.9.0-accept 共同規則：清掉繼承的 OMMD_*/MODA_*/ANTHROPIC_*/CLAUDE_CODE_*，只留下面明確設定者
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 隔離 HOME（INCIDENT-claude-json-purge）
export HOME="$SB/D-045-home"; mkdir -p "$HOME"
W="$SB/qa-D-045.$$"; mkdir -p "$W/proj" "$W/out" || exit 2
export OMMD_API_KEY="d045-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')" OMMD_MODEL=moda

# 模型 stub：GET /v1/models 回 moda；POST 回文字 "D045-OK-ANSWER"（SSE／非 stream 皆可）；記錄 method/path 到 model.log
cat > "$W/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG = sys.argv[1], sys.argv[2]
TXT = "D045-OK-ANSWER"
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _log(self): open(LOG, "a").write("%s %s\n" % (self.command, self.path))
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._log(); self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        self._log(); req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda")
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [{"type": "text", "text": TXT}],
                               "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": TXT}}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
# 陷阱 listener：純 TCP accept，任何連入都記到 trap.log（含前 80 bytes），回一個合法 schema 以免「抓到但失敗」被誤判
cat > "$W/trap.py" <<'PY'
import socket, sys, threading
PORTF, LOG = sys.argv[1], sys.argv[2]
s = socket.socket(); s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); s.bind(("127.0.0.1", 0)); s.listen(16)
open(PORTF, "w").write(str(s.getsockname()[1]))
def h(c, a):
    c.settimeout(2)
    try: d = c.recv(80)
    except Exception: d = b""
    open(LOG, "a").write("CONNECT %s %r\n" % (a, d))
    try: c.sendall(b'HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 17\r\nconnection: close\r\n\r\n{"type":"string"}')
    except Exception: pass
    c.close()
while True:
    c, a = s.accept(); threading.Thread(target=h, args=(c, a), daemon=True).start()
PY
: > "$W/model.log"; : > "$W/trap.log"
timeout 300 python3 -I "$W/stub.py" "$W/mport" "$W/model.log" & SP=$!
timeout 300 python3 -I "$W/trap.py" "$W/tport" "$W/trap.log" & TP=$!
trap 'kill $SP $TP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$W/mport" ] && [ -s "$W/tport" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$W/mport")"; TPORT=$(cat "$W/tport")
cd "$W/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；trap=127.0.0.1:$TPORT；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <schema JSON> <prompt>：RC、OUT（stdout+stderr）、TRAPN（陷阱連入數）、MODN（模型 POST 數）
run() { local tag=$1 sc=$2 pr=$3
  printf '%s\n' "$sc" > "$W/$tag.schema.json"
  : > "$W/trap.log"; : > "$W/model.log"
  timeout 60 "$BIN" --json-schema "$W/$tag.schema.json" -p "$pr" </dev/null 2>&1 | head -200 > "$W/out/$tag.raw"; RC=${PIPESTATUS[0]}
  OUT=$(cat "$W/out/$tag.raw")
  sleep 0.5
  printf '%s\n' "$OUT" > "$W/out/$tag.txt"
  TRAPN=$(grep -c '^CONNECT' "$W/trap.log"); MODN=$(grep -c '^POST' "$W/model.log")
  echo "  [$tag] rc=$RC trap=$TRAPN modelPOST=$MODN out=$(tr '\n' '|' <<<"$OUT" | cut -c1-220)"
}
# 基線對照：無 --json-schema 時 stub 可正常回應（證明模型通道可用，後續「modelPOST=0」有意義）
timeout 60 "$BIN" -p "baseline" </dev/null 2>&1 | head -200 > "$W/out/baseline.raw"; RC=${PIPESTATUS[0]}; OUT=$(cat "$W/out/baseline.raw")
echo "  [baseline] rc=$RC modelPOST=$(grep -c '^POST' "$W/model.log") out=$(tr '\n' '|' <<<"$OUT" | cut -c1-160)"

# 1 遠端 http $ref → 非零結束＋明確錯誤 `--json-schema: remote $ref not allowed: <url>`
URL1="http://127.0.0.1:$TPORT/s.json"
run http "$(jq -nc --arg u "$URL1" '{type:"object",properties:{prompt:{"$ref":$u}},required:["prompt"]}')" "hello"
if [ "$RC" != 0 ] && grep -qF -- "--json-schema: remote \$ref not allowed: $URL1" <<<"$OUT"; then
  ok 1 "遠端 http \$ref → rc=$RC，訊息：$(grep -F 'remote $ref' <<<"$OUT" | head -1 | cut -c1-160)"
else ng 1 "遠端 http \$ref → rc=$RC，未見明確錯誤：$(head -3 <<<"$OUT" | tr '\n' '|' | cut -c1-200)"; fi
# 2 遠端 $ref 不發出任何連線（陷阱 listener 0 連入；也未送模型請求）
if [ "$TRAPN" = 0 ] && [ "$MODN" = 0 ]; then ok 2 "http \$ref：陷阱連入=0、模型 POST=0"
else ng 2 "http \$ref：陷阱連入=$TRAPN、模型 POST=$MODN｜$(head -2 "$W/trap.log" | tr '\n' '|')"; fi

# 3 遠端 https $ref（原缺陷路徑 tls-aws-lc-rs）→ 同樣報錯、非零、不連網
URL3="https://127.0.0.1:$TPORT/s.json"
run https "$(jq -nc --arg u "$URL3" '{type:"object",properties:{prompt:{"$ref":$u}},required:["prompt"]}')" "hello"
if [ "$RC" != 0 ] && grep -qF -- "--json-schema: remote \$ref not allowed: $URL3" <<<"$OUT" && [ "$TRAPN" = 0 ] && [ "$MODN" = 0 ]; then
  ok 3 "遠端 https \$ref → rc=$RC、明確錯誤、陷阱連入=0、模型 POST=0"
else ng 3 "遠端 https \$ref → rc=$RC、陷阱連入=$TRAPN、模型 POST=$MODN｜$(head -3 <<<"$OUT" | tr '\n' '|' | cut -c1-200)"; fi

# 4 頂層 $ref 指向遠端（巢狀 allOf）→ 同樣拒絕、不連網
URL4="http://127.0.0.1:$TPORT/root.json#/defs/x"
run nested "$(jq -nc --arg u "$URL4" '{allOf:[{"$ref":$u}]}')" "hello"
if [ "$RC" != 0 ] && grep -qF -- "remote \$ref not allowed" <<<"$OUT" && [ "$TRAPN" = 0 ]; then
  ok 4 "allOf 內遠端 \$ref → rc=$RC、明確錯誤、陷阱連入=0"
else ng 4 "allOf 內遠端 \$ref → rc=$RC、陷阱連入=$TRAPN｜$(head -3 <<<"$OUT" | tr '\n' '|' | cut -c1-200)"; fi

# 5 本地 $ref（#/$defs/...）照常：符合 → rc=0、模型被呼叫、輸出回應
run local-defs '{"type":"object","properties":{"prompt":{"$ref":"#/$defs/text"}},"required":["prompt"],"$defs":{"text":{"type":"string","minLength":3}}}' "hello"
if [ "$RC" = 0 ] && grep -q 'D045-OK-ANSWER' <<<"$OUT" && [ "$MODN" -ge 1 ] && [ "$TRAPN" = 0 ]; then
  ok 5 "本地 \$ref #/\$defs → rc=0、模型 POST=$MODN、輸出含 D045-OK-ANSWER"
else ng 5 "本地 \$ref #/\$defs → rc=$RC、模型 POST=$MODN｜$(head -3 <<<"$OUT" | tr '\n' '|' | cut -c1-200)"; fi

# 6 本地 $ref（#/definitions/...）照常
run local-definitions '{"type":"object","properties":{"prompt":{"$ref":"#/definitions/text"}},"required":["prompt"],"definitions":{"text":{"type":"string"}}}' "hello"
if [ "$RC" = 0 ] && grep -q 'D045-OK-ANSWER' <<<"$OUT" && [ "$MODN" -ge 1 ]; then
  ok 6 "本地 \$ref #/definitions → rc=0、模型 POST=$MODN、輸出含 D045-OK-ANSWER"
else ng 6 "本地 \$ref #/definitions → rc=$RC、模型 POST=$MODN｜$(head -3 <<<"$OUT" | tr '\n' '|' | cut -c1-200)"; fi

# 7 本地 $ref 仍實際生效：不符 → mismatch 錯誤、非零、不送模型請求（證明 $ref 有被解析套用，而非被忽略）
run local-mismatch '{"type":"object","properties":{"prompt":{"$ref":"#/$defs/long"}},"required":["prompt"],"$defs":{"long":{"type":"string","minLength":50}}}' "hi"
if [ "$RC" != 0 ] && grep -qF 'input does not match JSON schema' <<<"$OUT" && [ "$MODN" = 0 ]; then
  ok 7 "本地 \$ref 不符 → rc=$RC、$(grep -F 'does not match' <<<"$OUT" | head -1 | cut -c1-100)、模型 POST=0"
else ng 7 "本地 \$ref 不符 → rc=$RC、模型 POST=$MODN｜$(head -3 <<<"$OUT" | tr '\n' '|' | cut -c1-200)"; fi

# 8 部署版原始碼：jsonschema default-features=false、無 resolve-http／tls-aws-lc-rs（需 repo 與 deployed.json；缺則 SKIP）
REPO=/home/ubuntu/Workspace/oh-my-moda; DJ="$REAL_HOME/.local/state/oh-my-moda/deployed.json"
if [ -d "$REPO/.git" ] && [ -f "$DJ" ]; then
  H=$(jq -r .hash "$DJ"); L=$(git -C "$REPO" show "$H:oh-my-moda/crates/oh-my-moda-cli/Cargo.toml" 2>/dev/null | grep -E '^jsonschema')
  if grep -q 'default-features = false' <<<"$L" && ! grep -qE 'resolve-http|tls-' <<<"$L"; then ok 8 "部署 $H Cargo.toml：$L"
  else ng 8 "部署 $H Cargo.toml：${L:-<無 jsonschema 行>}"; fi
else skip 8 "無 repo 或 deployed.json，無法核對部署版 Cargo.toml"; fi

# INFO（不計 fail；AC 未要求）：外部本機檔 $ref（file://）是否可用
echo '{"type":"string"}' > "$W/sub.json"
run file-ref "$(jq -nc --arg u "file://$W/sub.json" '{type:"object",properties:{prompt:{"$ref":$u}}}')" "hello"
echo "INFO file:// \$ref → rc=$RC、陷阱連入=$TRAPN"

exit $fail
